//! Varies the signal-queue-discharge run one thing at a time, to see which of the candidate
//! causes in divergence/lankershim-queue-discharge.yml moves the engine's discharge headway.
//!
//!     cargo run --release -p conformance --example discharge-causes
//!
//! The base run is the harness's: the lankershim-queue-discharge scenario's queue rules and
//! cycle, the harness rules in conformance/harness.toml, and the pack's lankershim-2005-pooled-fit set,
//! each queue's head moving off with the set's free-start a.
//! Each variant changes one input, but for three rows that change two. A near exit line splits
//! the exit 50 or 100 m past the junction and signals it, so traffic beyond the line queues, as
//! the lankershim-queue-discharge outcomes' notes say it does on the street. A third block
//! times starts from a standstill to 8 m/s, free and led, as traffic-design counts them on the
//! street, and the released queue runs once more with its head at the set's free-start a. The varied values are probes, not values the engine
//! adopts. Output is evidence about the engine, never about cities.

use pack::defaults::{corpora_names, load_choices, ChoicesFile};
use sim_core::discharge::{DischargeObserver, DischargeRules};
use sim_core::idm::IdmParams;
use sim_core::micro::{MicroSim, Route, Source, StopDecision, StopLine};
use sim_core::network::{LaneGraph, LaneId};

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
    /// The a each queue's head moves off with, if not the set's.
    free_start: Option<(f64, f64)>,
    /// A fixed-time line at the exit's end, green for the base green from this offset.
    exit_line_offset: Option<f64>,
    /// A fixed-time line this far past the junction, metres, with its offset and green, s: the
    /// exit is split there, so cars queue for it within sight of the line they left.
    near_exit_line: Option<(f64, f64, f64)>,
}

fn rule(rules: &ChoicesFile, id: &str) -> Result<f64, String> {
    let c = rules.get(id).ok_or_else(|| format!("conformance/harness.toml has no {id}"))?;
    let v = c.as_f64().ok_or_else(|| format!("harness rule {id} is not a number"))?;
    Ok(c.unit.map_or(v, |u| u.to_si(v)))
}

/// The run's road, lines and source, as the harness sets them up but for the varied input.
fn build(x: Inputs) -> (MicroSim, LaneId, LaneId) {
    let mut g = LaneGraph::new();
    // With a near exit line, the exit is split where it stands: `out` runs to it, a second link
    // the rest.
    let first = x.near_exit_line.map_or(x.exit, |(at, _, _)| at);
    let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([x.approach, 0.0]), g.add_junction([x.approach + first, 0.0]));
    let (approach, exit) = (g.add_link(a, b, x.approach, 1), g.add_link(b, c, first, 1));
    let (inl, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
    g.connect(inl, out);
    let mut path = vec![inl, out];
    if x.near_exit_line.is_some() {
        let d = g.add_junction([x.approach + x.exit, 0.0]);
        let beyond = g.add_link(c, d, x.exit - first, 1);
        let lane = g.link(beyond).lanes[0];
        g.connect(out, lane);
        path.push(lane);
    }
    let mut sim = MicroSim::new(g, x.p, x.dt, x.stop);
    sim.add_stop_line(StopLine { lane: inl, cycle: x.cycle, offset: 0.0, green_start: 0.0, green_end: x.green, amber: 0.0, hold: None });
    if let Some(offset) = x.exit_line_offset {
        sim.add_stop_line(StopLine { lane: out, cycle: x.cycle, offset, green_start: 0.0, green_end: x.green, amber: 0.0, hold: None });
    }
    if let Some((_, offset, green)) = x.near_exit_line {
        sim.add_stop_line(StopLine { lane: out, cycle: x.cycle, offset, green_start: 0.0, green_end: green, amber: 0.0, hold: None });
    }
    if let Some((delay, standing)) = x.start_delay {
        sim.set_start_delay(delay, standing);
    }
    if let Some((a, clear)) = x.free_start {
        sim.set_free_start(a, clear);
    }
    sim.add_source(Source { lane: inl, headway: x.arrival_headway, start: 0.0, route: Route::Path(path) });
    (sim, inl, out)
}

fn run(x: Inputs, rules: DischargeRules) -> String {
    let (mut sim, inl, out) = build(x);
    let mut obs = DischargeObserver::new(&sim, inl, out, rules);
    while sim.time() + 0.5 * sim.dt() < x.duration {
        sim.step();
        obs.observe(&sim);
    }
    let Some((mean, n)) = obs.mean_headway() else {
        return "no queue counted".into();
    };
    let by_position: Vec<String> = obs.headways_by_position().iter().take(5).map(|(h, _)| format!("{h:.2}")).collect();
    format!(
        "{mean:.3} s over {n:4} in {:2} queues | positions 2-6: {} | median speed at line {:.1} m/s | median move-off {:.2} s",
        obs.headways().len(),
        by_position.join(" "),
        median(obs.crossing_speeds()),
        median(obs.move_off_intervals())
    )
}

/// Each start from a standstill to 8 m/s on the approach and the exit, as
/// finding/idm-red-light-start-stop.yml counts them: free when no vehicle is within 60 m ahead
/// throughout, led otherwise. Returns the free and the led starts' mean accelerations, m/s².
fn starts(x: Inputs) -> (Vec<f64>, Vec<f64>) {
    let (mut sim, inl, out) = build(x);
    // Per vehicle: when it last stood, and whether a vehicle came within 60 m ahead since.
    let mut since: std::collections::HashMap<u64, (f64, bool)> = std::collections::HashMap::new();
    let (mut free, mut led) = (Vec::new(), Vec::new());
    while sim.time() + 0.5 * sim.dt() < x.duration {
        sim.step();
        let t = sim.time();
        let mut at: Vec<(f64, u64, f64)> = sim
            .vehicles()
            .iter()
            .filter_map(|v| match v.lane {
                l if l == inl => Some((v.s, v.id, v.v)),
                l if l == out => Some((x.approach + v.s, v.id, v.v)),
                _ => None,
            })
            .collect();
        at.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (k, &(s, id, v)) in at.iter().enumerate() {
            let gap = if k == 0 { f64::INFINITY } else { at[k - 1].0 - x.p.length - s };
            if v < 0.01 {
                since.insert(id, (t, false));
            } else if let Some((t0, was_led)) = since.get_mut(&id) {
                *was_led |= gap <= 60.0;
                if v >= 8.0 {
                    let a = 8.0 / (t - *t0);
                    if *was_led {
                        led.push(a)
                    } else {
                        free.push(a)
                    }
                    since.remove(&id);
                }
            }
        }
    }
    (free, led)
}

/// The median and the 10th and 90th percentiles.
fn spread(mut xs: Vec<f64>) -> String {
    if xs.is_empty() {
        return "none".into();
    }
    xs.sort_by(f64::total_cmp);
    let q = |f: f64| xs[((xs.len() - 1) as f64 * f) as usize];
    format!("{:.2} ({:.2}-{:.2}) over {}", q(0.5), q(0.1), q(0.9), xs.len())
}

fn median(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(f64::total_cmp);
    xs[xs.len() / 2]
}

/// A queue of `n` cars `length` long, standing `p.s0` apart with nothing ahead, all released at
/// once, as traffic-design's released_queue entries set it up. Each car waits `delay` after the
/// car ahead passes `standing` before it accelerates. Returns the speed at which the start ran
/// back, km/h, the median time between move-offs, s, the mean rear-to-rear headway over the
/// head's starting front from `first` on, s, and each headway from the second car on, s. The head
/// accelerates with `head_a`, the rest with `p.a`.
fn released_queue(p: IdmParams, head_a: f64, n: usize, dt: f64, delay: f64, standing: f64, first: usize) -> (f64, f64, f64, Vec<f64>) {
    let head = IdmParams { a: head_a, ..p };
    let spacing = p.s0 + p.length;
    let mut x: Vec<f64> = (0..n).map(|i| -(i as f64) * spacing).collect();
    let mut v = vec![0.0; n];
    let x0 = x.clone();
    let (mut off, mut crossed): (Vec<Option<f64>>, Vec<Option<f64>>) = (vec![None; n], vec![None; n]);
    let mut t = 0.0;
    while crossed[n - 1].is_none() {
        let acc: Vec<f64> = (0..n)
            .map(|i| {
                let a = if i == 0 {
                    head.acceleration(v[0], f64::INFINITY, v[0])
                } else {
                    p.acceleration(v[i], (x[i - 1] - x[i] - p.length).max(1e-3), v[i - 1])
                };
                let held = i > 0 && v[i] < standing && off[i - 1].is_none_or(|o| t - o < delay - 1e-9);
                if held {
                    a.min(0.0)
                } else {
                    a
                }
            })
            .collect();
        t += dt;
        for i in 0..n {
            let nv = (v[i] + acc[i] * dt).max(0.0);
            let rear = x[i] - p.length;
            x[i] += 0.5 * (v[i] + nv) * dt;
            if off[i].is_none() && nv >= standing {
                off[i] = Some(t - dt + dt * (standing - v[i]) / (nv - v[i]));
            }
            if crossed[i].is_none() && x[i] - p.length >= 0.0 {
                crossed[i] = Some(t - dt + dt * (0.0 - rear) / (x[i] - p.length - rear));
            }
            v[i] = nv;
        }
    }
    let off: Vec<f64> = off.into_iter().map(Option::unwrap).collect();
    let crossed: Vec<f64> = crossed.into_iter().map(Option::unwrap).collect();
    // Least squares of where each stood on when it moved off; the wave runs upstream.
    let (mt, mx) = (off.iter().sum::<f64>() / n as f64, x0.iter().sum::<f64>() / n as f64);
    let slope = off.iter().zip(&x0).map(|(t, x)| (t - mt) * (x - mx)).sum::<f64>() / off.iter().map(|t| (t - mt).powi(2)).sum::<f64>();
    let all: Vec<f64> = crossed.windows(2).map(|w| w[1] - w[0]).collect();
    let headways = &all[first - 2..];
    let mean = headways.iter().sum::<f64>() / headways.len() as f64;
    (-slope * 3.6, median(off.windows(2).map(|w| w[1] - w[0]).collect()), mean, all)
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
        cycle: q("cycle_length")?,
        green: rule(&harness, "signal-discharge-green")?,
        arrival_headway: rule(&harness, "signal-discharge-arrival-headway")?,
        approach: rule(&harness, "signal-discharge-approach-length")?,
        exit: rule(&harness, "signal-discharge-exit-length")?,
        duration: rule(&harness, "signal-discharge-duration")?,
        start_delay: None,
        free_start: binding::idm_free_start(set)?
            .map(|a| rule(&harness, "signal-discharge-free-start-clear-distance").map(|clear| (a, clear)))
            .transpose()?,
        exit_line_offset: None,
        near_exit_line: None,
    };

    let p = base.p;
    let mut variants: Vec<(String, Inputs)> = vec![("base".into(), base)];
    // The harness's run before it gave each queue's head the free-start a.
    variants.push(("no free start".into(), Inputs { free_start: None, ..base }));
    // The harness's timing before the scenario stated the street's cycle.
    variants.push(("cycle 60 s, green 30 s".into(), Inputs { cycle: 60.0, green: 30.0, ..base }));
    for dt in [0.01, 0.1] {
        variants.push((format!("time step {dt} s"), Inputs { dt, ..base }));
    }
    for exit in [100.0, 1000.0] {
        variants.push((format!("exit {exit} m"), Inputs { exit, ..base }));
    }
    for delay in [0.5, 0.8, 1.0, 1.2, 1.5] {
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
    for at in [50.0, 100.0] {
        let g = base.green;
        for (offset, green) in [(0.0, g), (10.0, g), (20.0, g), (10.0, g * 2.0 / 3.0)] {
            variants.push((format!("line {at} m past, {offset}+{green} s"), Inputs { near_exit_line: Some((at, offset, green)), ..base }));
        }
    }
    // Two inputs at once, to see whether a start delay's profile and a near line's congestion
    // add; not a search for the street's numbers.
    for delay in [1.0, 1.2] {
        let x = Inputs { start_delay: Some((delay, rules.standing_speed)), near_exit_line: Some((100.0, 10.0, 30.0)), ..base };
        variants.push((format!("delay {delay} s, line 100 m 10+30"), x));
    }
    let x = Inputs { p: IdmParams { a: 2.0, ..p }, near_exit_line: Some((100.0, 10.0, 30.0)), ..base };
    variants.push(("a 2 m/s², line 100 m 10+30".into(), x));

    println!("lankershim-2005-pooled-fit, one input varied at a time; target 2.09 s (2.01-2.19), positions 2-6 2.68 2.39 2.21 2.09 1.85-2.07, 9.5 m/s, move-off 1.05 s");
    for (name, x) in variants {
        println!("{name:<30} {}", run(x, rules));
    }

    // Starts from a standstill to 8 m/s, as traffic-design counts them on the street.
    println!();
    println!("starts from standstill to 8 m/s, mean acceleration m/s², median (10th-90th); the street: free 1.78 (1.33-2.67), led 1.60 (0.94-2.29)");
    let start_rows = [
        ("base".to_string(), base),
        ("a 2.5 m/s²".to_string(), Inputs { p: IdmParams { a: 2.5, ..p }, ..base }),
        ("a 2 m/s²".to_string(), Inputs { p: IdmParams { a: 2.0, ..p }, ..base }),
        ("start delay 1 s".to_string(), Inputs { start_delay: Some((1.0, rules.standing_speed)), ..base }),
    ];
    for (name, x) in start_rows {
        let (free, led) = starts(x);
        println!("{name:<30} free {} | led {}", spread(free), spread(led));
    }

    // traffic-design's own released queue: fifteen cars of 4.42 m, its queued cars' median,
    // δ 4 and 0.01 s steps, from the conditions of finding/lankershim-queue-start-wave.yml.
    println!();
    println!("released queue of 15 cars 4.42 m long; traffic-design's calculator: 30.4 km/h, move-off 0.7-0.84 s, 1.66 s; the street: 24.2 km/h, 1.05 s, 2.09 s");
    let released = IdmParams { length: 4.42, ..p };
    for delay in [0.0, 0.8, 1.0, 1.2] {
        let (wave, off, headway, _) = released_queue(released, released.a, 15, 0.01, delay, rules.standing_speed, rules.first_position);
        println!(
            "start delay {delay:<4} s          wave {wave:.1} km/h | median move-off {off:.2} s | {headway:.3} s from position {}",
            rules.first_position
        );
    }
    // The head at the set's free-start a, the median over 240 starts with no one ahead, and the
    // rest at the set's a, as the IDM node reads a street: about 2 for the first car away and
    // 2.5-4 behind it.
    for head_a in [Some(released.a), base.free_start.map(|(a, _)| a)].into_iter().flatten() {
        let (wave, off, headway, all) = released_queue(released, head_a, 15, 0.01, 0.0, rules.standing_speed, rules.first_position);
        let positions: Vec<String> = all.iter().take(5).map(|h| format!("{h:.2}")).collect();
        println!(
            "head a {head_a:<5} m/s²         wave {wave:.1} km/h | median move-off {off:.2} s | {headway:.3} s from position {} | positions 2-6: {}",
            rules.first_position,
            positions.join(" ")
        );
    }
    Ok(())
}
