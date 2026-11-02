//! What micro's vehicles lose slowing on a link into a signal, against what a charge derived from
//! the IDM set slowing on an empty road would add to meso. One lane from a gate, `length` m, a
//! link from a gate (200 m) and a city block (120 m), ends at a line on the starter city's
//! east–west through timing, 25 s green and 5 s amber in 90, and leads on to a lane of 200 m; a
//! vehicle comes on one every 10 s for 3300 s and the run goes on to 3600.
//!
//! On micro, for each vehicle that left the link, the seconds it lost there against v0,
//! ∫(1 − v/v0) dt, stood (below 0.1 m/s), slowing (slower than the step before) and not, then
//! on the lane after, and the share of them that stood; and what the set loses slowing from v0
//! to below 0.1 m/s behind a stand at the link's length and 1000 m ahead on an empty road. On
//! meso, with its head lag as the game charges it and its start-up as the game charges it,
//! reckoned at the set's a, and as the game charges it with the set's slowing to a stand charged
//! each vehicle that stood queued at the line, the seconds a vehicle sent over the line lost on the link and on the
//! lane after, its vehicle-seconds there less the length at v0, with the seconds of start-up
//! charged it there; that start-up over what a start from a stand charges is the stands meso's
//! starts amount to, and those stands times the set's loss slowing to a stand at the link's
//! length is what a slowing charge derived from the set would add; with the stood slowing the
//! start-up includes it, and the stands are not reckoned. And as the game charges it with the
//! set's slowing back from a stand, until within a cell of it, charged each vehicle crossing on
//! while a queue stands ahead of the link's first cell, which the start-up then includes too. A
//! probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example slow-probe

use std::collections::{HashMap, HashSet};

use game::{MesoDefaults, MicroDefaults, MESO_STEP, MICRO_STEP};
use sim_core::idm::IdmParams;
use sim_core::meso::{MesoSim, Source as MesoSource, StartUp};
use sim_core::micro::{MicroSim, Route, Source, StopLine};
use sim_core::network::LaneGraph;

/// Below this speed a micro vehicle counts as stood, m/s.
const STOOD: f64 = 0.1;
const HEADWAY: f64 = 10.0;
const FEED: f64 = 3300.0;
const END: f64 = 3600.0;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let (micro_d, meso_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?);
    let p = micro_d.idm.1;
    let free = &meso_d.start_up.1;
    for length in [200.0, 120.0] {
        let mut g = LaneGraph::new();
        let j: Vec<_> = [0.0, length, length + 200.0].iter().map(|&x| g.add_junction([x, 0.0])).collect();
        let l = [g.add_link(j[0], j[1], length, 1), g.add_link(j[1], j[2], 200.0, 1)];
        g.connect(g.link(l[0]).lanes[0], g.link(l[1]).lanes[0]);
        let line =
            StopLine { lane: g.link(l[0]).lanes[0], cycle: 90.0, offset: 0.0, green_start: 0.0, green_end: 25.0, amber: 5.0, hold: None };

        let mut micro = MicroSim::new(g.clone(), p, MICRO_STEP, micro_d.stop.1);
        if let Some((a, clear)) = micro_d.free_start {
            micro.set_free_start(a, clear);
        }
        micro.add_stop_line(line);
        micro.add_source(Source { lane: g.link(l[0]).lanes[0], headway: HEADWAY, start: 0.0, route: Route::Follow });
        // Each vehicle on the link: its speed the step before and its losses stood, slowing and
        // not; summed into `left` once it is on the lane after.
        let (mut on, mut stood, mut left) = (HashMap::<u64, (f64, [f64; 3])>::new(), HashSet::<u64>::new(), [0.0; 3]);
        let mut n = 0usize;
        let (mut stopped, mut after) = (0usize, 0.0);
        while micro.time() < END {
            micro.step();
            let (dt, gr) = (micro.dt(), micro.graph());
            for v in micro.vehicles() {
                if gr.lane(v.lane).link == l[0] {
                    let e = on.entry(v.id).or_insert((v.v, [0.0; 3]));
                    let k = if v.v < STOOD {
                        stood.insert(v.id);
                        0
                    } else if v.v < e.0 {
                        1
                    } else {
                        2
                    };
                    e.1[k] += (1.0 - v.v / p.v0) * dt;
                    e.0 = v.v;
                } else {
                    after += (1.0 - v.v / p.v0) * dt;
                    if let Some((_, lost)) = on.remove(&v.id) {
                        (0..3).for_each(|k| left[k] += lost[k]);
                        n += 1;
                        stopped += usize::from(stood.contains(&v.id));
                    }
                }
            }
        }
        let nf = n as f64;
        let (to_line, far) = (slowing_to_a_stand(&p, length), slowing_to_a_stand(&p, 1000.0));
        println!(
            "{length} m into the line: micro {n} vehicles, lost {:.3} s each ({:.3} stood, {:.3} slowing, {:.3} not) and {:.3} on the lane after, {:.3} in all, {:.3} of them stood, {:.3} s slowing for each that stood; the set slowing from v0 to a stand {length} m ahead loses {to_line:.3} s, 1000 m ahead {far:.3}",
            left.iter().sum::<f64>() / nf,
            left[0] / nf,
            left[1] / nf,
            left[2] / nf,
            after / nf,
            (left.iter().sum::<f64>() + after) / nf,
            stopped as f64 / nf,
            left[1] / stopped.max(1) as f64
        );

        let stand = StartUp::slowing_to_a_stand(&p);
        for (name, start, slowing, approach) in [
            ("as the game charges it", free.clone(), 0.0, None),
            ("at the set's a", StartUp::from_idm(&p), 0.0, None),
            ("as the game charges it with the stood slowing", free.clone(), stand, None),
            ("as the game charges it with the approach slowing", free.clone(), 0.0, Some(&p)),
        ] {
            let mut meso = MesoSim::new(g.clone(), meso_d.flow_density.1.clone(), MESO_STEP);
            meso.set_stop_decision(meso_d.amber.1);
            meso.set_start_up(start.clone());
            meso.set_stood_slowing(slowing);
            meso.set_approach_slowing(approach);
            if let Some((_, lag)) = &meso_d.head_lag {
                meso.set_head_lag(lag.clone());
            }
            meso.add_stop_line(line);
            meso.set_turns(l[0], &[(l[1], 1.0)]);
            meso.add_source(MesoSource { link: l[0], headway: HEADWAY, start: 0.0 });
            let (mut vs, mut beyond, mut starting, mut on_link) = (0.0, 0.0, 0.0, 0.0);
            while meso.time() < END {
                meso.step();
                if meso.time() >= FEED - 1e-9 {
                    meso.set_source_rate(l[0], 0.0);
                }
                vs += meso.link_vehicles(l[0]) * MESO_STEP;
                beyond += meso.link_vehicles(l[1]) * MESO_STEP;
                starting += meso.starting(l[1]) * MESO_STEP;
                on_link += meso.starting(l[0]) * MESO_STEP;
            }
            let sent = meso.log().movement_sent[l[0].0][0];
            let stands = starting / start.lost(0.0) / sent;
            let charge = if slowing > 0.0 {
                format!("the set's slowing to a stand, {slowing:.3} s, charged each that stood")
            } else if approach.is_some() {
                format!(
                    "the set's slowing back from a stand, {:.3} s, charged each crossing on behind a queue, {:.3} s each on the link",
                    StartUp::slowing_back_from(&p, meso.cell_length(l[0])),
                    on_link / sent
                )
            } else {
                format!("{stands:.3} stands; a slowing charge from the set would add {:.3} s each", stands * to_line)
            };
            println!(
                "  meso, its start-up {name}, {sent:.1} vehicles, lost {:.3} s each on the link and {:.3} on the lane after, {:.3} of it start-up, {:.3} in all, {charge}",
                vs / sent - length / p.v0,
                beyond / sent - 200.0 / p.v0,
                starting / sent,
                (vs + beyond) / sent - (length + 200.0) / p.v0
            );
        }
    }
    Ok(())
}

/// The seconds a vehicle of set `p` loses against v0 slowing from v0 to below STOOD behind
/// something standing `ahead` metres off on an empty road, stepped at MICRO_STEP.
fn slowing_to_a_stand(p: &IdmParams, ahead: f64) -> f64 {
    let (mut v, mut x, mut lost) = (p.v0, 0.0, 0.0);
    while v >= STOOD {
        v = (v + p.acceleration(v, ahead - x, 0.0) * MICRO_STEP).max(0.0);
        x += v * MICRO_STEP;
        lost += (1.0 - v / p.v0) * MICRO_STEP;
    }
    lost
}
