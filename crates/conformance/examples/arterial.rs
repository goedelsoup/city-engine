//! One signalized approach on the game's micro defaults: the IDM set and the stop decision set
//! named in gameplay-defaults.toml, with both sets' values read from the pack.
//!
//!     cargo run --release -p conformance --example arterial -- [cycle green headway]
//!
//! A 400 m single-lane approach meets a fixed-time stop line, then a 300 m exit. Vehicles
//! arrive every `headway` seconds (defaults 60, 30, 2.5 s) for an hour. It prints what the
//! engine did. Output is evidence about the engine, never about cities.

#[path = "../src/binding.rs"]
#[allow(dead_code)]
mod binding;

use pack::defaults::{corpora_names, load_choices};
use sim_core::micro::{MicroSim, Route, Source, StopLine};
use sim_core::network::LaneGraph;

fn main() -> Result<(), String> {
    let args: Vec<f64> = std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    let [cycle, green, headway] = match args[..] {
        [] => [60.0, 30.0, 2.5],
        [c, g, h] => [c, g, h],
        _ => return Err("usage: arterial [cycle green headway]".into()),
    };

    let root = pack::repo_root()?;
    let corpora = corpora_names(&root.join("corpora.toml"))?;
    let known: Vec<&str> = corpora.iter().map(String::as_str).collect();
    let defaults = load_choices(&root.join("gameplay-defaults.toml"), &known)?;
    let td = pack::load(&root.join("packs/traffic-design.json")).map_err(|e| e.to_string())?;
    let (set, p) = binding::game_micro_idm(&td, &defaults)?;
    let (stop_set, stop) = binding::game_stop_decision(&td, &defaults)?;

    let mut g = LaneGraph::new();
    let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
    let approach = g.add_link(a, b, 400.0, 1);
    let exit = g.add_link(b, c, 300.0, 1);
    let (inl, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
    g.connect(inl, out);
    let mut sim = MicroSim::new(g, p, 0.05, stop);
    sim.add_stop_line(StopLine { lane: inl, cycle, offset: 0.0, green_start: 0.0, green_end: green });
    sim.add_source(Source { lane: inl, headway, start: 0.0, route: Route::Path(vec![inl, out]) });

    let mut queue_max = 0;
    while sim.time() < 3600.0 {
        sim.run_until(sim.time() + 1.0);
        let queued = sim.vehicles().iter().filter(|v| v.lane == inl && v.v < 1.0).count();
        queue_max = queue_max.max(queued);
    }
    let log = sim.log();
    let warm = log.crossings.iter().filter(|c| c.t >= 600.0).count();
    let on_red: Vec<f64> = log.crossings.iter().filter(|c| c.on_red).map(|c| (c.t - green).rem_euclid(cycle)).collect();
    println!(
        "IDM set {set}; stop decision set {stop_set}, delta {} s, a {} m/s^2 (both picks gameplay defaults)",
        stop.reaction, stop.deceleration
    );
    println!("cycle {cycle} s, green {green} s, arrivals every {headway} s ({:.0} veh/h)", 3600.0 / headway);
    println!("served after 600 s: {:.0} veh/h", warm as f64 * 3600.0 / 3000.0);
    println!("entered {}, left {}, waiting to enter at 3600 s: {}", log.inserted, log.exited, sim.waiting());
    println!("longest stopped queue on the approach: {queue_max} vehicles");
    println!("crossed on red: {} (latest {:.2} s into red)", on_red.len(), on_red.iter().cloned().fold(0.0, f64::max));
    // Saturated discharge: headways between successive crossings in each green after 600 s,
    // from the fourth vehicle on, as a queue-discharge count takes them. Only meaningful when
    // the approach is oversaturated, so a queue stands at every green's start.
    let mut heads = Vec::new();
    let mut k = (600.0 / cycle).ceil();
    while k * cycle + green <= 3600.0 {
        let t: Vec<f64> = log.crossings.iter().filter(|c| !c.on_red && c.t >= k * cycle && c.t <= k * cycle + green).map(|c| c.t).collect();
        heads.extend(t.windows(2).skip(2).map(|w| w[1] - w[0]));
        k += 1.0;
    }
    if !heads.is_empty() {
        let mean = heads.iter().sum::<f64>() / heads.len() as f64;
        println!(
            "discharge headway from the fourth vehicle: {mean:.2} s over {} headways ({:.0} veh/h of green)",
            heads.len(),
            3600.0 / mean
        );
    }
    println!("smallest gap {:.2} m; hardest braking {:.2} m/s^2", log.min_gap, log.max_braking);
    Ok(())
}
