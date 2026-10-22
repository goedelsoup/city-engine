//! Lane changes on a two-lane road upstream of an on-ramp, counted in space–time cells and
//! averaged within density intervals, as Kesting, Treiber and Helbing's MOBIL run counts them.
//!
//! The road is two lanes. At the ramp, a merge lane joins on the kerb side for a stated
//! length and ends at a standing vehicle, which a lane past its end, outside the run, shows.
//! Through vehicles do not change into the merge lane. Ramp vehicles leave it as the run's
//! [`Merge`] says. Vehicles of two classes, each with its own desired speed spread uniformly
//! about the class's, enter each main lane and the ramp at its own rate, as the run's
//! [`Arrivals`] say.
//!
//! Over a measuring section on the main road, each lane change completed there counts in the
//! cell of its time and place, and each cell's density is the mean number of vehicles in it
//! over its time, per metre and lane. The cells of several runs are pooled, grouped by density
//! in intervals of a stated width, and each interval's rate is the mean of its cells' rates.
//!
//! Each change on the main road before the ramp over the counted time is also kept, with its
//! vehicle, so a caller can ask who changes and how often.

use std::collections::{BTreeMap, HashMap};

use crate::idm::IdmParams;
use crate::micro::{MicroSim, Mobil, Route, StopDecision, Update};
use crate::network::{LaneGraph, LaneId};
use crate::rng::SplitMix64;

/// A vehicle class: its IDM set, of which v0 is the mean of a uniform spread.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Class {
    pub driver: IdmParams,
    /// The share of vehicles in this class.
    pub share: f64,
}

/// How ramp vehicles leave the merge lane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Merge {
    /// They keep to a path that leaves the merge lane, so they change out of it as soon as it
    /// is safe, whatever MOBIL's incentive.
    WhenSafe,
    /// They follow the merge lane toward its standing vehicle, and change out of it by MOBIL's
    /// incentive with this politeness, in place of the run's.
    ByIncentive(f64),
}

/// When vehicles are due at each entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Arrivals {
    /// At a regular headway, the inverse of the entry's inflow.
    Regular,
    /// At headways drawn from an exponential distribution with that mean, so arrivals are a
    /// Poisson stream.
    Random,
}

/// One run of the road.
#[derive(Debug, Clone, PartialEq)]
pub struct OnRamp {
    /// From the main road's start to the ramp, m.
    pub ramp_position: f64,
    /// The merge lane's length, m.
    pub merge_length: f64,
    /// From the main road's start to its end, m.
    pub road_length: f64,
    /// The ramp's length before the merge lane, m.
    pub ramp_length: f64,
    /// The classes; their shares sum to 1.
    pub classes: Vec<Class>,
    /// Each vehicle's v0 is its class's times a uniform draw in 1 ± this.
    pub v0_spread: f64,
    pub mobil: Mobil,
    /// Whether the IDM's desired gap is floored, as `IdmParams::desired_gap_with`.
    pub desired_gap_floor: bool,
    pub merge: Merge,
    pub arrivals: Arrivals,
    /// Inflow to each main lane, veh/s.
    pub inflow: f64,
    /// Inflow to the ramp, veh/s.
    pub ramp_inflow: f64,
    pub dt: f64,
    /// How each step advances speeds and positions.
    pub update: Update,
    /// Time before cells are counted, s.
    pub warm_up: f64,
    /// Time over which cells are counted, s.
    pub duration: f64,
    /// The measuring section, m from the main road's start; it ends before the ramp.
    pub section: (f64, f64),
    /// A cell's length, m, and its time, s.
    pub cell: (f64, f64),
    pub seed: u64,
}

/// One cell's count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    /// Lane changes per metre of road and second, both lanes together.
    pub rate: f64,
    /// Mean vehicles per metre and lane.
    pub density: f64,
}

/// One lane change on the main road before the ramp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Change {
    /// End of the step it was made in, s.
    pub t: f64,
    pub vehicle: u64,
    /// Its class, by index in the run's classes.
    pub class: usize,
    /// Its front's place along the road, m.
    pub s: f64,
    /// The lane it changed into, counted across the road from the kerb.
    pub lane: usize,
    /// Its speed and its own desired speed, m/s.
    pub v: f64,
    pub v0: f64,
}

/// What a run did, beside its cells.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub cells: Vec<Cell>,
    /// Vehicles that entered the main road and the ramp.
    pub entered: (usize, usize),
    /// Vehicles still waiting to enter at the end, for want of room.
    pub waiting: usize,
    /// Ramp vehicles that changed out of the merge lane.
    pub merged: usize,
    /// Ramp vehicles still on the ramp or the merge lane at the end.
    pub on_ramp: usize,
    /// Each change on the main road before the ramp over the counted time, in order.
    pub changes: Vec<Change>,
}

/// One interval of density: its lower bound, per metre and lane, its cells and mean rate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    pub density: f64,
    pub cells: usize,
    pub rate: f64,
}

/// A vehicle drawn to enter: its class's index and its own driving.
type Drawn = (usize, IdmParams);

/// Runs the road once.
pub fn run(c: &OnRamp) -> Outcome {
    assert!(c.section.0 >= 0.0 && c.section.1 <= c.ramp_position && c.section.0 < c.section.1, "the section lies before the ramp");
    assert!(((c.classes.iter().map(|k| k.share).sum::<f64>()) - 1.0).abs() < 1e-9, "class shares sum to 1");
    let mut g = LaneGraph::new();
    let (start, ramp, merge_end) =
        (g.add_junction([0.0, 0.0]), g.add_junction([c.ramp_position, 0.0]), g.add_junction([c.ramp_position + c.merge_length, 0.0]));
    let (end, ramp_start, beyond) = (
        g.add_junction([c.road_length, 0.0]),
        g.add_junction([c.ramp_position - c.ramp_length, -50.0]),
        g.add_junction([c.ramp_position + c.merge_length + 10.0, -10.0]),
    );
    let up = g.add_link(start, ramp, c.ramp_position, 2);
    let merge = g.add_link(ramp, merge_end, c.merge_length, 3);
    let down = g.add_link(merge_end, end, c.road_length - c.ramp_position - c.merge_length, 2);
    let on = g.add_link(ramp_start, ramp, c.ramp_length, 1);
    let stub = g.add_link(merge_end, beyond, 10.0, 1);
    let (up, merge, down) = (g.link(up).lanes.clone(), g.link(merge).lanes.clone(), g.link(down).lanes.clone());
    let (on, stub) = (g.link(on).lanes[0], g.link(stub).lanes[0]);
    for k in 0..2 {
        g.connect(up[k], merge[k + 1]);
        g.connect(merge[k + 1], down[k]);
    }
    g.connect(on, merge[0]);
    g.connect(merge[0], stub);

    // No line stops anyone, so the stop decision decides nothing.
    let none = StopDecision { reaction: 1.0, deceleration: 1.0 };
    let mut sim = MicroSim::new(g, c.classes[0].driver, c.dt, none);
    sim.set_lane_changes(c.mobil);
    sim.set_desired_gap_floor(c.desired_gap_floor);
    sim.set_update(c.update);
    sim.set_route_lane_changes();
    sim.close_to_changes(merge[0], true);
    let ramp_route = match c.merge {
        Merge::WhenSafe => Route::Path(vec![on, merge[0], down[0]]),
        Merge::ByIncentive(p) => {
            sim.set_politeness_out_of(merge[0], Some(p));
            Route::Follow
        }
    };
    sim.set_outside(stub, true);
    sim.set_boundary(stub, Some((0.0, 0.0)));

    let mut rng = SplitMix64::new(c.seed);
    let mut draw = || {
        let u = rng.uniform(0.0, 1.0);
        let mut acc = 0.0;
        let k = c
            .classes
            .iter()
            .position(|k| {
                acc += k.share;
                u < acc
            })
            .unwrap_or(c.classes.len() - 1);
        let mut d = c.classes[k].driver;
        d.v0 *= rng.uniform(1.0 - c.v0_spread, 1.0 + c.v0_spread);
        (k, d)
    };
    // Headways come from a stream of their own, so the vehicles drawn are the same under
    // either arrivals.
    let mut gaps = SplitMix64::new(c.seed ^ 0x9E37_79B9_7F4A_7C15);
    let mut headway = |mean: f64| match c.arrivals {
        Arrivals::Regular => mean,
        Arrivals::Random => -mean * (1.0 - gaps.uniform(0.0, 1.0)).ln(),
    };
    // Each entry: its lane, route, mean headway, next due time and the vehicle drawn to enter
    // next. The first vehicle is due at 0.
    let mut entries: Vec<(LaneId, Route, f64, f64, Drawn)> = up.iter().map(|&l| (l, Route::Follow, 1.0 / c.inflow, 0.0, draw())).collect();
    if c.ramp_inflow > 0.0 {
        entries.push((on, ramp_route, 1.0 / c.ramp_inflow, 0.0, draw()));
    }
    let (mut entered, mut merged) = ((0, 0), 0);

    let cells_along = ((c.section.1 - c.section.0) / c.cell.0).round().max(1.0) as usize;
    let steps_per_cell = (c.cell.1 / c.dt).round() as usize;
    let cells_in_time = (c.duration / c.cell.1).floor() as usize;
    let mut changes = vec![vec![0usize; cells_along]; cells_in_time];
    let mut occupancy = vec![vec![0usize; cells_along]; cells_in_time];
    let in_up = |l: LaneId| up.contains(&l);
    let cell_of = |s: f64| ((s - c.section.0) / c.cell.0).floor() as usize;
    let mut lanes: HashMap<u64, LaneId> = HashMap::new();
    let mut class_of: HashMap<u64, usize> = HashMap::new();
    let mut kept = Vec::new();

    let total = c.warm_up + c.duration;
    let mut step = 0usize;
    while sim.time() + 0.5 * c.dt < total {
        for e in entries.iter_mut() {
            let (class, driver) = e.4;
            if let Some(id) = (sim.time() + 1e-9 >= e.3).then(|| sim.insert_as(e.0, e.1.clone(), driver.v0, driver)).flatten() {
                class_of.insert(id, class);
                e.3 += headway(e.2);
                e.4 = draw();
                if e.0 == on {
                    entered.1 += 1;
                } else {
                    entered.0 += 1;
                }
            }
        }
        lanes.clear();
        lanes.extend(sim.vehicles().iter().filter(|v| in_up(v.lane) || v.lane == merge[0]).map(|v| (v.id, v.lane)));
        sim.step();
        merged += sim.vehicles().iter().filter(|v| v.lane == merge[1] && lanes.get(&v.id) == Some(&merge[0])).count();
        let counted = sim.time() > c.warm_up + 1e-9;
        if !counted {
            continue;
        }
        let k = step / steps_per_cell;
        step += 1;
        if k >= cells_in_time {
            break;
        }
        for v in sim.vehicles() {
            if !in_up(v.lane) || !lanes.contains_key(&v.id) {
                continue;
            }
            let changed = lanes.get(&v.id).is_some_and(|&l| l != v.lane);
            if changed {
                let lane = sim.graph().lane(v.lane).index;
                kept.push(Change { t: sim.time(), vehicle: v.id, class: class_of[&v.id], s: v.s, lane, v: v.v, v0: v.driver().v0 });
            }
            if v.s < c.section.0 || v.s >= c.section.1 {
                continue;
            }
            let j = cell_of(v.s).min(cells_along - 1);
            occupancy[k][j] += 1;
            changes[k][j] += usize::from(changed);
        }
    }
    // Due by the last step's start, when each was last offered a place. Under random
    // arrivals those after the next are counted at the mean headway.
    let last = sim.time() - c.dt;
    let waiting = entries.iter().map(|e| if last + 1e-9 >= e.3 { ((last - e.3) / e.2).floor() as usize + 1 } else { 0 }).sum();
    let on_ramp = sim.vehicles().iter().filter(|v| v.lane == on || v.lane == merge[0]).count();
    let (area, lane_area) = (c.cell.0 * c.cell.1, c.cell.0 * 2.0 * steps_per_cell as f64);
    let cells = changes
        .iter()
        .zip(&occupancy)
        .flat_map(|(n, o)| n.iter().zip(o).map(|(&n, &o)| Cell { rate: n as f64 / area, density: o as f64 / lane_area }))
        .collect();
    Outcome { cells, entered, waiting, merged, on_ramp, changes: kept }
}

/// Pools cells into density intervals of `width` per metre and lane, from 0, and gives each
/// interval with at least `min_cells` cells its mean rate, in order of density.
pub fn intervals(cells: &[Cell], width: f64, min_cells: usize) -> Vec<Interval> {
    let mut by: BTreeMap<i64, (usize, f64)> = BTreeMap::new();
    for cell in cells {
        let e = by.entry((cell.density / width).floor() as i64).or_default();
        e.0 += 1;
        e.1 += cell.rate;
    }
    by.into_iter()
        .filter(|(_, (n, _))| *n >= min_cells)
        .map(|(k, (n, sum))| Interval { density: k as f64 * width, cells: n, rate: sum / n as f64 })
        .collect()
}

/// The interval whose mean rate is highest, if any has enough cells.
pub fn peak(intervals: &[Interval]) -> Option<Interval> {
    intervals.iter().copied().max_by(|a, b| a.rate.total_cmp(&b.rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car() -> IdmParams {
        IdmParams { v0: 120.0 / 3.6, t: 1.2, a: 1.5, b: 2.0, delta: 4.0, s0: 2.0, s1: 0.0, length: 4.0 }
    }

    /// A short road, so a debug build runs it quickly; the counting is the same at any length.
    fn short(inflow_per_hour: f64, ramp_per_hour: f64, spread: f64) -> OnRamp {
        OnRamp {
            ramp_position: 2000.0,
            merge_length: 300.0,
            road_length: 2600.0,
            ramp_length: 200.0,
            classes: vec![
                Class { driver: car(), share: 0.8 },
                Class { driver: IdmParams { v0: 80.0 / 3.6, length: 12.0, ..car() }, share: 0.2 },
            ],
            v0_spread: spread,
            mobil: Mobil { politeness: 0.0, b_safe: 4.0, threshold: 0.1, keep_right: None },
            desired_gap_floor: true,
            merge: Merge::WhenSafe,
            arrivals: Arrivals::Regular,
            inflow: inflow_per_hour / 3600.0,
            ramp_inflow: ramp_per_hour / 3600.0,
            dt: 0.25,
            update: Update::Ballistic,
            warm_up: 120.0,
            duration: 300.0,
            section: (1000.0, 1500.0),
            cell: (500.0, 60.0),
            seed: 7,
        }
    }

    #[test]
    fn identical_cars_on_an_empty_road_change_no_lane() {
        let mut c = short(600.0, 0.0, 0.0);
        c.classes = vec![Class { driver: car(), share: 1.0 }];
        let out = run(&c);
        assert_eq!(out.cells.len(), 5);
        assert!(out.cells.iter().all(|k| k.rate == 0.0 && k.density > 0.0), "{:?}", out.cells);
        // 600 an hour per lane at about 33 m/s: some 5 vehicles per km and lane.
        let mean = out.cells.iter().map(|k| k.density).sum::<f64>() / 5.0;
        assert!((mean * 1000.0 - 600.0 / 120.0).abs() < 1.0, "{mean}");
        assert_eq!(out.waiting, 0);
    }

    #[test]
    fn mixed_speeds_change_lanes_and_every_ramp_vehicle_merges() {
        let out = run(&short(1000.0, 500.0, 0.2));
        assert!(out.cells.iter().map(|k| k.rate).sum::<f64>() > 0.0, "{:?}", out.cells);
        assert!(out.entered.1 >= 50, "{:?}", out.entered);
        assert_eq!(out.merged + out.on_ramp, out.entered.1, "{out:?}");
        assert!(out.on_ramp < 10, "{out:?}");
    }

    #[test]
    fn ramp_vehicles_merging_by_incentive_all_merge_before_the_standing_vehicle() {
        let out = run(&OnRamp { merge: Merge::ByIncentive(0.0), ..short(1000.0, 500.0, 0.2) });
        assert!(out.entered.1 >= 50, "{:?}", out.entered);
        assert_eq!(out.merged + out.on_ramp, out.entered.1, "{out:?}");
        assert!(out.on_ramp < 10, "{out:?}");
    }

    #[test]
    fn random_arrivals_keep_the_inflow_and_vary_the_count() {
        // 420 s at 1,000 an hour on each of two lanes is about 233 vehicles; a Poisson count
        // of that mean has a standard deviation near 15.
        let regular = run(&short(1000.0, 0.0, 0.2));
        let random = run(&OnRamp { arrivals: Arrivals::Random, ..short(1000.0, 0.0, 0.2) });
        assert!((random.entered.0 as f64 - 233.0).abs() < 60.0, "{:?}", random.entered);
        assert_ne!(random.entered, regular.entered);
    }

    #[test]
    fn the_kept_changes_are_those_the_section_counts_and_more() {
        let c = short(1000.0, 0.0, 0.2);
        let out = run(&c);
        let area = c.cell.0 * c.cell.1;
        let counted: f64 = out.cells.iter().map(|k| k.rate * area).sum();
        let in_section = out.changes.iter().filter(|x| x.s >= c.section.0 && x.s < c.section.1).count();
        assert!(counted > 0.0 && (counted - in_section as f64).abs() < 1e-6, "{counted} against {in_section}");
        assert!(out.changes.len() > in_section);
        assert!(out.changes.iter().all(|x| x.lane < 2 && x.s < c.ramp_position && x.t > c.warm_up));
        // Only the trucks' desired speeds lie below 96 km/h.
        assert!(out.changes.iter().all(|x| (x.class == 1) == (x.v0 < 96.0 / 3.6 - 1e-9)), "{:?}", out.changes);
    }

    #[test]
    fn intervals_pool_cells_by_density_and_drop_thin_ones() {
        let cell = |density: f64, rate: f64| Cell { rate, density };
        let cells = [cell(0.001, 1.0), cell(0.0015, 3.0), cell(0.0025, 10.0), cell(0.0041, 4.0), cell(0.0043, 6.0)];
        let got = intervals(&cells, 0.002, 2);
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].cells, got[0].rate), (2, 2.0));
        assert_eq!((got[1].cells, got[1].rate), (2, 5.0));
        assert!((got[1].density - 0.004).abs() < 1e-12);
        assert_eq!(peak(&got).map(|i| i.rate), Some(5.0));
    }
}
