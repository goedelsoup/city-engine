//! Loads the starter city on both tiers from empty at its busiest hour, the game's lens with
//! the whole city in view, so every vehicle drives on micro, and meso alone, and prints them
//! side by side each game minute.
//!
//!     cargo run --release -p game --example meso -- [minutes]
//!
//! Vehicles enter both on meso's flow from the city's gates, so the counts are fractional.
//! Time in the city is vehicle-seconds over the vehicles that entered (Little's law), which is
//! fair once the city has filled. Last it prints what each tier drove, and the non-exhaust
//! PM2.5 that comes to at the game's factors. SEED, if set, draws the lens's routes from another
//! seed than the game's. CRITICAL_GAP, if set, replaces the pack's critical gap for a permissive
//! left turn on both tiers, s. Output is evidence about the engine, never about cities.

use game::{busiest_hour, meso_city, EnvironmentDefaults, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity};

fn main() -> Result<(), String> {
    let minutes: f64 = match std::env::args().nth(1) {
        Some(a) => a.parse().map_err(|_| format!("not a number: {a}"))?,
        None => 10.0,
    };
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (mut micro_d, mut meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    if let Ok(x) = std::env::var("CRITICAL_GAP") {
        let g: f64 = x.parse().map_err(|_| format!("not a number: {x}"))?;
        micro_d.left_turn.1.critical_gap = g;
        meso_d.left_turn.1.critical_gap = g;
    }
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let fd = &meso_d.flow_density.1;
    println!(
        "meso curve: the equilibrium of IDM set {} (gameplay default): {:.0} vehicles an hour a lane at {:.1} a km, jam at {:.1} a km",
        meso_d.flow_density.0,
        fd.capacity() * 3600.0,
        fd.critical() * 1000.0,
        fd.jam() * 1000.0
    );
    println!("both from {peak:02}:00, the city's busiest hour by start-time shares {} (gameplay defaults)", macro_d.demand.0);
    let mut game = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    game.set_speed(game::LENS_MAX_SPEED);
    let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
    let mut micro_vs = 0.0;
    println!("minute | in the city, micro meso | entered, micro meso | left, micro meso | waiting, micro meso");
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while game.lens().time() + 1e-9 < t {
            let before = game.lens().time();
            game.frame(1.0 / 60.0);
            micro_vs += game.lens().in_city() * (game.lens().time() - before);
        }
        meso.run_until(t);
        let (lens, log) = (game.lens(), meso.log());
        println!(
            "{minute:>6} | {:>16.1} {:>6.1} | {:>14.1} {:>6.1} | {:>11.1} {:>6.1} | {:>14.1} {:>6.1}",
            lens.in_city(),
            meso.vehicles(),
            lens.entered(),
            log.entered,
            lens.exited(),
            log.exited,
            lens.waiting(),
            meso.waiting()
        );
    }
    println!(
        "time in the city: micro {:.1} s, meso {:.1} s a vehicle; meso's densest cell {:.0}% of jam",
        micro_vs / game.lens().entered(),
        meso.log().vehicle_seconds / meso.log().entered,
        100.0 * meso.log().peak_occupancy
    );
    let (set, pm) = EnvironmentDefaults::load(&root)?.pm25;
    let (micro_m, meso_m): (f64, f64) = (game.link_metres().iter().sum(), meso.log().link_metres.iter().sum());
    println!(
        "driven: micro {:.1}, meso {:.1} vehicle-km; non-exhaust PM2.5 at set {set} (gameplay default): micro {:.2} g, meso {:.2} g \
         at its mean speed of {:.1} km/h",
        micro_m / 1000.0,
        meso_m / 1000.0,
        game.pm25(&pm) * 1000.0,
        pm.emitted(meso_m, meso.log().mean_speed()) * 1000.0,
        meso.log().mean_speed() * 3.6
    );
    Ok(())
}
