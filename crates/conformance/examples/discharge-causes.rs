//! Varies the signal-queue-discharge run one thing at a time, to see which of the candidate
//! causes in divergence/lankershim-queue-discharge.yml moves the engine's discharge headway.
//!
//!     cargo run --release -p conformance --example discharge-causes
//!
//! The base run is the harness's: the lankershim-queue-discharge scenario's queue rules, the
//! harness rules in conformance/harness.toml, and the pack's lankershim-2005-pooled-fit set.
//! Each variant changes one input. The varied values are probes, not values the engine
//! adopts. Output is evidence about the engine, never about cities.

#[path = "../src/binding.rs"]
#[allow(dead_code)]
mod binding;

use pack::defaults::{corpora_names, load_choices, ChoicesFile};
use sim_core::discharge::{DischargeObserver, DischargeRules};
use sim_core::idm::IdmParams;
use sim_core::micro::{MicroSim, Route, Source, StopDecision, StopLine};
use sim_core::network::LaneGraph;

#[derive(Clone, Copy)]
struct Inputs {
    p: IdmParams,
    stop: StopDecision,
    dt: f64,
    cycle: f64,
    green: f64,
    arrival_headway: f64,
    approach: f64,
    exit: f64,
    duration: f64,
    /// A start delay and the standing speed it applies below.
    start_delay: Option<(f64, f64)>,
    /// A fixed-time line at the exit's end, green for the base green from this offset.
    exit_line_offset: Option<f64>,
}

fn rule(rules: &ChoicesFile, id: &str) -> Result<f64, String> {
    let c = rules.get(id).ok_or_else(|| format!("conformance/harness.toml has no {id}"))?;
    let v = c.as_f64().ok_or_else(|| format!("harness rule {id} is not a number"))?;
    Ok(c.unit.map_or(v, |u| u.to_si(v)))
}

fn run(x: Inputs, rules: DischargeRules) -> String {
    let mut g = LaneGraph::new();
    let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([x.approach, 0.0]), g.add_junction([x.approach + x.exit, 0.0]));
    let (approach, exit) = (g.add_link(a, b, x.approach, 1), g.add_link(b, c, x.exit, 1));
    let (inl, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
    g.connect(inl, out);
    let mut sim = MicroSim::new(g, x.p, x.dt, x.stop);
    sim.add_stop_line(StopLine { lane: inl, cycle: x.cycle, offset: 0.0, green_start: 0.0, green_end: x.green });
    if let Some(offset) = x.exit_line_offset {
        sim.add_stop_line(StopLine { lane: out, cycle: x.cycle, offset, green_start: 0.0, green_end: x.green });
    }
    if let Some((delay, standing)) = x.start_delay {
        sim.set_start_delay(delay, standing);
    }
    sim.add_source(Source { lane: inl, headway: x.arrival_headway, start: 0.0, route: Route::Path(vec![inl, out]) });
    let mut obs = DischargeObserver::new(&sim, inl, out, rules);
    while sim.time() + 0.5 * sim.dt() < x.duration {
        sim.step();
        obs.observe(&sim);
    }
    let Some((mean, n)) = obs.mean_headway() else {
        return "no queue counted".into();
    };
    let by_position: Vec<String> = obs.headways_by_position().iter().take(5).map(|(h, _)| format!("{h:.2}")).collect();
    let mut speeds = obs.crossing_speeds();
    speeds.sort_by(f64::total_cmp);
    format!(
        "{mean:.3} s over {n:4} in {:2} queues | positions 2-6: {} | median speed at line {:.1} m/s",
        obs.headways().len(),
        by_position.join(" "),
        speeds[speeds.len() / 2]
    )
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let corpora = corpora_names(&root.join("corpora.toml"))?;
    let known: Vec<&str> = corpora.iter().map(String::as_str).collect();
    let harness = load_choices(&root.join("conformance/harness.toml"), &known)?;
    let td = pack::load(&root.join("packs/traffic-design.json")).map_err(|e| e.to_string())?;

    let scenario = td.scenarios.iter().find(|s| s.id == "lankershim-queue-discharge").ok_or("no lankershim-queue-discharge scenario")?;
    let q = |name: &str| scenario.get(name).and_then(|p| p.si()).ok_or_else(|| format!("scenario has no {name}"));
    let rules = DischargeRules {
        first_position: q("first_position")? as usize,
        min_cars: q("min_through_cars")? as usize,
        head_standing_time: q("head_standing_time")?,
        head_distance: q("head_distance")?,
        move_off_within: q("move_off_within")?,
        held_past_line_window: q("held_past_line_window")?,
        standing_speed: q("standing_speed")?,
    };
    let idm = td.models.iter().find(|m| m.node == binding::IDM_NODE).ok_or("no IDM in the pack")?;
    let set = idm.parameter_sets.iter().find(|s| s.id == "lankershim-2005-pooled-fit").ok_or("no lankershim-2005-pooled-fit set")?;
    let stop_set = harness.get("signal-discharge-stop-decision-set").and_then(|c| c.as_str()).ok_or("no stop decision set rule")?;
    let base = Inputs {
        p: binding::idm(set)?,
        stop: binding::stop_decision(binding::ghm_set(&td, stop_set)?)?,
        dt: rule(&harness, "signal-discharge-time-step")?,
        cycle: rule(&harness, "signal-discharge-cycle")?,
        green: rule(&harness, "signal-discharge-green")?,
        arrival_headway: rule(&harness, "signal-discharge-arrival-headway")?,
        approach: rule(&harness, "signal-discharge-approach-length")?,
        exit: rule(&harness, "signal-discharge-exit-length")?,
        duration: rule(&harness, "signal-discharge-duration")?,
        start_delay: None,
        exit_line_offset: None,
    };

    let p = base.p;
    let mut variants: Vec<(String, Inputs)> = vec![("base".into(), base)];
    for dt in [0.01, 0.1] {
        variants.push((format!("time step {dt} s"), Inputs { dt, ..base }));
    }
    for exit in [100.0, 1000.0] {
        variants.push((format!("exit {exit} m"), Inputs { exit, ..base }));
    }
    for delay in [0.5, 1.0, 1.5] {
        variants.push((format!("start delay {delay} s"), Inputs { start_delay: Some((delay, rules.standing_speed)), ..base }));
    }
    for a in [3.0, 2.5, 2.0] {
        variants.push((format!("a {a} m/s²"), Inputs { p: IdmParams { a, ..p }, ..base }));
    }
    for b in [1.5, 2.0] {
        variants.push((format!("b {b} m/s²"), Inputs { p: IdmParams { b, ..p }, ..base }));
    }
    for v0 in [15.0, 13.0, 11.0] {
        variants.push((format!("v0 {v0} m/s"), Inputs { p: IdmParams { v0, ..p }, ..base }));
    }
    for offset in [10.0, 20.0, 30.0] {
        variants.push((format!("exit line, offset {offset} s"), Inputs { exit_line_offset: Some(offset), ..base }));
    }

    println!("lankershim-2005-pooled-fit, one input varied at a time; target 2.09 s (2.01-2.19), positions 2-6 2.68 2.39 2.21 2.09 1.85-2.07, 9.5 m/s");
    for (name, x) in variants {
        println!("{name:<24} {}", run(x, rules));
    }
    Ok(())
}
