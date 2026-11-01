//! When in the cycle each tier holds its vehicles in the line's cell, on the link probe's run: the
//! lens with the whole city in view and meso alone, from empty at the busiest hour, no walkers,
//! over `minutes` of game time (default 10), the lens read after each of its steps and meso
//! stepped to each minute after it. On the links into a signal, from a gate and between signals,
//! it sums each tier's vehicle-seconds in the last of meso's cells, micro's by where its vehicles
//! are along the link, by the way each vehicle turns next, through or left, and by where its
//! movement's line is in its cycle, in 5 s from the start of its green, with each way's green and
//! amber; and the same upstream of the line's cell, meso's vehicles reaching speed, bound for no
//! movement yet, shared among the movements by the link's turn shares; and the vehicles each tier
//! sent over the line in each of those 5 s, micro's a vehicle seen on the link one step and off
//! it the next, in the bin it was in when last seen there, meso's by its movements' log, with the
//! seconds each spent on the link for each sent; and in each of the green's first 20 s the
//! vehicles each tier sent over a lane of the line in a green, over the lanes of the movements
//! and the greens begun in the run, beside the curve's capacity and the rate at which a queue of
//! micro's IDM set released standing s0 apart, its head at the line on the free-start a, sends
//! its cars over. HEADLAG=standing or rising runs meso's head lag as the probes' head-lag switch
//! has it. SEED, if set, draws the lens's routes from another seed than the game's. A
//! probe; output is evidence about the engine, never about cities.
//!
//!     [SEED=n] [HEADLAG=standing|rising] cargo run --release -p game --example line-probe -- [minutes]

use game::{busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use std::collections::HashMap;

use sim_core::meso::released_queue;
use sim_core::micro::{Route, StopLine};
use sim_core::network::LinkId;

#[path = "shared/head_lag.rs"]
mod head_lag;

/// The width of a bin of the cycle, s.
const BIN: f64 = 5.0;

/// The kind of link, the way and the bin of the cycle a vehicle is bound for, and the seconds
/// since its line's green began.
type Bound = (usize, usize, usize, f64);
/// The green's first seconds read one by one.
const FIRST: usize = 20;

/// Seconds since `line`'s green began at `t`.
fn into_green(line: &StopLine, t: f64) -> f64 {
    (t - line.offset - line.green_start).rem_euclid(line.cycle)
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, mut meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    println!("head lag: {}", head_lag::apply(&micro_d, &mut meso_d)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let free_a = micro_d.free_start.map(|f| f.0);
    let mut g = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    g.set_speed(LENS_MAX_SPEED);
    let idm = *g.lens().micro().idm();
    let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
    let n = meso.graph().link_count();
    if g.lens().micro().graph().link_count() != n {
        return Err("the tiers' graphs differ".into());
    }
    let gr = meso.graph().clone();
    // A gate lies at the city's edge, beyond every junction of the grid; 0 a link from a gate, 1
    // between signals, 2 to a gate.
    let edge = |j| {
        let p = gr.junction(j).position;
        p[0].min(p[1]) < city.grid.edge - 1e-6
            || p[0].max(p[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let kinds: Vec<usize> = (0..n)
        .map(|l| {
            let link = gr.link(LinkId(l));
            if edge(link.from) {
                0
            } else if edge(link.to) {
                2
            } else {
                1
            }
        })
        .collect();
    let cells: Vec<f64> = (0..n).map(|l| meso.cell_length(LinkId(l))).collect();
    // Each link's movements: where they go, whether a left turn, their line.
    let moves: Vec<Vec<(LinkId, usize, Option<StopLine>)>> =
        (0..n).map(|l| meso.movements(LinkId(l)).iter().map(|mv| (mv.to, left(&gr, LinkId(l), mv.to), mv.signal)).collect()).collect();
    let cycle = moves.iter().flatten().find_map(|m| m.2.map(|s| s.cycle)).ok_or("no signal")?;
    let bins = (cycle / BIN).ceil() as usize;
    // [tier][kind][left][bin]: vehicle-seconds in the line's cell, and upstream of it.
    let mut held = vec![vec![vec![vec![0.0; bins]; 2]; 2]; 2];
    let mut up = held.clone();
    let mut sent = held.clone();
    let mut first = vec![vec![vec![vec![0.0; FIRST]; 2]; 2]; 2];
    // Each micro vehicle's link the step before, and the kind, way and bin it was bound for.
    let mut was: HashMap<u64, (LinkId, Option<Bound>)> = HashMap::new();
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t {
            let before = g.lens().time();
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let dt = g.lens().time() - before;
            let m = g.lens().micro();
            let now = m.time();
            let mut seen = HashMap::new();
            for v in m.vehicles() {
                let l = m.graph().lane(v.lane).link;
                if let Some(&(before, Some((k, lt, b, u)))) = was.get(&v.id) {
                    if before != l {
                        sent[0][k][lt][b] += 1.0;
                        if (u as usize) < FIRST {
                            first[0][k][lt][u as usize] += 1.0;
                        }
                    }
                }
                seen.insert(v.id, (l, None));
                let k = kinds[l.0];
                if k == 2 {
                    continue;
                }
                let next = match v.route() {
                    Route::Path(path) => path.get(v.leg() + 1).map(|&n| m.graph().lane(n).link),
                    _ => None,
                };
                let Some(&(_, lt, Some(line))) = next.and_then(|to| moves[l.0].iter().find(|mv| mv.0 == to)) else {
                    continue;
                };
                let b = ((into_green(&line, now) / BIN) as usize).min(bins - 1);
                seen.insert(v.id, (l, Some((k, lt, b, into_green(&line, now)))));
                let length = m.graph().link(l).length;
                if v.s >= length - cells[l.0] {
                    held[0][k][lt][b] += dt;
                } else {
                    up[0][k][lt][b] += dt;
                }
            }
            was = seen;
        }
        while meso.time() + 1e-9 < t {
            let at = meso.time();
            let before = meso.log().movement_sent.clone();
            meso.step();
            for l in 0..n {
                let k = kinds[l];
                if k == 2 {
                    continue;
                }
                let link = LinkId(l);
                let last = (gr.link(link).length / cells[l]).round() as usize - 1;
                for (i, &(_, lt, line)) in moves[l].iter().enumerate() {
                    let Some(line) = line else { continue };
                    let b = ((into_green(&line, at) / BIN) as usize).min(bins - 1);
                    held[1][k][lt][b] += meso.cell_vehicles(link, last)[i] * meso.dt();
                    let ahead: f64 = (0..last).map(|c| meso.cell_vehicles(link, c)[i]).sum();
                    let share = meso.turns(link).get(i).copied().unwrap_or(0.0);
                    up[1][k][lt][b] += (ahead + meso.starting(link) * share) * meso.dt();
                    let out = meso.log().movement_sent[l][i] - before[l].get(i).copied().unwrap_or(0.0);
                    sent[1][k][lt][b] += out;
                    let u = into_green(&line, at) as usize;
                    if u < FIRST {
                        first[1][k][lt][u] += out;
                    }
                }
            }
        }
    }
    let (micro_in, meso_in) = (g.lens().entered(), meso.log().entered);
    println!("{minutes} min, cycle {cycle:.0} s, entered: micro {micro_in:.1}, meso {meso_in:.1}");
    for (lt, way) in ["through or right", "left"].iter().enumerate() {
        let mut greens: Vec<(i64, i64)> = moves
            .iter()
            .flatten()
            .filter(|m| m.1 == lt)
            .filter_map(|m| m.2)
            .map(|s| (((s.green_end - s.green_start).rem_euclid(s.cycle) * 10.0).round() as i64, (s.amber * 10.0).round() as i64))
            .collect();
        greens.sort();
        greens.dedup();
        let gs: Vec<String> =
            greens.iter().map(|&(g, a)| format!("green {:.1} s, amber {:.1} s", g as f64 / 10.0, a as f64 / 10.0)).collect();
        println!("  {way}: {}", gs.join("; "));
    }
    for (k, name) in ["from a gate to a signal", "between signals"].iter().enumerate() {
        for (lt, way) in ["through or right", "left"].iter().enumerate() {
            for (tier, who, entered) in [(0, "micro", micro_in), (1, "meso", meso_in)] {
                let h: Vec<String> = held[tier][k][lt].iter().map(|x| format!("{:.2}", x / entered)).collect();
                println!(
                    "{name}, {way}, {who}: in the line's cell {:.3} s a vehicle, by 5 s from green {}",
                    held[tier][k][lt].iter().sum::<f64>() / entered,
                    h.join(" ")
                );
                let u: Vec<String> = up[tier][k][lt].iter().map(|x| format!("{:.2}", x / entered)).collect();
                println!(
                    "{name}, {way}, {who}: upstream of it {:.3} s a vehicle, by 5 s from green {}",
                    up[tier][k][lt].iter().sum::<f64>() / entered,
                    u.join(" ")
                );
                let s: Vec<String> = sent[tier][k][lt].iter().map(|x| format!("{x:.0}")).collect();
                let n = sent[tier][k][lt].iter().sum::<f64>();
                println!(
                    "{name}, {way}, {who}: sent {n:.0}, {:.2} s on the link for each, by 5 s from green {}",
                    (held[tier][k][lt].iter().sum::<f64>() + up[tier][k][lt].iter().sum::<f64>()) / n,
                    s.join(" ")
                );
            }
        }
    }
    // Lane-greens: each movement's lanes for each green its line began in the run.
    let end = minutes * 60.0;
    let mut lane_greens = vec![vec![0.0; 2]; 2];
    for (l, ms) in moves.iter().enumerate() {
        if kinds[l] == 2 {
            continue;
        }
        for (i, &(_, lt, line)) in ms.iter().enumerate() {
            if let Some(s) = line {
                let start = (s.offset + s.green_start).rem_euclid(s.cycle);
                lane_greens[kinds[l]][lt] += meso.movements(LinkId(l))[i].lanes as f64 * ((end - start) / s.cycle).ceil();
            }
        }
    }
    let crossed = released_queue(&idm, free_a.unwrap_or(idm.a), 60, MICRO_STEP);
    let released: Vec<String> =
        (0..FIRST).map(|u| format!("{:.2}", crossed.iter().filter(|&&c| c >= u as f64 && c < u as f64 + 1.0).count())).collect();
    println!(
        "capacity {:.3} a lane a second; a released queue sends, by 1 s from its moving off: {}",
        meso.flow_density().capacity(),
        released.join(" ")
    );
    for (k, name) in ["from a gate to a signal", "between signals"].iter().enumerate() {
        for (lt, way) in ["through or right", "left"].iter().enumerate() {
            for (tier, who) in [(0, "micro"), (1, "meso")] {
                let r: Vec<String> = first[tier][k][lt].iter().map(|x| format!("{:.2}", x / lane_greens[k][lt])).collect();
                println!(
                    "{name}, {way}, {who}: sent a lane a green, by 1 s from green, over {:.0} lane-greens: {}",
                    lane_greens[k][lt],
                    r.join(" ")
                );
            }
        }
    }
    Ok(())
}

/// Whether a vehicle going from `from` onto `to` turns left, by their directions on the plan.
fn left(g: &sim_core::network::LaneGraph, from: LinkId, to: LinkId) -> usize {
    let d = |l: LinkId| {
        let link = g.link(l);
        let (a, b) = (g.junction(link.from).position, g.junction(link.to).position);
        [b[0] - a[0], b[1] - a[1]]
    };
    let (a, b) = (d(from), d(to));
    (a[0] * b[1] - a[1] * b[0] > 1e-9) as usize
}
