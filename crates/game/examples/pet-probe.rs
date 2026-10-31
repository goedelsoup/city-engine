//! Which movements give micro's short post-encroachment times in the starter city over its first
//! `minutes` of game time (default 10), on the game's defaults at the lens's top speed. For each
//! arrival at a conflict point under SSAM's 5.0 s screen, the two vehicles' movements, left,
//! straight or right by their links' directions, whether they went on to the same link, and how
//! each crossed its line: on green, on amber, on red, or with no line. A left turn on green is
//! on its arrow if every lane it gives way to is red then, else permissive. For the permissive
//! ones, whether the turner stood or was moving as the first vehicle was last on the point, and
//! how far it was from its lane's end. Then, of every left turn that crossed on its permissive
//! green, how it came on to its lane, from the link before or from the lane beside, and whether
//! it came on nearer the lane's end than the stop set's stopping distance at its speed, which
//! micro does not ask to give way; for those, their speeds as they crossed and their PETs under
//! the screen. Then, of the arrivals after a vehicle that crossed on amber, those where it was
//! still on the point when the second vehicle's line turned green. Last, the shortest. With `SEED` set, the lens draws its
//! routes from that seed rather than the game's; seed 1 gives the game's own run.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     [SEED=n] cargo run --release -p game --example pet-probe -- [minutes]

use std::collections::{BTreeMap, HashMap};

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::network::{LaneId, LinkId};

/// A vehicle's speed and metres to its lane's end at the end of each step, by step.
type Track = Vec<(u64, f64, f64)>;

const SCREEN: f64 = 5.0;
const MOVES: [&str; 3] = ["left", "straight", "right"];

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
    // Each vehicle's lane the step before, and the link each went on to from each lane's end.
    let mut last: HashMap<u64, LaneId> = HashMap::new();
    let mut onto: HashMap<(u64, LaneId), LinkId> = HashMap::new();
    // Each vehicle on a lane that gives way, each step's end: its speed and metres to the lane's
    // end, by step.
    let mut on_yield: HashMap<(u64, LaneId), Track> = HashMap::new();
    // Each vehicle on a lane that gives way, as it came on: whether from the lane beside, and
    // its speed and metres to the lane's end.
    let mut came: HashMap<(u64, LaneId), (bool, f64, f64)> = HashMap::new();
    let stop = MicroDefaults::load(&root)?.stop.1;
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        let gr = m.graph();
        for v in m.vehicles() {
            let beside = last.get(&v.id).is_some_and(|&before| before != v.lane && gr.lane(before).link == gr.lane(v.lane).link);
            if let Some(&before) = last.get(&v.id) {
                if gr.lane(before).link != gr.lane(v.lane).link {
                    onto.insert((v.id, before), gr.lane(v.lane).link);
                }
            }
            if m.yields_to(v.lane).is_some() {
                came.entry((v.id, v.lane)).or_insert((beside, v.v, gr.lane_length(v.lane) - v.s));
            }
            last.insert(v.id, v.lane);
            if m.yields_to(v.lane).is_some() {
                let step = (m.time() / MICRO_STEP).round() as u64;
                on_yield.entry((v.id, v.lane)).or_default().push((step, v.v, gr.lane_length(v.lane) - v.s));
            }
        }
    }
    let m = g.lens().micro();
    let gr = m.graph();
    let log = m.log();
    let dir = |k: LinkId| {
        let lk = gr.link(k);
        let (a, b) = (gr.junction(lk.from).position, gr.junction(lk.to).position);
        [b[0] - a[0], b[1] - a[1]]
    };
    let movement = |lane: LaneId, to: LinkId| {
        let (u, w) = (dir(gr.lane(lane).link), dir(to));
        let cross = u[0] * w[1] - u[1] * w[0];
        if cross.abs() < 1e-6 {
            1
        } else if cross > 0.0 {
            0
        } else {
            2
        }
    };
    let crossed: HashMap<(u64, LaneId), (f64, bool, bool)> =
        log.crossings.iter().map(|c| ((c.vehicle, c.lane), (c.t, c.on_amber, c.on_red))).collect();
    let speed: HashMap<(u64, LaneId), f64> = log.crossings.iter().map(|c| ((c.vehicle, c.lane), c.v)).collect();
    // How a vehicle crossed the end of `lane`: on its arrow, permissive green, green, amber, red,
    // or with no line.
    let how = |id: u64, lane: LaneId| -> &'static str {
        let Some(&(t, amber, red)) = crossed.get(&(id, lane)) else { return "no line" };
        if red {
            return "red";
        }
        if amber {
            return "amber";
        }
        match m.yields_to(lane) {
            Some((to, _)) => {
                // The step began a step before its end.
                let at = t - MICRO_STEP;
                if to.iter().all(|&o| m.stop_line(o).is_some_and(|l| l.is_red(at))) {
                    "arrow"
                } else {
                    "permissive"
                }
            }
            None => "green",
        }
    };
    let describe = |id: u64, lane: LaneId| -> (String, Option<LinkId>) {
        let to = onto.get(&(id, lane)).copied();
        let mv = to.map_or("?", |to| MOVES[movement(lane, to)]);
        (format!("{mv} on {}", how(id, lane)), to)
    };
    let all = log.conflicts.len();
    let mut short: Vec<_> = log.conflicts.iter().filter(|c| c.pet < SCREEN).collect();
    short.sort_by(|a, b| a.pet.total_cmp(&b.pet));
    let least = short.first().map_or(f64::NAN, |c| c.pet);
    println!("{minutes} min: {all} arrivals after the crossing stream, {} under {SCREEN} s, least {least:.2} s", short.len());
    let mut kinds: BTreeMap<(String, String, bool), (usize, f64)> = BTreeMap::new();
    for c in &short {
        let (first, to1) = describe(c.first, c.lanes.0);
        let (second, to2) = describe(c.second, c.lanes.1);
        let merge = to1.is_some() && to1 == to2;
        let e = kinds.entry((first, second, merge)).or_insert((0, f64::INFINITY));
        e.0 += 1;
        e.1 = e.1.min(c.pet);
    }
    let mut kinds: Vec<_> = kinds.into_iter().collect();
    kinds.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.1 .1.total_cmp(&b.1 .1)));
    println!("  by the first vehicle's movement, then the second's, and whether they went on to one link:");
    for ((first, second, merge), (n, least)) in &kinds {
        let merge = if *merge { ", onto one link" } else { "" };
        println!("    {first}, then {second}{merge}: {n}, least {least:.2} s");
    }
    // Each permissive left turn under the screen: as the first vehicle was last on the point, the
    // turner's speed and metres to its lane's end.
    let p = m.idm();
    let at_clear = |c: &&&sim_core::micro::Conflict| {
        let step = ((c.t - c.pet) / MICRO_STEP).round() as u64;
        on_yield.get(&(c.second, c.lanes.1)).and_then(|r| r.iter().find(|e| e.0 == step)).map(|e| (e.1, e.2))
    };
    let permissive: Vec<_> = short.iter().filter(|c| how(c.second, c.lanes.1) == "permissive").collect();
    let (mut standing, mut rolling) = (Vec::new(), Vec::new());
    for c in &permissive {
        if let Some((v, d)) = at_clear(c) {
            if v < 0.1 {
                standing.push((c.pet, d))
            } else {
                rolling.push((c.pet, v, d))
            }
        }
    }
    let least = |x: &mut dyn Iterator<Item = f64>| x.fold(f64::INFINITY, f64::min);
    println!(
        "  of {} permissive left turns under {SCREEN} s, as the first vehicle was last on the point {} turners stood, least PET {:.2} s, nearest {:.3} m from their lane's end, and {} were moving, least PET {:.2} s; sqrt(2 s0 / a) is {:.3} s",
        permissive.len(),
        standing.len(),
        least(&mut standing.iter().map(|e| e.0)),
        least(&mut standing.iter().map(|e| e.1)),
        rolling.len(),
        least(&mut rolling.iter().map(|e| e.0)),
        (2.0 * p.s0 / p.a).sqrt()
    );
    rolling.sort_by(|a, b| a.0.total_cmp(&b.0));
    let shown: Vec<String> = rolling.iter().take(8).map(|(pet, v, d)| format!("{pet:.2} s from {v:.2} m/s {d:.2} m short")).collect();
    println!("  the moving turners' shortest: {}", shown.join("; "));
    // Every left turn that crossed on its permissive green, by how it came on to its lane, and
    // whether it came on inside its stopping distance.
    let mut ways: BTreeMap<(bool, bool), Vec<f64>> = BTreeMap::new();
    let mut inside: Vec<(u64, LaneId)> = Vec::new();
    for c in log.crossings.iter().filter(|c| m.yields_to(c.lane).is_some() && how(c.vehicle, c.lane) == "permissive") {
        let Some(&(beside, v, d)) = came.get(&(c.vehicle, c.lane)) else { continue };
        let committed = stop.stopping_distance(v) > d;
        ways.entry((beside, committed)).or_default().push(c.v);
        if committed {
            inside.push((c.vehicle, c.lane));
        }
    }
    let median = |x: &mut Vec<f64>| {
        x.sort_by(f64::total_cmp);
        x.get(x.len() / 2).copied().unwrap_or(f64::NAN)
    };
    println!("  left turns that crossed on their permissive green, by how they came on to their lane:");
    for ((beside, committed), speeds) in &mut ways {
        let from = if *beside { "from the lane beside" } else { "from the link before" };
        let within = if *committed { "inside" } else { "outside" };
        println!("    {from}, {within} their stopping distance: {}, crossing at a median {:.2} m/s", speeds.len(), median(speeds));
    }
    let theirs: Vec<_> =
        short.iter().filter(|c| inside.contains(&(c.first, c.lanes.0)) || inside.contains(&(c.second, c.lanes.1))).collect();
    let shown: Vec<String> = theirs.iter().take(8).map(|c| format!("{:.2} s", c.pet)).collect();
    println!(
        "  of those inside, {} in an arrival under {SCREEN} s, first {}, second {}: {}",
        theirs.len(),
        theirs.iter().filter(|c| inside.contains(&(c.first, c.lanes.0))).count(),
        theirs.iter().filter(|c| inside.contains(&(c.second, c.lanes.1))).count(),
        shown.join(", ")
    );
    // Arrivals after a vehicle that crossed on amber, and those where it was still on the point
    // as the second's line turned green: the all-red was spent before it left.
    let after_amber: Vec<_> = log.conflicts.iter().filter(|c| how(c.first, c.lanes.0) == "amber").collect();
    let mut overstayed: Vec<f64> = after_amber
        .iter()
        .filter(|c| {
            let went = crossed.get(&(c.first, c.lanes.0)).map_or(f64::NAN, |e| e.0);
            m.stop_line(c.lanes.1).is_some_and(|l| !l.is_green(went) && l.is_green(c.t - c.pet))
        })
        .map(|c| c.pet)
        .collect();
    overstayed.sort_by(f64::total_cmp);
    let shown: Vec<String> = overstayed.iter().take(8).map(|p| format!("{p:.2} s")).collect();
    println!(
        "  of {} arrivals after a vehicle that crossed on amber, {} had it still on the point as their line turned green: {}",
        after_amber.len(),
        overstayed.len(),
        shown.join(", ")
    );
    println!("  the shortest:");
    for c in short.iter().take(10) {
        let (first, _) = describe(c.first, c.lanes.0);
        let (second, _) = describe(c.second, c.lanes.1);
        println!(
            "    {:.2} s at {:.1} s: {} from lane {} {first}, then {} from lane {} {second} at {:.2} m/s",
            c.pet,
            c.t,
            c.first,
            c.lanes.0 .0,
            c.second,
            c.lanes.1 .0,
            speed.get(&(c.second, c.lanes.1)).copied().unwrap_or(f64::NAN)
        );
    }
    Ok(())
}
