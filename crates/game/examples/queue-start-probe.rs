//! What a car leaving a standing queue loses reaching speed on micro, against what a lone car
//! loses, which meso's start-up charges every vehicle leaving a queue, and what each tier charges
//! a released queue on the link beyond its line. A feeder lane of 200 m lets through the cars
//! arriving one every 3 s in the first 60 s and none after; they stand on the 200 m lane beyond
//! it at a line red until 90 s and green after, and leave on to a lane of 3000 m, or of a city
//! block, 120 m. Micro's queue heads move off with the set's free-start a, as the game's do. Meso,
//! a fluid, has no feeder line: its source stops once it has sent as many vehicles as micro put
//! over the line, and it holds a queue back by the game's head lag.
//!
//! On the 3000 m lane, for each car stood in the queue when the line turns green, in order from
//! the line, it prints its speed at the line and the seconds it loses against v0 from crossing
//! the line, ∫(1 − v/v0) dt, at each 500 m and the far end, beside what the IDM set loses
//! accelerating on an empty road from its speed at the line, by the free-start a, meso's
//! start-up as the game charges it, and by the set's a. Then, on each length, each tier's
//! vehicle-seconds on the lane beyond the line for each vehicle that crossed it, run until the
//! lane is empty, less its length at v0: micro's, and meso's with its start-up as the game
//! charges it, reckoned at the set's a, with none, and as the game charges it with the set's
//! slowing to a stand charged each vehicle that stood queued at the line, and with the set's
//! slowing back from a stand charged each vehicle crossing on while a queue stands ahead of a
//! link's first cell, and as the game charges it with the set's free-start head lag taken
//! against the curve's capacity and carried past it. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example queue-start-probe

use std::collections::HashMap;

use game::{MesoDefaults, MicroDefaults, MESO_STEP, MICRO_STEP};
use sim_core::meso::{HeadLag, MesoSim, Source as MesoSource, StartUp};
use sim_core::micro::{MicroSim, Route, Source, StopLine};
use sim_core::network::{LaneGraph, LinkId};

const FEED: f64 = 60.0;
const RED: f64 = 90.0;
const HEADWAY: f64 = 3.0;
const END: f64 = 2000.0;

/// The feeder, the queue's lane and the lane beyond, `beyond` m; and the two lines.
fn road(beyond: f64) -> (LaneGraph, [LinkId; 3], [StopLine; 2]) {
    let mut g = LaneGraph::new();
    let j: Vec<_> = [0.0, 200.0, 400.0, 400.0 + beyond].iter().map(|&x| g.add_junction([x, 0.0])).collect();
    let l = [g.add_link(j[0], j[1], 200.0, 1), g.add_link(j[1], j[2], 200.0, 1), g.add_link(j[2], j[3], beyond, 1)];
    g.connect(g.link(l[0]).lanes[0], g.link(l[1]).lanes[0]);
    g.connect(g.link(l[1]).lanes[0], g.link(l[2]).lanes[0]);
    let feed = StopLine { lane: g.link(l[0]).lanes[0], cycle: 1e5, offset: 0.0, green_start: 0.0, green_end: FEED, amber: 0.0, hold: None };
    let line = StopLine { lane: g.link(l[1]).lanes[0], cycle: 1e5, offset: 0.0, green_start: RED, green_end: 9e4, amber: 0.0, hold: None };
    (g, l, [feed, line])
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let (micro_d, meso_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?);
    let p = micro_d.idm.1;
    let (free, set) = (&meso_d.start_up.1, StartUp::from_idm(&p));
    let against = HeadLag::against_capacity(&p, micro_d.free_start.map_or(p.a, |f| f.0), meso_d.flow_density.1.capacity());
    let lag = meso_d.head_lag.as_ref().map(|h| &h.1);
    println!("set: a {:.3}, free-start a {:.3}, v0 {:.2} m/s", p.a, micro_d.free_start.map_or(p.a, |f| f.0), p.v0);
    for beyond in [3000.0, 120.0] {
        let (g, l, lines) = road(beyond);
        let mut micro = MicroSim::new(g.clone(), p, MICRO_STEP, micro_d.stop.1);
        if let Some((a, clear)) = micro_d.free_start {
            micro.set_free_start(a, clear);
        }
        lines.iter().for_each(|&s| micro.add_stop_line(s));
        micro.add_source(Source { lane: g.link(l[0]).lanes[0], headway: HEADWAY, start: 0.0, route: Route::Follow });
        // The queue at the green, from the line; each car's crossing (time, speed), its last
        // reading beyond the line (time, position, speed), and when it passed each 500 m.
        let marks: Vec<f64> = (1..).map(|i| i as f64 * 500.0).take_while(|&m| m < beyond).collect();
        let (mut queue, mut crossed, mut last, mut passed) =
            (Vec::new(), HashMap::<u64, (f64, f64)>::new(), HashMap::<u64, (f64, f64, f64)>::new(), HashMap::<u64, Vec<f64>>::new());
        let mut vs = 0.0;
        while micro.time() < END {
            micro.step();
            let (t, gr) = (micro.time(), micro.graph());
            if queue.is_empty() && t >= RED - 1e-9 {
                let mut stood: Vec<(f64, u64)> =
                    micro.vehicles().iter().filter(|v| v.v < 0.1 && gr.lane(v.lane).link == l[1]).map(|v| (-v.s, v.id)).collect();
                stood.sort_by(|x, y| x.0.total_cmp(&y.0));
                queue = stood.into_iter().map(|s| s.1).collect();
            }
            for v in micro.vehicles().iter().filter(|v| gr.lane(v.lane).link == l[2]) {
                vs += micro.dt();
                crossed.entry(v.id).or_insert((t - v.s / v.v.max(1e-9), v.v));
                if let Some(&(t0, s0, _)) = last.get(&v.id) {
                    let at = passed.entry(v.id).or_default();
                    at.extend(marks.iter().filter(|&&m| s0 < m && v.s >= m).map(|&m| t0 + (t - t0) * (m - s0) / (v.s - s0)));
                }
                last.insert(v.id, (t, v.s, v.v));
            }
        }
        if beyond > 1000.0 {
            println!("{} cars queued at the green; on {beyond} m beyond the line:", queue.len());
            for (k, id) in queue.iter().enumerate() {
                let (Some(&(tc, vc)), Some(&(tl, sl, vl))) = (crossed.get(id), last.get(id)) else { continue };
                let end = tl + (beyond - sl) / vl;
                let by: Vec<String> = passed[id]
                    .iter()
                    .chain([&end])
                    .zip(marks.iter().chain([&beyond]))
                    .map(|(&ta, &m)| format!("{:.2}", ta - tc - m / p.v0))
                    .collect();
                println!(
                    "  car {k:2}: {vc:5.2} m/s at the line, loses by each 500 m and the end {}; a lone car from that speed {:.3} s by the free-start a, {:.3} by the set's a",
                    by.join(" "),
                    free.lost(vc),
                    set.lost(vc)
                );
            }
        }
        let n = crossed.len() as f64;
        let mut row = vec![format!("micro {:.3}", vs / n - beyond / p.v0)];
        for (name, start, slowing, approach, lag) in [
            ("meso as the game charges", Some(free.clone()), 0.0, None, lag),
            ("at the set's a", Some(set.clone()), 0.0, None, lag),
            ("with none", None, 0.0, None, lag),
            ("as the game charges with the stood slowing", Some(free.clone()), StartUp::slowing_to_a_stand(&p), None, lag),
            ("as the game charges with the approach slowing", Some(free.clone()), 0.0, Some(&p), lag),
            ("as the game charges with the head lag against capacity", Some(free.clone()), 0.0, None, Some(&against)),
        ] {
            let mut meso = MesoSim::new(g.clone(), meso_d.flow_density.1.clone(), MESO_STEP);
            meso.set_stop_decision(meso_d.amber.1);
            if let Some(st) = start {
                meso.set_start_up(st);
            }
            meso.set_stood_slowing(slowing);
            meso.set_approach_slowing(approach);
            if let Some(lag) = lag {
                meso.set_head_lag(lag.clone());
            }
            meso.add_stop_line(lines[1]);
            meso.set_turns(l[0], &[(l[1], 1.0)]);
            meso.set_turns(l[1], &[(l[2], 1.0)]);
            meso.add_source(MesoSource { link: l[0], headway: HEADWAY, start: 0.0 });
            let mut vs = 0.0;
            while meso.time() < END {
                meso.step();
                if meso.log().entered >= n - 1e-9 {
                    meso.set_source_rate(l[0], 0.0);
                }
                vs += meso.link_vehicles(l[2]) * MESO_STEP;
            }
            let n = meso.log().movement_sent[l[1].0][0];
            row.push(format!("{name} {:.3} of {n:.1}", vs / n - beyond / p.v0));
        }
        println!("{n} vehicles over the line on to {beyond} m, seconds lost beyond it for each: {}", row.join(", "));
    }
    Ok(())
}
