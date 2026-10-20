//! Runs the starter city with no front end, as a front end would drive it: one frame every
//! 1/60 s of simulated real time, at a game speed.
//!
//!     cargo run --release -p game --example headless -- [speed minutes]
//!
//! It prints the city each game minute (defaults speed 10, 10 minutes), then how long the run
//! took on this machine, which varies by machine. Output is evidence about the engine, never
//! about cities.

use std::time::Instant;

fn main() -> Result<(), String> {
    let args: Vec<f64> = std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    let [speed, minutes] = match args[..] {
        [] => [10.0, 10.0],
        [s, m] => [s, m],
        _ => return Err("usage: headless [speed minutes]".into()),
    };
    let mut game = game::Game::load(&pack::repo_root()?)?;
    game.set_speed(speed);
    let d = game.defaults();
    println!(
        "IDM set {}; stop decision set {}; MOBIL set {}, p {} (picks and p gameplay defaults); speed {speed}",
        d.idm.0, d.stop.0, d.mobil.0, d.mobil.1.politeness
    );
    let started = Instant::now();
    let (mut frames, mut steps, mut dropped, mut minute) = (0usize, 0usize, 0.0, 1.0);
    while game.sim().time() + 1e-6 < minutes * 60.0 {
        let f = game.frame(1.0 / 60.0);
        frames += 1;
        steps += f.tick.steps;
        dropped += f.tick.dropped;
        if f.time + 1e-6 >= minute * 60.0 {
            let (sim, log) = (game.sim(), game.sim().log());
            println!(
                "minute {minute:>3}: {:>4} vehicles in the city; entered {:>5}, left {:>5}, waiting at the edge {:>4}; crossed on red {:>4}; lane changes {:>4}; smallest gap {:.2} m",
                sim.vehicles().len(),
                log.inserted,
                log.exited,
                sim.waiting(),
                log.crossings.iter().filter(|c| c.on_red).count(),
                log.lane_changes,
                log.min_gap
            );
            minute += 1.0;
        }
    }
    let wall = started.elapsed().as_secs_f64();
    // How far into red each crossing on red came, from its street's direction: east–west lanes
    // run along x, so their ends share a y.
    let (sim, city) = (game.sim(), game.city());
    let into_red = |c: &sim_core::micro::Crossing| {
        let link = sim.graph().link_of(c.lane);
        let (a, b) = (sim.graph().junction(link.from).position, sim.graph().junction(link.to).position);
        let end = if a[1] == b[1] { city.signals.east_west_green } else { city.signals.cycle - city.signals.all_red };
        (c.t - end).rem_euclid(city.signals.cycle)
    };
    let latest = sim.log().crossings.iter().filter(|c| c.on_red).map(into_red).fold(0.0, f64::max);
    println!("latest crossing on red: {latest:.2} s into red, against an all-red of {} s", city.signals.all_red);
    println!(
        "{frames} frames, {steps} steps, {dropped:.2} game s dropped; {wall:.2} s on this machine, {:.0} game s per real s",
        game.sim().time() / wall
    );
    Ok(())
}
