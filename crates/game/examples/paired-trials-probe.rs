//! Each tier's left-turners waiting as their arrow begins and sent on by the seconds since it
//! began, with micro's yield-on-amber trial off and on, and beside each lens two mesos, one as
//! the level has it and one with the queue clearing first, so all four pairings of the two trials
//! are watched, on a link from a gate to a signal or between signals, over route seeds, from empty
//! at the busiest hour over `minutes` of game time (default 60): for each plan and each of `seeds`
//! lens route seeds from 1 (default 6), the lens with walkers and both mesos held for the
//! crossings it has in use, each stepped as the link probe steps them, all built from the level,
//! micro's trial set on the lens alone and meso's on the second meso alone. Left turns, arrows,
//! left-turners and their sends are counted as the amber-yield probe counts them, each meso as
//! that probe counts its one. It prints the cycle, the arrow, amber and all-red, and meso's step,
//! and, for each plan, for each seed and on the mean over them, by the kind of link, the left
//! turns watched, each tier's left-turners waiting as an arrow began and sent on a cycle for each
//! left turn, and each tier's sends a cycle for each left turn in each 3 s since the arrow began
//! up to 45 and beyond. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example paired-trials-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::meso::MesoSim;
use sim_core::micro::{Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const PLANS: [&str; 2] = ["micro as the level has it", "micro with yield on amber"];
const TIERS: [&str; 3] = ["micro", "meso", "meso clearing first"];
const BINS: usize = 16;
/// Seconds in a bin.
const BIN: f64 = 3.0;

/// How a vehicle turns from `from` onto `to`, as the link probe numbers them: 0 left, 1 straight
/// on, 2 right.
fn turn(g: &LaneGraph, from: LinkId, to: LinkId) -> usize {
    let dir = |l: LinkId| {
        let (a, b) = (g.junction(g.link(l).from).position, g.junction(g.link(l).to).position);
        [b[0] - a[0], b[1] - a[1]]
    };
    let (d, e) = (dir(from), dir(to));
    let cross = d[0] * e[1] - d[1] * e[0];
    let dot = d[0] * e[0] + d[1] * e[1];
    if cross.abs() < 1e-6 * dot.abs() && dot > 0.0 {
        1
    } else if cross > 0.0 {
        0
    } else {
        2
    }
}

/// The link a micro vehicle goes on to next, if it follows a path.
fn next_link(g: &LaneGraph, v: &Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
        Route::Follow => None,
    }
}

/// Seconds since `line`'s green last began, at `t`.
fn since(line: &StopLine, t: f64) -> f64 {
    (t - line.offset - line.green_start).rem_euclid(line.cycle)
}

/// The bin of 3 s since the arrow began that `x` falls in.
fn bin(x: f64) -> usize {
    ((x / BIN).floor() as usize).min(BINS - 1)
}

/// A left turn watched: its link, index, the link it goes to, its line and kind of link.
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
}

/// By tier: left turns watched, arrows begun, left-turners waiting as they began, and sends by
/// the 3 s since the arrow began.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    arrows: [f64; 3],
    waiting: [f64; 3],
    sent: [[f64; BINS]; 3],
}

/// Adds `b`, scaled by `f`, to `a`.
fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    for t in 0..3 {
        a.arrows[t] += b.arrows[t] * f;
        a.waiting[t] += b.waiting[t] * f;
        for i in 0..BINS {
            a.sent[t][i] += b.sent[t][i] * f;
        }
    }
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(6), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut level = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&level, &macro_d);
    level.demand.starts_at = peak as f64;
    let p = PedestrianDefaults::load(&root)?;
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    let s = &level.signals;
    let cycles = minutes * 60.0 / s.cycle;
    let mut meso_dt = 0.0;
    let mut plans = Vec::new();
    for plan in 0..PLANS.len() {
        let city = level.clone();
        let mut runs = Vec::new();
        for seed in 1..=seeds {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_walkers(&p)?;
            g.set_yield_on_amber(plan == 1);
            g.set_speed(LENS_MAX_SPEED);
            let mut mesos = [meso_city(&city, &meso_d, &macro_d, peak), meso_city(&city, &meso_d, &macro_d, peak)];
            mesos[1].set_queue_clears_first(true);
            let meso = &mesos[0];
            meso_dt = meso.dt();
            let gr = meso.graph().clone();
            let n = gr.link_count();
            let edge = |j| {
                let q = gr.junction(j).position;
                q[0].min(q[1]) < city.grid.edge - 1e-6
                    || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
            };
            let mut lefts = Vec::new();
            for l in 0..n {
                let link = gr.link(LinkId(l));
                if edge(link.to) {
                    continue;
                }
                for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                    let Some(line) = mv.signal else { continue };
                    if turn(&gr, LinkId(l), mv.to) == 0 {
                        lefts.push(Left { link: l, mi, to: mv.to, line, kind: usize::from(!edge(link.from)) });
                    }
                }
            }
            let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
            let mut rows = [Row::default(); 2];
            for x in &lefts {
                rows[x.kind].lefts += 1.0;
            }
            let mut micro_since = vec![f64::INFINITY; lefts.len()];
            let mut meso_since = [vec![f64::INFINITY; lefts.len()], vec![f64::INFINITY; lefts.len()]];
            let mut meso_was = [vec![0.0; lefts.len()], vec![0.0; lefts.len()]];
            let time = |m: &[MesoSim; 2]| m[0].time();
            let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end || time(&mesos) < end {
                if g.lens().time() <= time(&mesos) + 1e-9 && g.lens().time() < end {
                    g.frame(MICRO_STEP / LENS_MAX_SPEED);
                    let m = g.lens().micro();
                    let now = m.time();
                    let mut bound = vec![0.0; lefts.len()];
                    let mut now_on = HashMap::new();
                    for v in m.vehicles() {
                        let l = gr.lane(v.lane).link;
                        let next = next_link(&gr, v);
                        if let Some(&(from, Some(planned))) = was.get(&v.id) {
                            if from != l && planned == l {
                                if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                                    rows[lefts[w].kind].sent[0][bin(since(&lefts[w].line, now))] += 1.0;
                                }
                            }
                        }
                        if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                            bound[w] += 1.0;
                        }
                        now_on.insert(v.id, (l, next));
                    }
                    for (w, x) in lefts.iter().enumerate() {
                        let t = since(&x.line, now);
                        if t < micro_since[w] && micro_since[w].is_finite() {
                            rows[x.kind].arrows[0] += 1.0;
                            rows[x.kind].waiting[0] += bound[w];
                        }
                        micro_since[w] = t;
                    }
                    was = now_on;
                    continue;
                }
                let m = g.lens().micro();
                for (k, meso) in mesos.iter_mut().enumerate() {
                    for l in 0..n {
                        for at_end in [false, true] {
                            meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                        }
                    }
                    meso.step();
                    let now = meso.time();
                    for (w, x) in lefts.iter().enumerate() {
                        let sent = meso.log().movement_sent[x.link][x.mi];
                        rows[x.kind].sent[k + 1][bin(since(&x.line, now - meso_dt))] += sent - meso_was[k][w];
                        meso_was[k][w] = sent;
                        let t = since(&x.line, now);
                        if t < meso_since[k][w] && meso_since[k][w].is_finite() {
                            rows[x.kind].arrows[k + 1] += 1.0;
                            rows[x.kind].waiting[k + 1] += meso.movement_vehicles(LinkId(x.link))[x.mi];
                        }
                        meso_since[k][w] = t;
                    }
                }
            }
            runs.push(rows);
        }
        plans.push(runs);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let per = (x.lefts * cycles).max(1e-9);
            let total = |t: usize| x.sent[t].iter().sum::<f64>() / per;
            println!(
                "    {kn}: {:.0} left turns; each a cycle, waiting as its arrow began micro {:.3}, meso {:.3}, clearing first {:.3}; sent on micro {:.3}, meso {:.3}, clearing first {:.3}",
                x.lefts,
                x.waiting[0] / x.arrows[0].max(1.0),
                x.waiting[1] / x.arrows[1].max(1.0),
                x.waiting[2] / x.arrows[2].max(1.0),
                total(0),
                total(1),
                total(2)
            );
            for (t, tn) in TIERS.iter().enumerate() {
                let by: Vec<String> = x.sent[t].iter().map(|v| format!("{:.3}", v / per)).collect();
                println!("      {tn} sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: {}", by.join(" "));
            }
        }
    };
    println!(
        "{minutes} min; cycle {:.0} s, left arrow {:.0} s, amber {:.0} s, all-red {:.0} s; meso's step {:.2} s; each left turn's left-turners waiting as its arrow began and sent on a cycle:",
        s.cycle, s.left_arrow, s.amber, s.all_red, meso_dt
    );
    for (plan, runs) in plans.iter().enumerate() {
        println!("{}:", PLANS[plan]);
        let r = runs.len() as f64;
        let mut mean = [Row::default(); 2];
        for (i, run) in runs.iter().enumerate() {
            println!("  seed {}:", i + 1);
            show(run);
            for k in 0..2 {
                add(&mut mean[k], &run[k], 1.0 / r);
            }
        }
        println!("  mean:");
        show(&mean);
    }
    Ok(())
}
