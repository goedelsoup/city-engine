//! Where micro's vehicles slow on a link into a signal, against where meso's cells charge a
//! loss and where a lone car of the IDM set slowing to a stand loses it. The slow probe's road:
//! one lane from a gate, `length` m, a link from a gate (200 m) and a city block (120 m), ends at
//! a line on the starter city's east–west through timing, 25 s green and 5 s amber in 90, and
//! leads on to a lane of 200 m; a vehicle comes on one every 10 s for 3300 s and the run goes on
//! to 3600.
//!
//! By meso's cells back from the line, for each vehicle that left the link: micro's seconds
//! lost against v0, ∫(1 − v/v0) dt, stood (below 0.1 m/s), slowing (slower than the step
//! before) and not; meso's lost at its curve's speed for each cell's density, its start and head
//! lag as the game charges them, and again with the set's slowing back from a stand, until
//! within a cell of it, charged each vehicle crossing on while a queue stands ahead of the
//! link's first cell, beside it what that charges on the link before the first cell. Then micro's slowing and not by the gap to the stand ahead in
//! 20 m bins, the stand the nearest stood vehicle ahead in the lane, or the line while it is not
//! green and none stands before it, or none; beside what the set loses slowing from v0 behind a
//! stand 1000 m ahead on an empty road, by its gap to the stand in the same bins, until it is
//! below 0.1 m/s. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example approach-probe

use std::collections::HashMap;

use game::{MesoDefaults, MicroDefaults, MESO_STEP, MICRO_STEP};
use sim_core::idm::IdmParams;
use sim_core::meso::{MesoSim, Source as MesoSource};
use sim_core::micro::{MicroSim, Route, Source, StopLine};
use sim_core::network::LaneGraph;

/// Below this speed a micro vehicle counts as stood, m/s.
const STOOD: f64 = 0.1;
const HEADWAY: f64 = 10.0;
const FEED: f64 = 3300.0;
const END: f64 = 3600.0;
/// The bins of the gap to a stand, m; past the last, and with none ahead, are their own.
const BIN: f64 = 20.0;
const BINS: usize = 10;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let (micro_d, meso_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?);
    let p = micro_d.idm.1;
    let lone = lone_by_gap(&p, 1000.0);
    for length in [200.0, 120.0] {
        let mut g = LaneGraph::new();
        let j: Vec<_> = [0.0, length, length + 200.0].iter().map(|&x| g.add_junction([x, 0.0])).collect();
        let l = [g.add_link(j[0], j[1], length, 1), g.add_link(j[1], j[2], 200.0, 1)];
        g.connect(g.link(l[0]).lanes[0], g.link(l[1]).lanes[0]);
        let line = StopLine { lane: g.link(l[0]).lanes[0], cycle: 90.0, offset: 0.0, green_start: 0.0, green_end: 25.0, amber: 5.0 };

        // Meso's loss by cell back from the line, the seconds it holds vehicles before the first
        // cell, and what it sent over the line; plain and with the approach slowing.
        let run = |approach: Option<&IdmParams>| {
            let mut meso = MesoSim::new(g.clone(), meso_d.flow_density.1.clone(), MESO_STEP);
            meso.set_stop_decision(meso_d.amber.1);
            meso.set_start_up(meso_d.start_up.1.clone());
            if let Some((_, lag)) = &meso_d.head_lag {
                meso.set_head_lag(lag.clone());
            }
            meso.set_approach_slowing(approach);
            meso.add_stop_line(line);
            meso.set_turns(l[0], &[(l[1], 1.0)]);
            meso.add_source(MesoSource { link: l[0], headway: HEADWAY, start: 0.0 });
            let cell = meso.cell_length(l[0]);
            let cells = (length / cell).round() as usize;
            let (mut curve, mut held) = (vec![0.0; cells], 0.0);
            while meso.time() < END {
                meso.step();
                if meso.time() >= FEED - 1e-9 {
                    meso.set_source_rate(l[0], 0.0);
                }
                let fd = meso.flow_density();
                // The densities run from upstream, `curve` back from the line.
                for (c, &k) in meso.densities(l[0]).iter().enumerate() {
                    if k > 0.0 {
                        curve[cells - 1 - c] += k * cell * (1.0 - fd.flow(k) / (k * fd.free_speed())) * MESO_STEP;
                    }
                }
                held += meso.starting(l[0]) * MESO_STEP;
            }
            (cell, curve, held, meso.log().movement_sent[l[0].0][0])
        };
        let (cell, curve, _, sent) = run(None);
        let (_, charged, held, charged_sent) = run(Some(&p));
        let cells = curve.len();

        let mut micro = MicroSim::new(g.clone(), p, MICRO_STEP, micro_d.stop.1);
        if let Some((a, clear)) = micro_d.free_start {
            micro.set_free_start(a, clear);
        }
        micro.add_stop_line(line);
        micro.add_source(Source { lane: g.link(l[0]).lanes[0], headway: HEADWAY, start: 0.0, route: Route::Follow });
        // By cell back from the line: stood, slowing, not. By gap to the stand ahead: slowing and
        // not, bins then past them then none ahead.
        let (mut by_cell, mut by_gap) = (vec![[0.0; 3]; cells], vec![[0.0; 2]; BINS + 2]);
        let mut was = HashMap::<u64, f64>::new();
        let mut n = 0usize;
        let car = micro.vehicle_length();
        while micro.time() < END {
            micro.step();
            let (dt, t, gr) = (micro.dt(), micro.time(), micro.graph());
            let green = line.is_green(t);
            let mut on: Vec<_> = micro.vehicles().iter().filter(|v| gr.lane(v.lane).link == l[0]).collect();
            on.sort_by(|a, b| b.s.total_cmp(&a.s));
            let mut now = HashMap::new();
            // The back of the nearest stand ahead, m from the lane's start.
            let mut stand = if green { None } else { Some(length) };
            for v in on {
                let before = was.get(&v.id).copied();
                let lost = (1.0 - v.v / p.v0) * dt;
                let c = (((length - v.s) / cell).floor().max(0.0) as usize).min(cells - 1);
                let b = stand.map_or(BINS + 1, |x: f64| (((x - v.s) / BIN).floor().max(0.0) as usize).min(BINS));
                if v.v < STOOD {
                    by_cell[c][0] += lost;
                } else {
                    let k = usize::from(!before.is_some_and(|w| v.v < w));
                    by_cell[c][k + 1] += lost;
                    by_gap[b][k] += lost;
                }
                if v.v < STOOD {
                    stand = Some(v.s - car);
                }
                now.insert(v.id, v.v);
            }
            n += was.keys().filter(|id| !now.contains_key(id)).count();
            was = now;
        }
        let nf = n as f64;
        let row: Vec<String> = (0..cells)
            .map(|c| {
                let [s, w, o] = by_cell[c];
                format!(
                    "{c}: micro {:.3} ({:.3} stood, {:.3} slowing, {:.3} not), meso {:.3}, charged {:.3}",
                    (s + w + o) / nf,
                    s / nf,
                    w / nf,
                    o / nf,
                    curve[c] / sent,
                    charged[c] / charged_sent
                )
            })
            .collect();
        println!("{length} m into the line, micro {n} vehicles, meso {sent:.1}; lost by {cell} m cells back from the line, s a vehicle:");
        println!("  {}", row.join("\n  "));
        println!(
            "  in all micro {:.3}, meso {:.3}, charged {:.3} in the cells and {:.3} before the first",
            by_cell.iter().flatten().sum::<f64>() / nf,
            curve.iter().sum::<f64>() / sent,
            charged.iter().sum::<f64>() / charged_sent,
            held / charged_sent
        );
        let gap: Vec<String> = (0..BINS + 2)
            .map(|b| {
                let at = match b {
                    b if b < BINS => format!("{}–{} m", b as f64 * BIN, (b + 1) as f64 * BIN),
                    BINS => format!("{} m on", BINS as f64 * BIN),
                    _ => "none ahead".to_string(),
                };
                let lone = lone.get(b).map_or(String::new(), |x| format!(", the lone car {x:.3} a stand"));
                format!("{at}: micro slowing {:.3}, not {:.3}{lone}", by_gap[b][0] / nf, by_gap[b][1] / nf)
            })
            .collect();
        println!("  micro's moving loss by the gap to the stand ahead, s a vehicle:\n  {}", gap.join("\n  "));
    }
    Ok(())
}

/// What a vehicle of set `p` loses against v0 slowing from v0 behind a stand `ahead` m off on
/// an empty road, by its gap to the stand in BIN bins and one past them, until below STOOD,
/// stepped at MICRO_STEP.
fn lone_by_gap(p: &IdmParams, ahead: f64) -> Vec<f64> {
    let mut by = vec![0.0; BINS + 1];
    let (mut v, mut x) = (p.v0, 0.0);
    while v >= STOOD {
        v = (v + p.acceleration(v, ahead - x, 0.0) * MICRO_STEP).max(0.0);
        x += v * MICRO_STEP;
        by[(((ahead - x) / BIN).floor().max(0.0) as usize).min(BINS)] += (1.0 - v / p.v0) * MICRO_STEP;
    }
    by
}
