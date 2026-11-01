//! What through traffic in the kerb lane costs micro's right-turners, in the starter city from
//! empty at the busiest hour over `minutes` of game time (default 60): the lens with walkers and
//! meso alone held for the crossings it has in use, stepped as the link probe steps them. On each
//! link from a gate to a signal or between signals with a signalled right turn and a signalled
//! way straight on, the kerb lane is the lane leading on to the right turn. Each step, micro's
//! vehicles bound straight on, their next leg on to the link straight ahead, are counted in the
//! kerb lane or another; standing right-turners while the right turn is green and no crossing
//! holds it are named by the vehicle just ahead in their lane, none, one bound straight on or one
//! bound right; and standing vehicles bound straight on in the kerb lane while their way is green
//! with a right-turner just ahead, by whether a crossing holds the right turn. At each right
//! turn's green start, the kerb lane's vehicles within 20 m of its end are counted by where each
//! is bound, with the right-turners anywhere on it that have a vehicle bound straight on ahead in
//! the lane; and meso's vehicles in the link's last cell bound right and straight on, on its next
//! step. It prints these by the kind of link. A probe; output is evidence about the engine, never
//! about cities.
//!
//!     cargo run --release -p game --example kerb-lane-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const STOOD: f64 = 0.1;
const NEAR: f64 = 20.0;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];

/// How a vehicle turns from `from` onto `to`, as the link probe numbers them: 0 left, 1 straight
/// on, 2 right.
fn turn(g: &LaneGraph, from: LinkId, to: LinkId) -> usize {
    let dir = |l: LinkId| {
        let (a, b) = (g.junction(g.link(l).from).position, g.junction(g.link(l).to).position);
        [b[0] - a[0], b[1] - a[1]]
    };
    let (d, e) = (dir(from), dir(to));
    let cross = d[0] * e[1] - d[1] * e[0];
    let dot = d[0] * e[0] + d[1] * e[1];
    if cross.abs() < 1e-6 * dot.abs() && dot > 0.0 {
        1
    } else if cross > 0.0 {
        0
    } else {
        2
    }
}

/// The link a vehicle's next leg is on.
fn next(m: &MicroSim, v: &Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| m.graph().lane(x).link),
        Route::Follow => None,
    }
}

/// A watched link: its right and straight-on movements' indices, links and lines, its kind and
/// kerb lane.
struct Watched {
    link: LinkId,
    right: (usize, LinkId, StopLine),
    straight: (usize, LinkId, StopLine),
    kind: usize,
    kerb: LaneId,
}

/// By link kind.
#[derive(Default)]
struct Tally {
    straight_kerb: [f64; 2],
    straight_other: [f64; 2],
    right_sent: [f64; 2],
    straight_sent_kerb: [f64; 2],
    /// Right-turners' standing seconds with the way open, by what is ahead: none, straight on,
    /// right.
    right_stood: [[f64; 3]; 2],
    /// Kerb-lane straight-on standing seconds behind a right-turner, right turn open or held.
    straight_stood: [[f64; 2]; 2],
    greens: [usize; 2],
    near_right: [f64; 2],
    near_straight: [f64; 2],
    near_other: [f64; 2],
    right_on: [f64; 2],
    right_behind_straight: [f64; 2],
    meso_greens: [usize; 2],
    meso_right: [f64; 2],
    meso_straight: [f64; 2],
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let mut g = Game::new(&city, micro_d, &meso_d, &macro_d);
    let p = PedestrianDefaults::load(&root)?;
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    g.set_walkers(&p)?;
    g.set_speed(LENS_MAX_SPEED);
    let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
    let n = meso.graph().link_count();
    let gr = meso.graph().clone();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let mg = g.lens().micro().graph().clone();
    let mut watched = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        let mvs = meso.movements(LinkId(l));
        let find = |r| mvs.iter().enumerate().find(|(_, mv)| mv.signal.is_some() && turn(&gr, LinkId(l), mv.to) == r);
        let (Some((ri, rm)), Some((si, sm))) = (find(2), find(1)) else { continue };
        let kerb: Vec<LaneId> = (0..mg.lane_count())
            .map(LaneId)
            .filter(|&x| mg.lane(x).link == LinkId(l) && mg.successors(x).iter().any(|&y| mg.lane(y).link == rm.to))
            .collect();
        let [kerb] = kerb[..] else { return Err(format!("link {l} has {} lanes leading on to its right turn", kerb.len())) };
        watched.push(Watched {
            link: LinkId(l),
            right: (ri, rm.to, rm.signal.unwrap()),
            straight: (si, sm.to, sm.signal.unwrap()),
            kind: usize::from(!edge(link.from)),
            kerb,
        });
    }
    let by_link: HashMap<usize, usize> = watched.iter().enumerate().map(|(w, x)| (x.link.0, w)).collect();
    let mut tally = Tally::default();
    let mut was_green: Vec<Option<bool>> = vec![None; watched.len()];
    let mut pending = vec![false; watched.len()];
    let mut was_on: HashMap<u64, LaneId> = HashMap::new();
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let mut lanes: HashMap<usize, Vec<&Vehicle>> = HashMap::new();
                for v in m.vehicles() {
                    lanes.entry(v.lane.0).or_default().push(v);
                }
                let ahead = |v: &Vehicle| lanes[&v.lane.0].iter().filter(|x| x.s > v.s).min_by(|a, b| a.s.total_cmp(&b.s)).copied();
                let mut on = HashMap::new();
                for v in m.vehicles() {
                    on.insert(v.id, v.lane);
                    let l = mg.lane(v.lane).link;
                    if let Some(&before) = was_on.get(&v.id) {
                        let from = mg.lane(before).link;
                        if let (true, Some(&w)) = (from != l, by_link.get(&from.0)) {
                            let x = &watched[w];
                            if l == x.right.1 {
                                tally.right_sent[x.kind] += 1.0;
                            } else if l == x.straight.1 && before == x.kerb {
                                tally.straight_sent_kerb[x.kind] += 1.0;
                            }
                        }
                    }
                    let Some(&w) = by_link.get(&l.0) else { continue };
                    let x = &watched[w];
                    let to = next(m, v);
                    let held = m.crossing_walked(l, true) || m.crossing_walked(x.right.1, false);
                    if to == Some(x.straight.1) {
                        if v.lane == x.kerb {
                            tally.straight_kerb[x.kind] += MICRO_STEP;
                            if v.v < STOOD && x.straight.2.is_green(now) && ahead(v).is_some_and(|a| next(m, a) == Some(x.right.1)) {
                                tally.straight_stood[x.kind][usize::from(held)] += MICRO_STEP;
                            }
                        } else {
                            tally.straight_other[x.kind] += MICRO_STEP;
                        }
                    } else if to == Some(x.right.1) && v.v < STOOD && x.right.2.is_green(now) && !held {
                        let a = match ahead(v).map(|a| next(m, a)) {
                            None => 0,
                            Some(t) if t == Some(x.straight.1) => 1,
                            Some(_) => 2,
                        };
                        tally.right_stood[x.kind][a] += MICRO_STEP;
                    }
                }
                was_on = on;
                for (w, x) in watched.iter().enumerate() {
                    let green = x.right.2.is_green(now);
                    if was_green[w] == Some(false) && green {
                        let k = x.kind;
                        tally.greens[k] += 1;
                        let kerb = lanes.get(&x.kerb.0).cloned().unwrap_or_default();
                        let len = mg.lane_length(x.kerb);
                        for v in &kerb {
                            let to = next(m, v);
                            if len - v.s < NEAR {
                                if to == Some(x.right.1) {
                                    tally.near_right[k] += 1.0;
                                } else if to == Some(x.straight.1) {
                                    tally.near_straight[k] += 1.0;
                                } else {
                                    tally.near_other[k] += 1.0;
                                }
                            }
                            if to == Some(x.right.1) {
                                tally.right_on[k] += 1.0;
                                if kerb.iter().any(|a| a.s > v.s && next(m, a) == Some(x.straight.1)) {
                                    tally.right_behind_straight[k] += 1.0;
                                }
                            }
                        }
                        pending[w] = true;
                    }
                    was_green[w] = Some(green);
                }
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            for (w, x) in watched.iter().enumerate() {
                if !pending[w] {
                    continue;
                }
                pending[w] = false;
                let last = meso.cell_vehicles(x.link, meso.densities(x.link).len() - 1);
                tally.meso_greens[x.kind] += 1;
                tally.meso_right[x.kind] += last[x.right.0];
                tally.meso_straight[x.kind] += last[x.straight.0];
            }
            meso.step();
        }
    }
    println!("{minutes} min; micro's kerb lane, the one lane leading on to a signalled right turn:");
    for (k, kn) in KINDS.iter().enumerate() {
        if tally.greens[k] == 0 {
            continue;
        }
        let (c, e) = (tally.greens[k] as f64, tally.meso_greens[k] as f64);
        let (rs, ss) = (tally.right_sent[k], tally.straight_sent_kerb[k]);
        println!("  {kn}: {} links' greens", tally.greens[k]);
        println!(
            "    straight on: {:.2} of its vehicle-seconds in the kerb lane; {ss:.0} sent on from it, standing {:.2} s each behind a right-turner with the right turn open and {:.2} s with it held",
            tally.straight_kerb[k] / (tally.straight_kerb[k] + tally.straight_other[k]),
            tally.straight_stood[k][0] / ss,
            tally.straight_stood[k][1] / ss
        );
        println!(
            "    right: {rs:.0} sent on, standing {:.2} s each with the way open and none ahead, {:.2} behind one bound straight on, {:.2} behind one bound right",
            tally.right_stood[k][0] / rs,
            tally.right_stood[k][1] / rs,
            tally.right_stood[k][2] / rs
        );
        println!(
            "    at a right turn's green start: within {NEAR} m of the kerb lane's end {:.2} bound right, {:.2} straight on, {:.2} elsewhere; {:.2} right-turners on it, {:.2} with one bound straight on ahead",
            tally.near_right[k] / c,
            tally.near_straight[k] / c,
            tally.near_other[k] / c,
            tally.right_on[k] / c,
            tally.right_behind_straight[k] / c
        );
        println!("    meso's last cell then: {:.2} bound right, {:.2} straight on", tally.meso_right[k] / e, tally.meso_straight[k] / e);
    }
    Ok(())
}
