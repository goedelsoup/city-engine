//! Reads the signal-queue-discharge base run by position and by crossing speed, to weigh two
//! readings of divergence/lankershim-queue-discharge.yml that no run has separated: that the
//! harness's queues are several times the street's, so its mean from the fourth position and
//! its median line speed are taken over positions the street's count rarely reaches; and that
//! the engine's headways follow its crossing speeds as the IDM's steady headway does, so the
//! six Lankershim outcomes are one. A last block shortens the queues by lengthening the
//! arrival headway, a harness rule, until they are the street's length.
//!
//!     cargo run --release -p conformance --example discharge-composition
//!
//! The varied values are probes, not values the engine adopts. Output is evidence about the
//! engine, never about cities.

use pack::defaults::{corpora_names, load_choices, ChoicesFile};
use sim_core::discharge::{DischargeObserver, DischargeRules};
use sim_core::idm::IdmParams;
use sim_core::micro::{MicroSim, Route, Source, StopDecision, StopLine};
use sim_core::network::LaneGraph;

struct Setup {
    p: IdmParams,
    free_start: Option<(f64, f64)>,
    stop: StopDecision,
    dt: f64,
    cycle: f64,
    green: f64,
    approach: f64,
    exit: f64,
    duration: f64,
    rules: DischargeRules,
}

fn rule(rules: &ChoicesFile, id: &str) -> Result<f64, String> {
    let c = rules.get(id).ok_or_else(|| format!("conformance/harness.toml has no {id}"))?;
    let v = c.as_f64().ok_or_else(|| format!("harness rule {id} is not a number"))?;
    Ok(c.unit.map_or(v, |u| u.to_si(v)))
}

/// The harness's run, fed at `arrival_headway`, watched for its duration.
fn observe(s: &Setup, arrival_headway: f64) -> DischargeObserver {
    let mut g = LaneGraph::new();
    let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([s.approach, 0.0]), g.add_junction([s.approach + s.exit, 0.0]));
    let (approach, exit) = (g.add_link(a, b, s.approach, 1), g.add_link(b, c, s.exit, 1));
    let (inl, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
    g.connect(inl, out);
    let mut sim = MicroSim::new(g, s.p, s.dt, s.stop);
    sim.add_stop_line(StopLine { lane: inl, cycle: s.cycle, offset: 0.0, green_start: 0.0, green_end: s.green, amber: 0.0, hold: None });
    if let Some((a, clear)) = s.free_start {
        sim.set_free_start(a, clear);
    }
    sim.add_source(Source { lane: inl, headway: arrival_headway, start: 0.0, route: Route::Path(vec![inl, out]) });
    let mut obs = DischargeObserver::new(&sim, inl, out, s.rules);
    while sim.time() + 0.5 * sim.dt() < s.duration {
        sim.step();
        obs.observe(&sim);
    }
    obs
}

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len() as f64
}

fn median(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(f64::total_cmp);
    let k = xs.len();
    if k % 2 == 1 {
        xs[k / 2]
    } else {
        0.5 * (xs[k / 2 - 1] + xs[k / 2])
    }
}

/// The IDM's steady rear-to-rear headway at speed `v`, s: the equilibrium gap
/// (s0 + vT) / sqrt(1 - (v/v0)^δ) plus the car's length, over v.
fn steady_headway(p: IdmParams, v: f64) -> f64 {
    ((p.s0 + v * p.t) / (1.0 - (v / p.v0).powf(p.delta)).sqrt() + p.length) / v
}

/// The harness's measures over the counted cars at positions up to `last`: the mean headway,
/// how many, and the median front-crossing speed.
fn up_to(counted: &[Vec<(usize, f64, f64)>], last: usize) -> (f64, usize, f64) {
    let cars: Vec<&(usize, f64, f64)> = counted.iter().flatten().filter(|c| c.0 <= last).collect();
    let headways: Vec<f64> = cars.iter().map(|c| c.1).collect();
    (mean(&headways), headways.len(), median(cars.iter().map(|c| c.2).collect()))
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
    let setup = Setup {
        p: binding::idm(set)?,
        free_start: binding::idm_free_start(set)?
            .map(|a| rule(&harness, "signal-discharge-free-start-clear-distance").map(|clear| (a, clear)))
            .transpose()?,
        stop: binding::stop_decision(binding::ghm_set(&td, stop_set)?)?,
        dt: rule(&harness, "signal-discharge-time-step")?,
        cycle: q("cycle_length")?,
        green: rule(&harness, "signal-discharge-green")?,
        approach: rule(&harness, "signal-discharge-approach-length")?,
        exit: rule(&harness, "signal-discharge-exit-length")?,
        duration: rule(&harness, "signal-discharge-duration")?,
        rules,
    };
    let base_arrival = rule(&harness, "signal-discharge-arrival-headway")?;
    let first = rules.first_position;
    let p = setup.p;

    println!(
        "lankershim-2005-pooled-fit on the harness's run; the street: 106 queues of at least four through cars, 318 headways from the fourth, so six cars a counted queue on average; 2.09 s (2.01-2.19) from the fourth, positions 2-5 2.68 2.39 2.21 2.09, sixth to eighth 1.85-2.07, 9.5 m/s (9.31-9.77) at the line"
    );
    let obs = observe(&setup, base_arrival);
    let counted = obs.counted();
    let lengths: Vec<usize> = counted.iter().map(|q| q.len() + first - 1).collect();
    let (h, n, v) = up_to(&counted, usize::MAX);
    println!();
    println!(
        "base: {h:.3} s over {n} headways in {} queues, {:.1} cars a counted queue (shortest {}, longest {}), {v:.3} m/s median at the line",
        counted.len(),
        mean(&lengths.iter().map(|&l| l as f64).collect::<Vec<_>>()),
        lengths.iter().min().unwrap(),
        lengths.iter().max().unwrap()
    );

    // By position, from the car behind the head.
    println!();
    println!("by position: mean headway, median and mean front-crossing speed, over the counted queues");
    println!("position  headways  mean headway s  median speed m/s  mean speed m/s");
    for (k, &(h, n)) in obs.headways_by_position().iter().enumerate() {
        let position = k + 2;
        let speeds: Vec<f64> = counted.iter().flatten().filter(|c| c.0 == position).map(|c| c.2).collect();
        let (med, avg) = if speeds.is_empty() { (f64::NAN, f64::NAN) } else { (median(speeds.clone()), mean(&speeds)) };
        println!("{position:>8}  {n:>8}  {h:>14.3}  {med:>16.3}  {avg:>14.3}");
    }

    // The harness's two pooled measures, counted no further down the queue than the street's
    // count mostly reaches.
    println!();
    println!(
        "counted to a position: the mean from the fourth and the median speed, as the harness pools them, over positions 4 to the last"
    );
    println!("last position  headways  mean headway s  median speed m/s");
    for last in [6, 7, 8, 10, 12, 15, 20, usize::MAX] {
        let (h, n, v) = up_to(&counted, last);
        let label = if last == usize::MAX { "all".to_string() } else { last.to_string() };
        println!("{label:>13}  {n:>8}  {h:>14.3}  {v:>16.3}");
    }

    // By crossing speed: whether the headway follows the speed as the IDM's steady headway does.
    println!();
    println!("by front-crossing speed, 1 m/s bins: mean headway against the set's steady headway at the bin's mean speed");
    println!("speed m/s  headways  mean headway s  steady headway s  mean position");
    let (lo, hi) = counted.iter().flatten().fold((f64::MAX, f64::MIN), |(lo, hi), c| (lo.min(c.2), hi.max(c.2)));
    let mut bin = lo.floor();
    while bin < hi {
        let cars: Vec<&(usize, f64, f64)> = counted.iter().flatten().filter(|c| c.2 >= bin && c.2 < bin + 1.0).collect();
        if !cars.is_empty() {
            let speeds: Vec<f64> = cars.iter().map(|c| c.2).collect();
            let headways: Vec<f64> = cars.iter().map(|c| c.1).collect();
            let positions: Vec<f64> = cars.iter().map(|c| c.0 as f64).collect();
            println!(
                "{:>4.0}-{:<4.0}  {:>8}  {:>14.3}  {:>16.3}  {:>13.1}",
                bin,
                bin + 1.0,
                cars.len(),
                mean(&headways),
                steady_headway(p, mean(&speeds)),
                mean(&positions)
            );
        }
        bin += 1.0;
    }
    println!(
        "the set's steady headway: {:.3} s at the street's 9.53 m/s, {:.3} s at the engine's {v:.3} m/s; at 9.53 m/s the street's 2.09 s is {:.3} s above it",
        steady_headway(p, 9.53),
        steady_headway(p, v),
        2.09 - steady_headway(p, 9.53)
    );

    // Shorter queues: the arrival headway lengthened until the counted queues are the street's
    // six cars.
    println!();
    println!("arrival headway lengthened, the rest the harness's: the counted queues shorten towards the street's");
    println!("arrival s  queues  cars a queue  headways  mean from 4th s  positions 2-6                 median speed m/s");
    for arrival in [base_arrival, 4.0, 6.0, 8.0, 10.0, 12.0, 15.0] {
        let obs = observe(&setup, arrival);
        let counted = obs.counted();
        if counted.is_empty() {
            println!("{arrival:>9.1}  no queue counted");
            continue;
        }
        let lengths: Vec<f64> = counted.iter().map(|q| (q.len() + first - 1) as f64).collect();
        let (h, n, v) = up_to(&counted, usize::MAX);
        let positions: Vec<String> = obs.headways_by_position().iter().take(5).map(|(h, _)| format!("{h:.2}")).collect();
        println!(
            "{arrival:>9.1}  {:>6}  {:>12.1}  {n:>8}  {h:>15.3}  {:<28}  {v:>16.3}",
            counted.len(),
            mean(&lengths),
            positions.join(" ")
        );
    }
    Ok(())
}
