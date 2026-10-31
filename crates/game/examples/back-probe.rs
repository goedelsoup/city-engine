//! Which of micro's lane changes in the starter city go back to the lane left within 10 s, over
//! its first `minutes` of game time (default 10), on the game's defaults at the lens's top speed.
//! Each change is taken from micro's own record, with whether it was made for the vehicle's
//! route or by MOBIL's incentive. Each reversal is split by how its two changes were made, by
//! whether the vehicle's route beyond its link changed between them, and by whether each lane's
//! line was green as it was taken, and by whether the vehicle that had been behind it in the
//! lane it left changed into the lane it took before it went back, and how; with, for each
//! change, the vehicle's speed and the gap to and speed of what was ahead of it in the lane it
//! took, how many first changed within 10 s of coming on to micro, and how many went back with
//! the same vehicles ahead in each lane as when they left. Last, the quickest. With `SEED` set,
//! the lens draws its routes from that seed rather than the game's; seed 1 gives the game's own
//! run. A probe; output is evidence about the engine, never about cities.
//!
//!     [SEED=n] cargo run --release -p game --example back-probe -- [minutes]

use std::collections::{BTreeMap, HashMap};

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::Route;
use sim_core::network::{LaneId, LinkId};

const BACK: f64 = 10.0;

/// A change as made: when, the lane left, the lane taken, whether for the route, the links its
/// route goes on to beyond this one, its speed, whether the lane taken's line was green, and the
/// gap to and speed of the vehicle ahead in the lane taken, if any, and the vehicle behind it in
/// the lane left.
#[derive(Clone)]
struct Change {
    t: f64,
    from: LaneId,
    to: LaneId,
    urged: bool,
    onward: Vec<LinkId>,
    v: f64,
    green: bool,
    ahead: Option<(f64, f64)>,
    behind: Option<u64>,
    /// The vehicles ahead in the lane taken and in the lane left.
    leaders: (Option<u64>, Option<u64>),
}

/// A kind of reversal's tally: how many, how soon each went back, how many first changed soon
/// after coming on to micro, and how many went back with the same vehicles ahead.
#[derive(Default)]
struct Tally {
    n: usize,
    after: Vec<f64>,
    new: usize,
    same: usize,
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let mut g = match std::env::var("SEED") {
        Ok(s) => {
            let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
            let city = StarterCity::parse(&text)?;
            let (micro, meso, macro_) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
            let mut g = Game::with_seed(&city, micro, &meso, &macro_, s.parse().map_err(|_| format!("not a seed: {s}"))?);
            g.set_walkers(&PedestrianDefaults::load(&root)?)?;
            g
        }
        Err(_) => Game::load(&root)?,
    };
    g.set_speed(LENS_MAX_SPEED);
    let mut last: HashMap<u64, Change> = HashMap::new();
    // Every change each vehicle made.
    let mut history: HashMap<u64, Vec<Change>> = HashMap::new();
    // When each vehicle was first seen on micro.
    let mut seen: HashMap<u64, f64> = HashMap::new();
    let mut changes = 0usize;
    let mut urged = 0usize;
    let mut reversals: Vec<(u64, Change, Change)> = Vec::new();
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        // A frame may run more than one micro step; read each step's record.
        let before = g.lens().micro().time();
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        assert!(m.time() - before <= MICRO_STEP * 1.5, "a frame ran more than one step; the probe reads only the last");
        let t = m.time();
        let gr = m.graph();
        for v in m.vehicles() {
            seen.entry(v.id).or_insert(t);
        }
        for &(id, from, to, by_route) in m.changed_lanes() {
            changes += 1;
            urged += usize::from(by_route);
            let Some(veh) = m.vehicle(id) else { continue };
            // A vehicle may change lane and leave the link in the same step; it is read as it
            // was on the lane it took, past that lane's end.
            let gone = veh.lane != to;
            let (leg, s) = if gone { (veh.leg() - 1, gr.lane_length(to) + veh.s) } else { (veh.leg(), veh.s) };
            let onward = match veh.route() {
                Route::Path(p) => p.iter().skip(leg + 1).map(|&l| gr.lane(l).link).collect(),
                _ => Vec::new(),
            };
            let first_ahead = |lane: LaneId| m.vehicles().iter().filter(|o| o.lane == lane && o.s > s).min_by(|a, b| a.s.total_cmp(&b.s));
            let ahead = first_ahead(to).map(|o| (o.s - s - m.vehicle_length(), o.v));
            let leaders = (first_ahead(to).map(|o| o.id), first_ahead(from).map(|o| o.id));
            let behind = m.vehicles().iter().filter(|o| o.lane == from && o.s < s).max_by(|a, b| a.s.total_cmp(&b.s)).map(|o| o.id);
            let green = m.stop_line(to).is_none_or(|l| l.is_green(t));
            let c = Change { t, from, to, urged: by_route, onward, v: veh.v, green, ahead, behind, leaders };
            if let Some(p) = last.get(&id) {
                if p.from == to && p.to == from && t - p.t <= BACK + 1e-9 {
                    reversals.push((id, p.clone(), c.clone()));
                }
            }
            history.entry(id).or_default().push(c.clone());
            last.insert(id, c);
        }
    }
    let kind = |u: bool| if u { "route" } else { "MOBIL" };
    let line = |gr: bool| if gr { "green" } else { "not green" };
    println!("{minutes} min: {changes} lane changes, {urged} for routes; {} went back within {BACK} s", reversals.len());
    // Whether the vehicle behind at the first change followed it into the lane it took before
    // it went back, and how.
    let followed = |a: &Change, b: &Change| -> &'static str {
        let Some(f) = a.behind else { return "none behind" };
        match history.get(&f).and_then(|h| h.iter().find(|c| c.from == a.from && c.to == a.to && c.t > a.t - 1e-9 && c.t < b.t + 1e-9)) {
            Some(c) if c.urged => "the one behind followed for its route",
            Some(_) => "the one behind followed by MOBIL",
            None => "the one behind stayed",
        }
    };
    let mut by: BTreeMap<(String, bool, &str), Tally> = BTreeMap::new();
    for (id, a, b) in &reversals {
        let key = (
            format!("{} into a lane {}, then {} into a lane {}", kind(a.urged), line(a.green), kind(b.urged), line(b.green)),
            a.onward != b.onward,
            followed(a, b),
        );
        let e = by.entry(key).or_default();
        e.n += 1;
        e.after.push(b.t - a.t);
        e.new += usize::from(a.t - seen[id] <= BACK);
        e.same += usize::from(a.leaders == (b.leaders.1, b.leaders.0));
    }
    println!("  by how each change was made and its lane's line, whether the route beyond the link changed between, and what the vehicle behind did:");
    for ((k, rerouted, f), Tally { n, after: mut gaps, new, same }) in by {
        gaps.sort_by(f64::total_cmp);
        let rerouted = if rerouted { ", route changed" } else { "" };
        println!("    {k}{rerouted}; {f}: {n}, the median after {:.2} s; {new} first changed within {BACK} s of coming on to micro; {same} with the same vehicles ahead", gaps[gaps.len() / 2]);
    }
    let ahead = |a: Option<(f64, f64)>| a.map_or("nothing ahead".to_string(), |(gap, v)| format!("{gap:.1} m to one at {v:.2} m/s"));
    reversals.sort_by(|a, b| (a.2.t - a.1.t).total_cmp(&(b.2.t - b.1.t)));
    println!("  the quickest:");
    for (id, a, b) in reversals.iter().take(12) {
        println!(
            "    {id} after {:.2} s at {:.1} s: {} {}->{} at {:.2} m/s, {}; {} back at {:.2} m/s, {}; {}",
            b.t - a.t,
            a.t,
            kind(a.urged),
            a.from.0,
            a.to.0,
            a.v,
            ahead(a.ahead),
            kind(b.urged),
            b.v,
            ahead(b.ahead),
            followed(a, b)
        );
    }
    Ok(())
}
