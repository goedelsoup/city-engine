//! How fast each tier lets a queue go over a line. The slow probe's road: one lane from a gate,
//! 200 m, ends at a line on the starter city's east–west through timing, 25 s green and 5 s
//! amber in 90, and leads on to a lane of 200 m; a vehicle comes on one every 10 s for 3300 s
//! and the run goes on to 3600. For each tier, the vehicles over the line by each second into
//! the cycle, from the green's start, on the mean over the cycles from the third to the last
//! fed, and the mean second into the cycle a vehicle crosses; then the seconds a vehicle loses
//! against v0 on the link and on the lane after. Micro runs as the slow probe runs it, and on the
//! mean over its first vehicle sent 0, 1, … 9 s into the run, which spreads its arrivals over the
//! cycle as meso's fluid source does. Micro's crossing is reckoned back
//! from its first reading beyond the line at its speed then; meso's is what its line sent each
//! step, at the step's middle. Then the queue-start probe's queue of 18, standing at a red until
//! 90 s and green after: the seconds after the green each tier has put 1, 2, … 18 over, meso a
//! fluid read where its count passes each whole vehicle, and the mean headway between the second
//! and the last but one beside the headway at meso's curve's capacity. Meso runs each time with
//! its head lag as the game charges it, and again with the set's free-start head lag taken
//! against its curve's capacity and carried past it. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example discharge-probe

use std::collections::{HashMap, HashSet};

use game::{MesoDefaults, MicroDefaults, MESO_STEP, MICRO_STEP};
use sim_core::meso::{HeadLag, MesoSim, Source as MesoSource};
use sim_core::micro::{MicroSim, Route, Source, StopLine};
use sim_core::network::{LaneGraph, LinkId};

const CYCLE: f64 = 90.0;
const HEADWAY: f64 = 10.0;
const FEED: f64 = 3300.0;
const END: f64 = 3600.0;
/// The cycles counted, from the third to the last fed.
const FIRST: usize = 2;
const LAST: usize = (FEED / CYCLE) as usize;
/// Seconds into the cycle shown.
const SHOWN: usize = 40;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let (micro_d, meso_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?);
    let p = micro_d.idm.1;
    let free_a = micro_d.free_start.map_or(p.a, |f| f.0);
    let against = HeadLag::against_capacity(&p, free_a, meso_d.flow_density.1.capacity());
    let lags = [meso_d.head_lag.as_ref().map(|h| &h.1), Some(&against)];

    let mut g = LaneGraph::new();
    let j: Vec<_> = [0.0, 200.0, 400.0].iter().map(|&x| g.add_junction([x, 0.0])).collect();
    let l = [g.add_link(j[0], j[1], 200.0, 1), g.add_link(j[1], j[2], 200.0, 1)];
    g.connect(g.link(l[0]).lanes[0], g.link(l[1]).lanes[0]);
    let line =
        StopLine { lane: g.link(l[0]).lanes[0], cycle: CYCLE, offset: 0.0, green_start: 0.0, green_end: 25.0, amber: 5.0, hold: None };

    // Crossings by tenth of a second into the cycle, over the cycles counted, and the seconds
    // lost on the link against v0 by each vehicle that left it, on the mean; micro's source
    // first sends `start` s into the run.
    let bins = (CYCLE * 10.0) as usize;
    let micro_run = |start: f64| {
        let mut at = vec![0.0; bins];
        let mut micro = MicroSim::new(g.clone(), p, MICRO_STEP, micro_d.stop.1);
        if let Some((a, clear)) = micro_d.free_start {
            micro.set_free_start(a, clear);
        }
        micro.add_stop_line(line);
        micro.add_source(Source { lane: g.link(l[0]).lanes[0], headway: HEADWAY, start, route: Route::Follow });
        let (mut entered, mut crossed) = (HashMap::new(), HashSet::new());
        let (mut on_link, mut n, mut after) = (0.0, 0usize, 0.0);
        while micro.time() < END {
            micro.step();
            let (t, gr) = (micro.time(), micro.graph());
            after += micro.vehicles().iter().filter(|v| gr.lane(v.lane).link == l[1]).map(|v| (1.0 - v.v / p.v0) * micro.dt()).sum::<f64>();
            for v in micro.vehicles() {
                if gr.lane(v.lane).link == l[0] {
                    entered.entry(v.id).or_insert(t - micro.dt() - v.s / v.v.max(1e-9));
                } else if crossed.insert(v.id) {
                    let at_line = t - v.s / v.v.max(1e-9);
                    tally(&mut at, at_line, 1.0);
                    if let Some(e) = entered.get(&v.id) {
                        on_link += at_line - e;
                        n += 1;
                    }
                }
            }
        }
        (at, on_link / n as f64 - 200.0 / p.v0, after / crossed.len() as f64)
    };
    let (micro_at, micro_lost, micro_after) = micro_run(0.0);
    // The arrivals' phase in the cycle, which a fluid spreads, averaged over whole seconds.
    let starts: Vec<f64> = (0..HEADWAY as usize).map(|k| k as f64).collect();
    let (mut spread_at, mut spread_lost, mut spread_after) = (vec![0.0; bins], 0.0, 0.0);
    for &start in &starts {
        let (at, lost, after) = micro_run(start);
        at.iter().enumerate().for_each(|(i, n)| spread_at[i] += n / starts.len() as f64);
        spread_lost += lost / starts.len() as f64;
        spread_after += after / starts.len() as f64;
    }

    // Meso's crossings, what it sent, and its vehicle-seconds on the link and the lane after.
    let meso_run = |lag: Option<&HeadLag>| {
        let mut meso_at = vec![0.0; bins];
        let mut meso = meso_sim(&g, &meso_d, lag, line, l[0], l[1]);
        meso.add_source(MesoSource { link: l[0], headway: HEADWAY, start: 0.0 });
        let (mut sent, mut vs, mut beyond) = (0.0, 0.0, 0.0);
        while meso.time() < END {
            meso.step();
            if meso.time() >= FEED - 1e-9 {
                meso.set_source_rate(l[0], 0.0);
            }
            vs += meso.link_vehicles(l[0]) * MESO_STEP;
            beyond += meso.link_vehicles(l[1]) * MESO_STEP;
            let now = meso.log().movement_sent[l[0].0][0];
            tally(&mut meso_at, meso.time() - MESO_STEP / 2.0, now - sent);
            sent = now;
        }
        (meso_at, sent, vs, beyond)
    };
    let (meso_at, sent, vs, beyond) = meso_run(lags[0]);
    let (cap_at, cap_sent, cap_vs, cap_beyond) = meso_run(lags[1]);

    let cycles = (LAST - FIRST) as f64;
    println!("200 m into the line, a vehicle every {HEADWAY} s; over the line by each second into the cycle, a cycle, on the mean over cycles {} to {LAST}:", FIRST + 1);
    let cum = |at: &[f64], s: usize| at[..s * 10].iter().sum::<f64>() / cycles;
    for s in (1..=SHOWN).step_by(1) {
        println!(
            "  {s:2} s: micro {:.3}, its arrivals spread {:.3}, meso {:.3}, its lag against capacity {:.3}",
            cum(&micro_at, s),
            cum(&spread_at, s),
            cum(&meso_at, s),
            cum(&cap_at, s)
        );
    }
    let mean = |at: &[f64]| at.iter().enumerate().map(|(i, n)| (i as f64 + 0.5) / 10.0 * n).sum::<f64>() / at.iter().sum::<f64>();
    println!(
        "  a cycle in all micro {:.3}, spread {:.3}, meso {:.3}, against capacity {:.3}; the mean second into the cycle a vehicle crosses micro {:.3}, spread {:.3}, meso {:.3}, against capacity {:.3}",
        micro_at.iter().sum::<f64>() / cycles,
        spread_at.iter().sum::<f64>() / cycles,
        meso_at.iter().sum::<f64>() / cycles,
        cap_at.iter().sum::<f64>() / cycles,
        mean(&micro_at),
        mean(&spread_at),
        mean(&meso_at),
        mean(&cap_at)
    );
    println!(
        "  lost against v0, s a vehicle, on the link and on the lane after: micro {micro_lost:.3} and {micro_after:.3}, its arrivals spread {spread_lost:.3} and {spread_after:.3}, meso {:.3} and {:.3}, its lag against capacity {:.3} and {:.3}",
        vs / sent - 200.0 / p.v0,
        beyond / sent - 200.0 / p.v0,
        cap_vs / cap_sent - 200.0 / p.v0,
        cap_beyond / cap_sent - 200.0 / p.v0
    );

    released(&p, &micro_d, &meso_d, lags)
}

/// Adds `n` crossings at time `t` to `at`, by tenth of a second into the cycle, if `t` falls in
/// the cycles counted.
fn tally(at: &mut [f64], t: f64, n: f64) {
    let c = (t / CYCLE).floor() as usize;
    if (FIRST..LAST).contains(&c) && n > 0.0 {
        at[((t - c as f64 * CYCLE) * 10.0) as usize] += n;
    }
}

fn meso_sim(g: &LaneGraph, meso_d: &MesoDefaults, lag: Option<&HeadLag>, line: StopLine, from: LinkId, to: LinkId) -> MesoSim {
    let mut meso = MesoSim::new(g.clone(), meso_d.flow_density.1.clone(), MESO_STEP);
    meso.set_stop_decision(meso_d.amber.1);
    meso.set_start_up(meso_d.start_up.1.clone());
    if let Some(lag) = lag {
        meso.set_head_lag(lag.clone());
    }
    meso.add_stop_line(line);
    meso.set_turns(from, &[(to, 1.0)]);
    meso
}

/// The queue-start probe's queue: a feeder lane of 200 m lets through one every 3 s for 60 s,
/// they stand on the 200 m lane beyond it at a line red until 90 s, and leave on to 3000 m.
fn released(
    p: &sim_core::idm::IdmParams,
    micro_d: &MicroDefaults,
    meso_d: &MesoDefaults,
    lags: [Option<&HeadLag>; 2],
) -> Result<(), String> {
    const RED: f64 = 90.0;
    let mut g = LaneGraph::new();
    let j: Vec<_> = [0.0, 200.0, 400.0, 3400.0].iter().map(|&x| g.add_junction([x, 0.0])).collect();
    let l = [g.add_link(j[0], j[1], 200.0, 1), g.add_link(j[1], j[2], 200.0, 1), g.add_link(j[2], j[3], 3000.0, 1)];
    g.connect(g.link(l[0]).lanes[0], g.link(l[1]).lanes[0]);
    g.connect(g.link(l[1]).lanes[0], g.link(l[2]).lanes[0]);
    let feed = StopLine { lane: g.link(l[0]).lanes[0], cycle: 1e5, offset: 0.0, green_start: 0.0, green_end: 60.0, amber: 0.0, hold: None };
    let line = StopLine { lane: g.link(l[1]).lanes[0], cycle: 1e5, offset: 0.0, green_start: RED, green_end: 9e4, amber: 0.0, hold: None };

    let mut micro = MicroSim::new(g.clone(), *p, MICRO_STEP, micro_d.stop.1);
    if let Some((a, clear)) = micro_d.free_start {
        micro.set_free_start(a, clear);
    }
    micro.add_stop_line(feed);
    micro.add_stop_line(line);
    micro.add_source(Source { lane: g.link(l[0]).lanes[0], headway: 3.0, start: 0.0, route: Route::Follow });
    let (mut seen, mut micro_t) = (HashSet::new(), Vec::new());
    while micro.time() < 400.0 {
        micro.step();
        let (t, gr) = (micro.time(), micro.graph());
        for v in micro.vehicles().iter().filter(|v| gr.lane(v.lane).link == l[2]) {
            if seen.insert(v.id) {
                micro_t.push(t - v.s / v.v.max(1e-9) - RED);
            }
        }
    }
    micro_t.sort_by(f64::total_cmp);
    let n = micro_t.len();

    let meso_run = |lag: Option<&HeadLag>| {
        let mut meso = meso_sim(&g, meso_d, lag, line, l[1], l[2]);
        meso.set_turns(l[0], &[(l[1], 1.0)]);
        meso.add_source(MesoSource { link: l[0], headway: 3.0, start: 0.0 });
        let (mut meso_t, mut sent) = (Vec::new(), 0.0);
        while meso.time() < 400.0 {
            meso.step();
            if meso.log().entered >= n as f64 - 1e-9 {
                meso.set_source_rate(l[0], 0.0);
            }
            let now = meso.log().movement_sent[l[1].0][0];
            // Where the count passes each whole vehicle, between the step's start and end.
            while (meso_t.len() as f64 + 1.0) <= now + 1e-9 && meso_t.len() < n {
                let k = meso_t.len() as f64 + 1.0;
                meso_t.push(meso.time() - MESO_STEP * (now - k) / (now - sent).max(1e-12) - RED);
            }
            sent = now;
        }
        (meso_t, meso.flow_density().capacity())
    };
    let ((meso_t, capacity), (cap_t, _)) = (meso_run(lags[0]), meso_run(lags[1]));
    let shown = |t: Option<&f64>| t.map_or("-".to_string(), |b| format!("{b:6.2}"));
    let row: Vec<String> = micro_t
        .iter()
        .enumerate()
        .map(|(k, a)| {
            format!("{:2}: micro {a:6.2}, meso {}, its lag against capacity {}", k + 1, shown(meso_t.get(k)), shown(cap_t.get(k)))
        })
        .collect();
    println!(
        "a queue of {n} standing at a red until {RED} s; seconds after the green each tier has put that many over:\n  {}",
        row.join("\n  ")
    );
    let headway = |t: &[f64]| (t[t.len() - 2] - t[1]) / (t.len() - 3) as f64;
    println!(
        "  mean headway from the 2nd to the {}th over: micro {:.3} s, meso {:.3} s, its lag against capacity {:.3} s; meso's curve at capacity {:.3} s",
        n - 1,
        headway(&micro_t),
        headway(&meso_t),
        headway(&cap_t),
        1.0 / capacity
    );
    Ok(())
}
