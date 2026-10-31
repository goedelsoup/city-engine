//! What micro's vehicles in the starter city do over its first `minutes` of game time (default
//! 10) with MOBIL's politeness set to `P`, on the game's other defaults at the lens's top speed:
//! the vehicles micro took on and that left it, the lane changes, those for a route, the missed
//! turns, the smallest gap and hardest braking, and the mean speed of the vehicles that left.
//! The game's p is a gameplay default; this sweeps it over the 0–1 range its sources ran to see
//! what the engine's output leans on it, not to choose it. START, if set, starts the city at
//! that hour of the day rather than the game's, NOWALK, if set, runs it without walkers, and
//! SEED, if set, draws the lens's routes from another seed than the game's.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     [P=p] cargo run --release -p game --example polite-probe -- [minutes]

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    if let Ok(x) = std::env::var("START") {
        city.demand.starts_at = x.parse().map_err(|_| format!("not an hour: {x}"))?;
    }
    let (mut micro, meso, macro_) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    if let Ok(p) = std::env::var("P") {
        micro.mobil.1.politeness = p.parse().map_err(|_| format!("not a politeness: {p}"))?;
    }
    let p = micro.mobil.1.politeness;
    let mut g = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro, &meso, &macro_, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro, &meso, &macro_),
    };
    if std::env::var("NOWALK").is_err() {
        g.set_walkers(&PedestrianDefaults::load(&root)?)?;
    }
    g.set_speed(LENS_MAX_SPEED);
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
    }
    let log = g.lens().micro().log();
    let (metres, seconds) = log.legs.iter().fold((0.0, 0.0), |(m, s), l| (m + l.metres, s + l.seconds));
    println!(
        "{minutes} min at p = {p}: took on {}, left {}; lane changes {}, for a route {}; missed turns {}; smallest gap {:.2} m, hardest braking {:.2} m/s²; mean speed of those that left {:.2} m/s",
        log.inserted,
        log.exited + log.handed_off,
        log.lane_changes,
        log.route_changes,
        log.missed,
        log.min_gap,
        log.max_braking,
        if seconds > 0.0 { metres / seconds } else { 0.0 }
    );
    Ok(())
}
