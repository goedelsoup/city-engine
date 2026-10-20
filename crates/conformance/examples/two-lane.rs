//! One two-lane signalized approach on the game's micro defaults, with and without lane
//! changes: the IDM set, the stop decision set and MOBIL's rules and politeness named in
//! gameplay-defaults.toml, with every set's values read from the pack.
//!
//!     cargo run --release -p conformance --example two-lane -- [cycle green kerb outer]
//!
//! A 400 m two-lane approach meets a fixed-time stop line on both lanes, then a 300 m two-lane
//! exit, each lane continuing into the one beside it. Arrivals come every `kerb` seconds on the
//! kerb lane and every `outer` seconds on the outer lane (defaults 60, 30, 2.5, 10 s) for an
//! hour. It prints what the engine did. Output is evidence about the engine, never about
//! cities.

#[path = "../src/binding.rs"]
#[allow(dead_code)]
mod binding;

use pack::defaults::{corpora_names, load_choices};
use sim_core::micro::{MicroSim, Mobil, Route, Source, StopLine};
use sim_core::network::LaneGraph;

fn main() -> Result<(), String> {
    let args: Vec<f64> = std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    let [cycle, green, kerb_headway, outer_headway] = match args[..] {
        [] => [60.0, 30.0, 2.5, 10.0],
        [c, g, k, o] => [c, g, k, o],
        _ => return Err("usage: two-lane [cycle green kerb outer]".into()),
    };

    let root = pack::repo_root()?;
    let corpora = corpora_names(&root.join("corpora.toml"))?;
    let known: Vec<&str> = corpora.iter().map(String::as_str).collect();
    let defaults = load_choices(&root.join("gameplay-defaults.toml"), &known)?;
    let td = pack::load(&root.join("packs/traffic-design.json")).map_err(|e| e.to_string())?;
    let (set, p) = binding::game_micro_idm(&td, &defaults)?;
    let (stop_set, stop) = binding::game_stop_decision(&td, &defaults)?;
    let (mobil_set, mobil) = binding::game_mobil(&td, &defaults)?;
    println!(
        "IDM set {set}; stop decision set {stop_set}; MOBIL set {mobil_set}, symmetric rules, p {} (rules and p gameplay defaults)",
        mobil.politeness
    );
    println!("cycle {cycle} s, green {green} s; arrivals every {kerb_headway} s on the kerb lane, every {outer_headway} s on the outer");

    for rule in [None, Some(mobil)] {
        run(rule, p, stop, cycle, green, kerb_headway, outer_headway);
    }
    // The ends of the range MOBIL's sources swept, as probes: the engine does not adopt them.
    println!("probes, not adopted: p at the ends of the swept range");
    for politeness in [0.0, 1.0] {
        run(Some(Mobil { politeness, ..mobil }), p, stop, cycle, green, kerb_headway, outer_headway);
    }
    Ok(())
}

fn run(
    rule: Option<Mobil>,
    p: sim_core::idm::IdmParams,
    stop: sim_core::micro::StopDecision,
    cycle: f64,
    green: f64,
    kerb_headway: f64,
    outer_headway: f64,
) {
    let mut g = LaneGraph::new();
    let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
    let (approach, exit) = (g.add_link(a, b, 400.0, 2), g.add_link(b, c, 300.0, 2));
    let (ins, outs) = (g.link(approach).lanes.clone(), g.link(exit).lanes.clone());
    for (&i, &o) in ins.iter().zip(&outs) {
        g.connect(i, o);
    }
    let mut sim = MicroSim::new(g, p, 0.05, stop);
    for &lane in &ins {
        sim.add_stop_line(StopLine { lane, cycle, offset: 0.0, green_start: 0.0, green_end: green });
    }
    sim.add_source(Source { lane: ins[0], headway: kerb_headway, start: 0.0, route: Route::Follow });
    sim.add_source(Source { lane: ins[1], headway: outer_headway, start: 0.0, route: Route::Follow });
    if let Some(rule) = rule {
        sim.set_lane_changes(rule);
    }
    // Each vehicle's changes, to tell a lane chosen once from one changed back and forth.
    let mut changes: std::collections::HashMap<u64, (sim_core::network::LaneId, usize)> = std::collections::HashMap::new();
    while sim.time() + 0.025 < 3600.0 {
        sim.step();
        for v in sim.vehicles() {
            let e = changes.entry(v.id).or_insert((v.lane, 0));
            if e.0 != v.lane && ins.contains(&v.lane) && ins.contains(&e.0) {
                e.1 += 1;
            }
            e.0 = v.lane;
        }
    }
    let more_than_once = changes.values().filter(|c| c.1 > 1).count();
    let log = sim.log();
    let served = |lane| log.crossings.iter().filter(|c| c.lane == lane && c.t >= 600.0).count() as f64 * 3600.0 / 3000.0;
    println!(
        "{:<20} served after 600 s: kerb {:.0}, outer {:.0} veh/h; waiting to enter at 3600 s {}; lane changes {} ({} vehicles changed more than once); crossed on red {}; smallest gap {:.2} m",
        rule.map_or("no lane changes".into(), |r| format!("lane changes, p {}", r.politeness)),
        served(ins[0]),
        served(ins[1]),
        sim.waiting(),
        log.lane_changes,
        more_than_once,
        log.crossings.iter().filter(|c| c.on_red).count(),
        log.min_gap
    );
}
