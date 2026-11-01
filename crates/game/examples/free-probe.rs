//! How micro's queue heads use their free start in the starter city at its busiest hour, on
//! the meso example's run: the lens with the whole city in view, from empty, no walkers, over
//! `minutes` of game time (default 10). It counts the vehicle-steps on the free start, the lane
//! changes, a change being a vehicle on another lane of the same link than the step before,
//! those made by a vehicle on its free start the step before, and of those how many were off
//! it the step after. Last, the time in the city as the meso example reckons it. SEED, if set,
//! draws the lens's routes from another seed than the game's, and NOFREE, if set, runs micro
//! with no free start, every vehicle on its set's a. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     [SEED=n] [NOFREE=1] cargo run --release -p game --example free-probe -- [minutes]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::network::LaneId;

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (mut micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    if std::env::var("NOFREE").is_ok() {
        micro_d.free_start = None;
    }
    city.demand.starts_at = busiest_hour(&city, &macro_d) as f64;
    let mut g = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    g.set_speed(LENS_MAX_SPEED);
    // Each vehicle's lane and whether it was on its free start, the step before.
    let mut was: HashMap<u64, (LaneId, bool)> = HashMap::new();
    // Vehicles that changed lane from their free start, to be read the step after.
    let mut changed_free: Vec<u64> = Vec::new();
    let (mut steps, mut free_steps, mut changes, mut from_free, mut off_after) = (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut vs = 0.0;
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        let before = g.lens().time();
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        vs += g.lens().in_city() * (g.lens().time() - before);
        let m = g.lens().micro();
        let gr = m.graph();
        for id in changed_free.drain(..) {
            if m.vehicles().iter().any(|v| v.id == id) && !m.is_free_starting(id) {
                off_after += 1;
            }
        }
        let mut now = HashMap::new();
        for v in m.vehicles() {
            let free = m.is_free_starting(v.id);
            steps += 1;
            free_steps += free as u64;
            if let Some(&(lane, was_free)) = was.get(&v.id) {
                if lane != v.lane && gr.lane(lane).link == gr.lane(v.lane).link {
                    changes += 1;
                    if was_free {
                        from_free += 1;
                        changed_free.push(v.id);
                    }
                }
            }
            now.insert(v.id, (v.lane, free));
        }
        was = now;
    }
    println!(
        "{minutes} min: vehicle-steps {steps}, on the free start {free_steps}; lane changes {changes}, from the free start {from_free}, \
         of those off it the step after {off_after}; time in the city {:.2} s a vehicle",
        vs / g.lens().entered()
    );
    Ok(())
}
