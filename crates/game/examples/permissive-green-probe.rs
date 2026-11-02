//! Through each left turn's green, by the seconds since its arrow began, what each tier's left turn
//! faces and sends, on a link from a gate to a signal or between signals, over route seeds, in the
//! starter city as the level has it, from empty at the busiest hour over `minutes` of game time
//! (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and
//! meso alone held for the crossings it has in use, stepped as the link probe steps them. A left
//! turn is a movement with a signal from a link whose end is not at the city's edge on to the link
//! to its left that gives way, by meso's; its arrow begins each time its line's green begins, and
//! the seconds since are read off its line's cycle and put in bins of 3 s up to 45 and one beyond.
//! In each bin each tier counts the vehicles of the movements the left turn gives way to sent on,
//! micro's as they cross on to the link they go to and meso's from its log, put by the seconds
//! since at the start of meso's step, and its own left-turners sent on, as the protected-only probe
//! counts them; and, held over time, its left-turners waiting, micro's the vehicles on the link
//! bound for the link the left turn goes to and meso's the left movement's vehicles on the link,
//! and the share of the time the crossing over the start of that link is in use, as micro's walkers
//! set it, sampled at each meso step. The capacity meso's gap acceptance for the movement gives a
//! stream is taken at each tier's mean oncoming flow in the bin, times the movement's lanes and the
//! bin's seconds. It prints the cycle, the arrow, amber and all-red, meso's step and the gap
//! acceptance, and, for each seed and on the mean over them, by the kind of link, each bin's
//! oncoming vehicles, the capacity at them and left-turners sent on, each tier's, a cycle for each
//! left turn, the mean left-turners waiting, each tier's, and the share of the time the crossing is
//! in use. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example permissive-green-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};
use sim_core::yielding::GapAcceptance;

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const BIN: f64 = 3.0;
const BINS: usize = 16;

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

/// The bin of seconds since the arrow began that `x` falls in.
fn bin(x: f64) -> usize {
    ((x / BIN).floor() as usize).min(BINS - 1)
}

/// The seconds of a cycle in bin `b`.
fn width(b: usize, cycle: f64) -> f64 {
    if b + 1 < BINS {
        BIN
    } else {
        cycle - BIN * (BINS - 1) as f64
    }
}

/// A left turn watched: its link, index, the link it goes to, its line, its lanes, its gap
/// acceptance, the movements it gives way to, by link and index, and its kind of link.
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    line: StopLine,
    lanes: f64,
    gap: GapAcceptance,
    opposed: Vec<(usize, usize)>,
    kind: usize,
}

/// By tier and bin: oncoming vehicles sent on, left-turners sent on, left-turner seconds
/// waiting, and the capacity at the mean oncoming flow; and by bin, seconds sampled and seconds
/// with the crossing in use.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    oncoming: [[f64; BINS]; 2],
    sent: [[f64; BINS]; 2],
    waiting: [[f64; BINS]; 2],
    capacity: [[f64; BINS]; 2],
    sampled: [f64; BINS],
    walked: [f64; BINS],
}

/// Adds `b`, scaled by `f`, to `a`.
fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    for i in 0..BINS {
        for t in 0..2 {
            a.oncoming[t][i] += b.oncoming[t][i] * f;
            a.sent[t][i] += b.sent[t][i] * f;
            a.waiting[t][i] += b.waiting[t][i] * f;
            a.capacity[t][i] += b.capacity[t][i] * f;
        }
        a.sampled[i] += b.sampled[i] * f;
        a.walked[i] += b.walked[i] * f;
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
    let (mut meso_dt, mut gap) = (0.0, None);
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&level, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut meso = meso_city(&level, &meso_d, &macro_d, peak);
        meso_dt = meso.dt();
        let gr = meso.graph().clone();
        let n = gr.link_count();
        let edge = |j| {
            let q = gr.junction(j).position;
            q[0].min(q[1]) < level.grid.edge - 1e-6
                || q[0].max(q[1]) > level.grid.edge + (level.grid.columns.max(level.grid.rows) - 1) as f64 * level.grid.block + 1e-6
        };
        let mut lefts = Vec::new();
        for l in 0..n {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                continue;
            }
            for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                let (Some(line), Some(y)) = (mv.signal, &mv.yields) else { continue };
                if turn(&gr, LinkId(l), mv.to) != 0 {
                    continue;
                }
                let opposed =
                    y.to.iter().filter_map(|&(o, to)| meso.movements(o).iter().position(|m| m.to == to).map(|om| (o.0, om))).collect();
                gap = Some(y.gap);
                lefts.push(Left {
                    link: l,
                    mi,
                    to: mv.to,
                    line,
                    lanes: mv.lanes as f64,
                    gap: y.gap,
                    opposed,
                    kind: usize::from(!edge(link.from)),
                });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut opposing: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (w, x) in lefts.iter().enumerate() {
            for &(o, om) in &x.opposed {
                opposing.entry((o, meso.movements(LinkId(o))[om].to.0)).or_default().push(w);
            }
        }
        let mut rows = [Row::default(); 2];
        for x in &lefts {
            rows[x.kind].lefts += 1.0;
        }
        // Each left turn's oncoming vehicles by tier and bin, for the capacity at their flow.
        let mut each = vec![[[0.0; BINS]; 2]; lefts.len()];
        let mut meso_was: Vec<(f64, Vec<f64>)> = lefts.iter().map(|x| (0.0, x.opposed.iter().map(|_| 0.0).collect())).collect();
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        let mut micro_then = 0.0;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let step = now - micro_then;
                micro_then = now;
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
                            for &w in opposing.get(&(from.0, planned.0)).into_iter().flatten() {
                                let b = bin(since(&lefts[w].line, now));
                                rows[lefts[w].kind].oncoming[0][b] += 1.0;
                                each[w][0][b] += 1.0;
                            }
                        }
                    }
                    if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                        bound[w] += 1.0;
                    }
                    now_on.insert(v.id, (l, next));
                }
                for (w, x) in lefts.iter().enumerate() {
                    rows[x.kind].waiting[0][bin(since(&x.line, now))] += bound[w] * step;
                }
                was = now_on;
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            for x in &lefts {
                let b = bin(since(&x.line, meso.time()));
                rows[x.kind].sampled[b] += meso_dt;
                if m.crossing_walked(x.to, false) {
                    rows[x.kind].walked[b] += meso_dt;
                }
            }
            meso.step();
            let now = meso.time();
            for (w, x) in lefts.iter().enumerate() {
                let b = bin(since(&x.line, now - meso_dt));
                let sent = meso.log().movement_sent[x.link][x.mi];
                rows[x.kind].sent[1][b] += sent - meso_was[w].0;
                meso_was[w].0 = sent;
                for (k, &(o, om)) in x.opposed.iter().enumerate() {
                    let sent = meso.log().movement_sent[o][om];
                    rows[x.kind].oncoming[1][b] += sent - meso_was[w].1[k];
                    each[w][1][b] += sent - meso_was[w].1[k];
                    meso_was[w].1[k] = sent;
                }
                rows[x.kind].waiting[1][bin(since(&x.line, now))] += meso.movement_vehicles(LinkId(x.link))[x.mi] * meso_dt;
            }
        }
        for (w, x) in lefts.iter().enumerate() {
            for t in 0..2 {
                for b in 0..BINS {
                    let secs = width(b, x.line.cycle) * cycles;
                    rows[x.kind].capacity[t][b] += x.lanes * x.gap.capacity(each[w][t][b] / secs) * secs;
                }
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let per = (x.lefts * cycles).max(1e-9);
            println!("    {kn}: {:.0} left turns; each a cycle, by seconds since the arrow began:", x.lefts);
            let row = |name: &str, f: &dyn Fn(usize) -> f64| {
                let by: Vec<String> = (0..BINS).map(|b| format!("{:.3}", f(b))).collect();
                println!("      {name}: {}", by.join(" "));
            };
            for (t, tn) in ["micro", "meso"].iter().enumerate() {
                row(&format!("{tn} oncoming"), &|b| x.oncoming[t][b] / per);
                row(&format!("{tn} capacity at that"), &|b| x.capacity[t][b] / per);
                row(&format!("{tn} sent on"), &|b| x.sent[t][b] / per);
                row(&format!("{tn} waiting"), &|b| x.waiting[t][b] / (x.lefts * cycles * width(b, s.cycle)).max(1e-9));
            }
            row("crossing in use", &|b| x.walked[b] / x.sampled[b].max(1e-9));
        }
    };
    let gap = gap.ok_or("no left turn gives way")?;
    println!(
        "{minutes} min; cycle {:.0} s, left arrow {:.0} s, amber {:.0} s, all-red {:.0} s; meso's step {:.2} s; critical gap {:.2} s, turn headway {:.2} s; bins of {BIN:.0} s from 0 to {:.0} and beyond:",
        s.cycle,
        s.left_arrow,
        s.amber,
        s.all_red,
        meso_dt,
        gap.critical_gap,
        gap.turn_headway,
        BIN * (BINS - 1) as f64
    );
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
    Ok(())
}
