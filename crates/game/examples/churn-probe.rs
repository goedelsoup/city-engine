//! How micro's vehicles change lane in the starter city over its first `minutes` of game time
//! (default 10), on the game's defaults at the lens's top speed. A change is a vehicle on another
//! lane of the same link than the step before. It is a reversal when the vehicle's next change
//! on that link takes it back to the lane it left, and that within 10 s. Changes are split by
//! the vehicle's speed, standing below 0.1 m/s, by whether its lane's line was green, and by
//! whether it was a queue's head on its free start the step before, and those last by whether
//! micro's own record of the step has the change made for the vehicle's route. Last,
//! the vehicles that changed most. With `SEED` set, the lens draws its routes from that seed
//! rather than the game's; seed 1 gives the game's own run. A probe; output is evidence about
//! the engine, never about cities.
//!
//!     [SEED=n] cargo run --release -p game --example churn-probe -- [minutes]

use std::collections::HashMap;

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::network::LaneId;

const STANDING: f64 = 0.1;
const BACK: f64 = 10.0;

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
    // Each vehicle's lane the step before, and its last change: from, to, when.
    let mut last: HashMap<u64, LaneId> = HashMap::new();
    // Whether each vehicle was a queue's head on its free start the step before.
    let mut was_free: HashMap<u64, bool> = HashMap::new();
    let mut free_changes = 0usize;
    // Changes seen, and those by a head on its free start, that micro made for a route.
    let (mut for_route, mut free_for_route) = (0usize, 0usize);
    let mut change: HashMap<u64, (LaneId, LaneId, f64)> = HashMap::new();
    let mut per_vehicle: HashMap<u64, usize> = HashMap::new();
    let (mut changes, mut reversals, mut standing, mut not_green) = (0usize, 0usize, 0usize, 0usize);
    let mut gaps: Vec<f64> = Vec::new();
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        let t = m.time();
        let gr = m.graph();
        let urged: HashMap<u64, bool> = m.changed_lanes().iter().map(|&(id, _, _, u)| (id, u)).collect();
        for v in m.vehicles() {
            if let Some(&before) = last.get(&v.id) {
                if before != v.lane && gr.lane(before).link == gr.lane(v.lane).link {
                    changes += 1;
                    let route = urged.get(&v.id) == Some(&true);
                    for_route += usize::from(route);
                    if was_free.get(&v.id) == Some(&true) {
                        free_changes += 1;
                        free_for_route += usize::from(route);
                    }
                    *per_vehicle.entry(v.id).or_default() += 1;
                    if v.v < STANDING {
                        standing += 1;
                    }
                    if m.stop_line(v.lane).is_some_and(|l| !l.is_green(t)) {
                        not_green += 1;
                    }
                    if let Some(&(from, to, at)) = change.get(&v.id) {
                        if to == before && from == v.lane && gr.lane(from).link == gr.lane(v.lane).link {
                            gaps.push(t - at);
                            if t - at <= BACK {
                                reversals += 1;
                            }
                        }
                    }
                    change.insert(v.id, (before, v.lane, t));
                }
            }
            last.insert(v.id, v.lane);
            was_free.insert(v.id, m.is_free_starting(v.id));
        }
    }
    let log = g.lens().micro().log();
    gaps.sort_by(f64::total_cmp);
    let median = gaps.get(gaps.len() / 2).copied().unwrap_or(f64::NAN);
    println!(
        "{minutes} min: {changes} lane changes seen, micro's log {} ({} for routes), by {} vehicles",
        log.lane_changes,
        log.route_changes,
        per_vehicle.len()
    );
    println!("  standing {standing}, on a lane whose line is not green {not_green}, by a queue's head on its free start {free_changes}");
    println!("  for a route {for_route} of those seen, {free_for_route} of those by a queue's head on its free start");
    println!("  back to the lane left: {} in all, {reversals} within {BACK} s, the median after {median:.2} s", gaps.len());
    let mut most: Vec<(u64, usize)> = per_vehicle.into_iter().collect();
    most.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let top: Vec<String> = most.iter().take(5).map(|(id, n)| format!("{id}: {n}")).collect();
    println!("  most changes by one vehicle: {}", top.join(", "));
    Ok(())
}
