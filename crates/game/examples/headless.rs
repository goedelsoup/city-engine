//! Runs the starter city, or the map under the repository named third, with no front end, as
//! a front end would drive it: one frame every 1/60 s of simulated real time, at a game speed.
//!
//!     cargo run --release -p game --example headless -- [speed minutes [map.toml]]
//!
//! The camera takes in the whole city, so above the lens's top speed everything runs on meso
//! and below it every vehicle in the city drives on micro. It prints the city each game minute
//! (defaults speed 10, 10 minutes), then how long the run took on this machine, which varies by
//! machine. Output is evidence about the engine, never
//! about cities.

use std::time::Instant;

fn main() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let map = if args.len() == 3 { args.pop().expect("three args") } else { "starter-city.toml".into() };
    let args: Vec<f64> = args.iter().map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    let [speed, minutes] = match args[..] {
        [] => [10.0, 10.0],
        [s, m] => [s, m],
        _ => return Err("usage: headless [speed minutes [map.toml]]".into()),
    };
    let root = pack::repo_root()?;
    let mut game = game::Game::load_map(&root, &map, None)?;
    game.set_speed(speed);
    let d = game.defaults();
    println!(
        "IDM set {}; stop decision set {}; MOBIL set {}, p {} (picks and p gameplay defaults); speed {speed}",
        d.idm.0, d.stop.0, d.mobil.0, d.mobil.1.politeness
    );
    let profile = game::MacroDefaults::load(&root)?.demand.0;
    println!(
        "the game starts at {}; each site's trips follow start-time shares {profile} (picks gameplay defaults), the city at {:.2} of its busiest hour's",
        clock(game.time_of_day()),
        game.demand()
    );
    let (a, _) = game.assignment();
    let arcs = sim_core::assign::arcs_at(game.lens().meso(), &a.flows);
    let busiest = arcs.iter().zip(&a.flows).map(|(arc, f)| f / arc.capacity).fold(0.0, f64::max);
    println!(
        "assignment (user equilibrium on BPR set {}, gameplay default; again every {} s): relative gap {:.1e} after {} iterations; busiest movement at v/c {busiest:.2}",
        game::MacroDefaults::load(&root)?.bpr.0,
        game::ASSIGNMENT_INTERVAL,
        a.relative_gap,
        a.iterations
    );
    let started = Instant::now();
    let (mut frames, mut steps, mut dropped, mut minute) = (0usize, 0usize, 0.0, 1.0);
    println!(
        "the lens {} at speed {speed} (top speed {})",
        if speed > game::LENS_MAX_SPEED { "is empty" } else { "holds the whole city" },
        game::LENS_MAX_SPEED
    );
    while game.lens().time() + 1e-6 < minutes * 60.0 {
        let f = game.frame(1.0 / 60.0);
        frames += 1;
        steps += f.tick.steps;
        dropped += f.tick.dropped;
        if f.time + 1e-6 >= minute * 60.0 {
            let (lens, log) = (game.lens(), game.lens().micro().log());
            println!(
                "minute {minute:>3}, {} at demand {:.2}: {:>6.1} vehicles in the city, {:>4} on micro; entered {:>7.1}, left {:>7.1}, waiting at the edge {:>5.1}; on amber {:>4}, on red {:>4}; lane changes {:>4}; smallest gap {:.2} m",
                clock(game.time_of_day()),
                game.demand(),
                lens.in_city(),
                lens.micro().vehicles().len(),
                lens.entered(),
                lens.exited(),
                lens.waiting(),
                log.crossings.iter().filter(|c| c.on_amber).count(),
                log.crossings.iter().filter(|c| c.on_red).count(),
                log.lane_changes,
                log.min_gap
            );
            minute += 1.0;
        }
    }
    let wall = started.elapsed().as_secs_f64();
    // How far into amber each crossing on amber came, from the end of its lane's phase.
    let (sim, city) = (game.lens().micro(), game.city());
    let s = &city.signals;
    let into_amber = |c: &sim_core::micro::Crossing| (c.t - s.green(city.phase_of(sim.graph(), c.lane)).1).rem_euclid(s.cycle);
    let log = sim.log();
    let lefts = log.crossings.iter().filter(|c| sim.graph().lane(c.lane).index == city.grid.lanes);
    println!(
        "left turns: {}, {} on amber, {} on red",
        lefts.clone().count(),
        lefts.clone().filter(|c| c.on_amber).count(),
        lefts.filter(|c| c.on_red).count()
    );
    let latest = log.crossings.iter().filter(|c| c.on_amber).map(into_amber).fold(0.0, f64::max);
    println!("latest crossing on amber: {latest:.2} s into a {} s amber", s.amber);
    let mut pets: Vec<f64> = log.conflicts.iter().map(|c| c.pet).collect();
    pets.sort_by(f64::total_cmp);
    // 5.0 s is the screen FHWA's SSAM applies; traffic-design holds which PET marks a serious
    // conflict as open, so this counts against the screen and judges nothing.
    println!(
        "conflict points: {} arrivals after the crossing stream; post-encroachment time least {:.2} s, median {:.2} s; {} under SSAM's 5.0 s screen",
        pets.len(),
        pets.first().copied().unwrap_or(f64::NAN),
        pets.get(pets.len() / 2).copied().unwrap_or(f64::NAN),
        pets.iter().filter(|&&p| p < 5.0).count()
    );
    println!(
        "{frames} frames, {steps} steps, {dropped:.2} game s dropped; {wall:.2} s on this machine, {:.0} game s per real s",
        game.lens().time() / wall
    );
    Ok(())
}

/// Seconds past midnight as the hour and minute of the day.
fn clock(t: f64) -> String {
    let m = (t / 60.0).floor() as i64;
    format!("{:02}:{:02}", m.div_euclid(60).rem_euclid(24), m.rem_euclid(60))
}
