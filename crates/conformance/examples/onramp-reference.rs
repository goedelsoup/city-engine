//! A second, independent build of the on-ramp run, to say whether the engine's peaks come
//! from its micro simulation or from the run as the harness reads it.
//!
//!     cargo run --release -p conformance --example onramp-reference -- [flags] [politeness [seed]]
//!
//! Nothing here comes from sim-core. The road, the IDM, MOBIL's two criteria, the update and
//! the counting are written again from the source's description, as traffic-design's
//! decision engine-pack-mobil-fixture quotes it at `b06775a9`, in a few hundred lines with no
//! lane graph: a straight road of two lanes and a merge lane beside it. The road and vehicles
//! are written out as the finding states them; the IDM's values are the pack's
//! `mobil-onramp-p0` scenario's, δ and s1 among them; MOBIL's b_safe and Δa_th are the pack's
//! `kesting-treiber-helbing-2007` set; and every value the source leaves unstated is the
//! harness rule of the same name in conformance/harness.toml. Like the harness, it floors the IDM's desired gap, updates
//! ballistically, spaces arrivals regularly and has ramp vehicles leave the merge lane by
//! MOBIL's incentive at p 0.
//!
//! It differs from the engine where the engine's choices are its own: its vehicles draw from
//! their own random stream, each inflow on seed × 1000 + its index, and by default every
//! vehicle decides from the state at the step's start, as the engine's do, but with no lane
//! graph and no junctions. `--sequential` instead has each vehicle, front to back, decide
//! from the state the changes before it in that step left. `--wait=<s>` bars a vehicle from
//! changing again within that time of its last change, which the source does not state; it is
//! a probe, from no source.
//!
//! By default a cell's density is the mean number of vehicles in it over its time, per metre
//! and lane, as the harness reads the source's "average density". `--detector` reads it
//! instead from a virtual detector at the section's start, as the source measures the mean
//! speeds of its Figure 4: the vehicles crossing it in the cell's minute, both lanes, give a
//! flow Q and the mean of their speeds V, and the density is Q / V per lane.
//! `--detector-harmonic` takes the harmonic mean of their speeds for V instead. Each is a
//! probe of the measure. Output is evidence about the engine, never about cities, and the
//! fixtures' bands are not tuned to.

use std::collections::BTreeMap;

use pack::defaults::{corpora_names, load_choices, ChoicesFile};

/// From the main road's start, m: the ramp, the merge lane's end, where a vehicle stands, and
/// the road's end; the measuring section; a cell's length and time.
const RAMP: f64 = 7500.0;
const MERGE_END: f64 = 7800.0;
const ROAD_END: f64 = 10_000.0;
const SECTION: (f64, f64) = (5000.0, 6000.0);
const CELL: (f64, f64) = (1000.0, 60.0);

fn rule(rules: &ChoicesFile, id: &str) -> Result<f64, String> {
    let c = rules.get(id).ok_or_else(|| format!("conformance/harness.toml has no {id}"))?;
    let v = c.as_f64().ok_or_else(|| format!("harness rule {id} is not a number"))?;
    Ok(c.unit.map_or(v, |u| u.to_si(v)))
}

/// SplitMix64, written again so the stream is this probe's own.
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The run's IDM, the same for every vehicle but its v0 and length.
struct Idm {
    t: f64,
    a: f64,
    b: f64,
    s0: f64,
    s1: f64,
    delta: f64,
}

impl Idm {
    /// Acceleration at `v` with desired speed `v0`, behind a leader at (gap, speed) if any.
    fn acc(&self, v: f64, v0: f64, lead: Option<(f64, f64)>) -> f64 {
        let free = 1.0 - (v / v0).powf(self.delta);
        let Some((gap, v_lead)) = lead else { return self.a * free };
        let dynamic = (v * self.t + v * (v - v_lead) / (2.0 * (self.a * self.b).sqrt())).max(0.0);
        let s_star = self.s0 + self.s1 * (v / v0).sqrt() + dynamic;
        self.a * (free - (s_star / gap.max(1e-3)).powi(2))
    }

    /// The speed at which `gap` is the equilibrium gap, by bisection.
    fn equilibrium(&self, v0: f64, gap: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, v0);
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if self.acc(mid, v0, Some((gap, mid))) > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }
}

#[derive(Clone, Copy)]
struct Vehicle {
    /// Front, m from the main road's start.
    x: f64,
    v: f64,
    /// 0 the merge lane and the ramp before it, 1 the kerb lane, 2 the other.
    lane: usize,
    v0: f64,
    length: f64,
    changed_at: f64,
}

/// How a cell's density is read.
#[derive(Clone, Copy, PartialEq)]
enum Density {
    /// The mean count in the cell over its time.
    Count,
    /// Q / V at a detector at the section's start, V the arithmetic mean of the speeds.
    Detector,
    /// The same, V the harmonic mean.
    DetectorHarmonic,
}

struct Run {
    idm: Idm,
    density: Density,
    politeness: f64,
    b_safe: f64,
    threshold: f64,
    sequential: bool,
    wait: f64,
    ramp_length: f64,
    dt: f64,
    warm_up: f64,
    duration: f64,
}

/// Each lane's vehicles, back to front.
fn by_lane(vs: &[Vehicle]) -> [Vec<usize>; 3] {
    let mut lanes: [Vec<usize>; 3] = Default::default();
    for (i, v) in vs.iter().enumerate() {
        lanes[v.lane].push(i);
    }
    for l in &mut lanes {
        l.sort_by(|&a, &b| vs[a].x.total_cmp(&vs[b].x));
    }
    lanes
}

/// The gap and speed of what is ahead of a front at `x` in lane `lane`, whose vehicles are
/// `on`, leaving out `me`: the first vehicle at or past `x`, or on the merge lane the vehicle
/// standing at its end, whichever is nearer.
fn ahead(vs: &[Vehicle], on: &[usize], lane: usize, x: f64, me: Option<usize>) -> Option<(f64, f64)> {
    let k = on.partition_point(|&i| vs[i].x < x);
    let mut lead = on[k..].iter().find(|&&i| Some(i) != me).map(|&i| (vs[i].x - vs[i].length - x, vs[i].v));
    if lane == 0 && x < MERGE_END && lead.is_none_or(|l| MERGE_END - x < l.0) {
        lead = Some((MERGE_END - x, 0.0));
    }
    lead
}

fn acc_of(r: &Run, vs: &[Vehicle], lanes: &[Vec<usize>; 3], i: usize) -> f64 {
    let v = &vs[i];
    r.idm.acc(v.v, v.v0, ahead(vs, &lanes[v.lane], v.lane, v.x + 1e-9, Some(i)))
}

/// One pass of MOBIL's symmetric rules. Simultaneous, as the engine's: every vehicle decides
/// from the step's start, and one whose neighbours, old or new, have moved waits. Sequential:
/// front to back, each from the state the changes before it left.
fn change_lanes(r: &Run, vs: &mut [Vehicle], acc: &mut [f64], t: f64) {
    let n = vs.len();
    let mut lanes = by_lane(vs);
    let mut touched = vec![false; n];
    let mut order: Vec<usize> = (0..n).collect();
    if r.sequential {
        order.sort_by(|&a, &b| vs[b].x.total_cmp(&vs[a].x));
    }
    let mut moves = Vec::new();
    for &c in &order {
        let me = vs[c];
        if touched[c] || t - me.changed_at < r.wait {
            continue;
        }
        // Ramp vehicles move out only along the merge lane; through vehicles never move in.
        let target = match me.lane {
            0 if (RAMP..MERGE_END).contains(&me.x) => 1,
            0 => continue,
            1 => 2,
            _ => 1,
        };
        let own = &lanes[me.lane];
        let pos = own.iter().position(|&j| j == c).expect("on its lane");
        let (old_follower, old_leader) = (pos.checked_sub(1).map(|k| own[k]), own.get(pos + 1).copied());
        let into = &lanes[target];
        let k = into.partition_point(|&j| vs[j].x < me.x);
        let (new_follower, new_leader) = (k.checked_sub(1).map(|k| into[k]), into.get(k).copied());
        let near: Vec<usize> = [old_follower, old_leader, new_follower, new_leader].into_iter().flatten().collect();
        if near.iter().any(|&j| touched[j]) {
            continue;
        }
        if new_leader.is_some_and(|j| vs[j].x - vs[j].length - me.x <= 0.0)
            || new_follower.is_some_and(|j| me.x - me.length - vs[j].x <= 0.0)
        {
            continue;
        }
        let a_c = r.idm.acc(me.v, me.v0, ahead(vs, into, target, me.x, None));
        let mut gain_n = 0.0;
        if let Some(j) = new_follower {
            let f = vs[j];
            let a_n = r.idm.acc(f.v, f.v0, Some((me.x - me.length - f.x, me.v)));
            if a_n < -r.b_safe {
                continue;
            }
            gain_n = a_n - acc[j];
        }
        let mut gain_o = 0.0;
        if let Some(j) = old_follower {
            let f = vs[j];
            let lead = ahead(vs, own, me.lane, me.x + 1e-9, Some(c)).map(|(gap, v)| (gap + me.x - f.x, v));
            gain_o = r.idm.acc(f.v, f.v0, lead) - acc[j];
        }
        let p = if me.lane == 0 { 0.0 } else { r.politeness };
        if a_c - acc[c] + p * (gain_n + gain_o) <= r.threshold {
            continue;
        }
        if r.sequential {
            vs[c].lane = target;
            vs[c].changed_at = t;
            lanes = by_lane(vs);
            for j in near.into_iter().chain([c]) {
                acc[j] = acc_of(r, vs, &lanes, j);
            }
        } else {
            for j in near.into_iter().chain([c]) {
                touched[j] = true;
            }
            moves.push((c, target));
        }
    }
    if !moves.is_empty() {
        for (c, target) in moves {
            vs[c].lane = target;
            vs[c].changed_at = t;
        }
        let lanes = by_lane(vs);
        for (j, a) in acc.iter_mut().enumerate() {
            *a = acc_of(r, vs, &lanes, j);
        }
    }
}

/// One inflow per main lane, veh/s, on one seed: each cell's density per metre and lane and
/// rate per metre of road and second, and the vehicles left waiting to enter.
fn run(r: &Run, inflow: f64, ramp_inflow: f64, seed: u64) -> (Vec<(f64, f64)>, usize) {
    let mut rng = Rng(seed);
    let draw = |rng: &mut Rng| {
        let (v0, length) = if rng.uniform() < 0.8 { (120.0 / 3.6, 4.0) } else { (80.0 / 3.6, 12.0) };
        (v0 * (0.8 + 0.4 * rng.uniform()), length)
    };
    // Each entry: its lane, place, headway, next due time and the vehicle drawn to enter next.
    let mut entries = [
        (1, 0.0, 1.0 / inflow, 0.0, draw(&mut rng)),
        (2, 0.0, 1.0 / inflow, 0.0, draw(&mut rng)),
        (0, RAMP - r.ramp_length, 1.0 / ramp_inflow, 0.0, draw(&mut rng)),
    ];
    let steps_per_cell = (CELL.1 / r.dt).round() as usize;
    let cells_in_time = (r.duration / CELL.1).floor() as usize;
    let (mut changes, mut occupancy) = (vec![0usize; cells_in_time], vec![0usize; cells_in_time]);
    // At the detector, each cell's crossings, sum of speeds and sum of their inverses.
    let mut crossings = vec![(0usize, 0.0, 0.0); cells_in_time];
    let mut vs: Vec<Vehicle> = Vec::new();
    let (mut t, mut step) = (0.0, 0usize);
    while t + 0.5 * r.dt < r.warm_up + r.duration {
        let lanes = by_lane(&vs);
        for e in entries.iter_mut() {
            if t + 1e-9 < e.3 {
                continue;
            }
            let (v0, length) = e.4;
            let v = match ahead(&vs, &lanes[e.0], e.0, e.1, None) {
                None => v0,
                Some((gap, _)) if gap <= r.idm.s0 => continue,
                Some((gap, v_lead)) => r.idm.equilibrium(v0, gap).min(v_lead + (2.0 * r.idm.b * (gap - r.idm.s0)).sqrt()),
            };
            vs.push(Vehicle { x: e.1, v, lane: e.0, v0, length, changed_at: f64::NEG_INFINITY });
            e.3 += e.2;
            e.4 = draw(&mut rng);
        }
        let lanes = by_lane(&vs);
        let mut acc: Vec<f64> = (0..vs.len()).map(|i| acc_of(r, &vs, &lanes, i)).collect();
        let before: Vec<usize> = vs.iter().map(|v| v.lane).collect();
        let behind: Vec<bool> = vs.iter().map(|v| v.x < SECTION.0).collect();
        change_lanes(r, &mut vs, &mut acc, t);
        for (v, a) in vs.iter_mut().zip(&acc) {
            let nv = v.v + a * r.dt;
            if nv < 0.0 {
                v.x += -v.v * v.v / (2.0 * a);
                v.v = 0.0;
            } else {
                v.x += 0.5 * (v.v + nv) * r.dt;
                v.v = nv;
            }
        }
        t += r.dt;
        if t > r.warm_up + 1e-9 {
            let k = step / steps_per_cell;
            step += 1;
            if k >= cells_in_time {
                break;
            }
            for ((v, &was), &behind) in vs.iter().zip(&before).zip(&behind) {
                if was != 0 && (SECTION.0..SECTION.1).contains(&v.x) {
                    occupancy[k] += 1;
                    changes[k] += usize::from(v.lane != was);
                }
                if v.lane != 0 && behind && v.x >= SECTION.0 && v.v > 0.0 {
                    let c = &mut crossings[k];
                    *c = (c.0 + 1, c.1 + v.v, c.2 + 1.0 / v.v);
                }
            }
        }
        vs.retain(|v| v.x < ROAD_END);
    }
    let last = t - r.dt;
    let waiting = entries.iter().map(|e| if last + 1e-9 >= e.3 { ((last - e.3) / e.2).floor() as usize + 1 } else { 0 }).sum();
    let lane_area = CELL.0 * 2.0 * steps_per_cell as f64;
    let density = |o: usize, (n, sum, inverse): (usize, f64, f64)| match r.density {
        Density::Count => o as f64 / lane_area,
        _ if n == 0 => 0.0,
        Density::Detector => n as f64 / CELL.1 / (sum / n as f64) / 2.0,
        Density::DetectorHarmonic => n as f64 / CELL.1 * (inverse / n as f64) / 2.0,
    };
    let cells =
        changes.iter().zip(&occupancy).zip(&crossings).map(|((&n, &o), &x)| (density(o, x), n as f64 / (CELL.0 * CELL.1))).collect();
    (cells, waiting)
}

fn main() -> Result<(), String> {
    let flag = |f: &str| std::env::args().any(|a| a == f);
    let wait = std::env::args()
        .find_map(|a| a.strip_prefix("--wait=").map(str::to_owned))
        .map(|v| v.parse::<f64>().map_err(|_| format!("not a number: --wait={v}")))
        .transpose()?;
    let args: Vec<f64> = std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with("--"))
        .map(|a| a.parse().map_err(|_| format!("not a number: {a}")))
        .collect::<Result<_, _>>()?;
    let root = pack::repo_root()?;
    let corpora = corpora_names(&root.join("corpora.toml"))?;
    let known: Vec<&str> = corpora.iter().map(String::as_str).collect();
    let rules = load_choices(&root.join("conformance/harness.toml"), &known)?;
    let td = pack::load(&root.join("packs/traffic-design.json")).map_err(|e| e.to_string())?;
    let model = td.models.iter().find(|m| m.node == binding::MOBIL_NODE).ok_or("pack has no MOBIL model")?;
    let set = model.parameter_set("kesting-treiber-helbing-2007").ok_or("MOBIL has no kesting-treiber-helbing-2007 set")?;
    let scenario = td.scenarios.iter().find(|s| s.id == "mobil-onramp-p0").ok_or("pack has no mobil-onramp-p0 scenario")?;
    let q = |name: &str| scenario.get(name).and_then(|p| p.si()).ok_or_else(|| format!("mobil-onramp-p0 has no {name}"));
    let politeness = args.first().copied().unwrap_or(0.0);
    let mobil = binding::mobil(set, politeness)?;
    let seed = args.get(1).map_or(rule(&rules, "onramp-seed"), |s| Ok(*s))? as u64;
    let r = Run {
        density: if flag("--detector-harmonic") {
            Density::DetectorHarmonic
        } else if flag("--detector") {
            Density::Detector
        } else {
            Density::Count
        },
        idm: Idm {
            t: q("time_headway")?,
            a: q("max_acceleration")?,
            b: q("comfortable_deceleration")?,
            s0: q("jam_distance")?,
            s1: q("jam_distance_sqrt_term")?,
            delta: q("acceleration_exponent")?,
        },
        politeness,
        b_safe: mobil.b_safe,
        threshold: mobil.threshold,
        sequential: flag("--sequential"),
        wait: wait.unwrap_or(0.0),
        ramp_length: rule(&rules, "onramp-ramp-length")?,
        dt: 0.25,
        warm_up: rule(&rules, "onramp-warm-up")?,
        duration: rule(&rules, "onramp-duration")?,
    };
    let (step, width, min_cells) =
        (rule(&rules, "onramp-inflow-step")?, rule(&rules, "onramp-density-interval")?, rule(&rules, "onramp-min-cells")?);
    println!(
        "an independent build; changes {}{}; density {}",
        if r.sequential { "sequential, front to back" } else { "simultaneous, as the engine's" },
        wait.map_or(String::new(), |w| format!("; no change within {w} s of the last, a probe")),
        match r.density {
            Density::Count => "the mean count in each cell, as the harness's",
            Density::Detector => "Q / V at a detector at 5 km, V the arithmetic mean, a probe",
            Density::DetectorHarmonic => "Q / V at a detector at 5 km, V the harmonic mean, a probe",
        }
    );
    println!("p = {politeness}, seed {seed}; per hour and km of both lanes, density per km and lane");
    let mut by: BTreeMap<i64, (usize, f64)> = BTreeMap::new();
    let (lo, hi) = (100.0 / 3600.0, 1800.0 / 3600.0);
    let mut k = 0;
    while lo + k as f64 * step <= hi + 1e-9 {
        let inflow = lo + k as f64 * step;
        let (cells, waiting) = run(&r, inflow, 500.0 / 3600.0, seed * 1000 + k);
        let n = cells.len() as f64;
        println!(
            "inflow {:>5.0}/h/lane: mean density {:5.1}, mean rate {:6.0}; waiting {waiting}",
            inflow * 3600.0,
            cells.iter().map(|c| c.0).sum::<f64>() / n * 1000.0,
            cells.iter().map(|c| c.1).sum::<f64>() / n * 3.6e6
        );
        for (density, rate) in cells {
            let e = by.entry((density / width).floor() as i64).or_default();
            e.0 += 1;
            e.1 += rate;
        }
        k += 1;
    }
    let (at, rate) = by
        .into_iter()
        .filter(|(_, (n, _))| *n as f64 >= min_cells)
        .map(|(k, (n, sum))| (k as f64 * width, sum / n as f64))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .ok_or("no interval has enough cells")?;
    println!("peak: {:.0} per hour and km, at density {:.0} per km and lane", rate * 3.6e6, at * 1000.0);
    Ok(())
}
