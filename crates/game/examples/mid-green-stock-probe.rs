//! Where each tier's left-turners are through the permissive green, by the seconds since the arrow
//! began, on a link from a gate to a signal or between signals, over route seeds, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): for each of
//! `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the
//! crossings it has in use, stepped as the link probe steps them. A left turn is a movement with a
//! signal from a link whose end is not at the city's edge on to the link to its left; its arrow
//! begins each time its line's green begins, and the seconds since are read off its line's cycle,
//! put in 3 s bins from 12 to 39 s. Each micro step, each vehicle on the link bound for the link
//! the left turn goes to, as its route has it, is named by the first of: on a lane that does not
//! lead on to it; named by micro's log as held for walkers; named by it as waiting to give way;
//! moving, at or above 0.1 m/s, within 20 m of its lane's end or farther; or standing behind a
//! vehicle bound elsewhere, behind one bound for the left turn, or with none ahead on its lane.
//! Micro's sends are counted as its left-turners cross on to the link they go to, and its crossings
//! of the left turn, the one over its link's end and the one over the start of the link it goes to,
//! are read in use or free each step. Meso's left movement's vehicles on the link and in its last
//! cell are read as it steps, its sends from its log, both put by the seconds since at the start of
//! the step, as meso reads its lines then. It prints, for each seed and on the mean over them, by
//! the kind of link and bin, a left turn's sends a cycle in each tier, the share of the bin a
//! crossing of it is in use on micro, micro's left-bound vehicles on the link on the mean by what
//! they were doing, and meso's on the link and in its last cell. A probe; output is evidence about
//! the engine, never about cities.
//!
//!     cargo run --release -p game --example mid-green-stock-probe -- [minutes] [seeds]

use std::collections::{HashMap, HashSet};

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const FIRST: f64 = 12.0;
const BIN: f64 = 3.0;
const BINS: usize = 9;
const STOOD: f64 = 0.1;
const NEAR: f64 = 20.0;
const DOING: [&str; 8] = [
    "on a lane not leading on",
    "held for walkers",
    "giving way",
    "moving within 20 m",
    "moving farther",
    "standing behind one bound elsewhere",
    "standing behind one bound for it",
    "standing with none ahead",
];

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

/// The bin `x` seconds since the arrow began falls in, if any.
fn bin(x: f64) -> Option<usize> {
    let b = ((x - FIRST) / BIN).floor();
    (b >= 0.0 && (b as usize) < BINS).then_some(b as usize)
}

/// What a micro vehicle bound for `to` was doing, by the first of `DOING` it fits.
fn doing(m: &MicroSim, v: &Vehicle, to: LinkId, held: &HashSet<u64>, giving: &HashSet<u64>) -> usize {
    let g = m.graph();
    if !g.successors(v.lane).iter().any(|&x| g.lane(x).link == to) {
        0
    } else if held.contains(&v.id) {
        1
    } else if giving.contains(&v.id) {
        2
    } else if v.v >= STOOD {
        if g.lane_length(v.lane) - v.s <= NEAR {
            3
        } else {
            4
        }
    } else {
        let ahead = m.vehicles().iter().filter(|x| x.lane == v.lane && x.s > v.s).min_by(|a, b| a.s.total_cmp(&b.s));
        match ahead {
            Some(a) if next_link(g, a) == Some(to) => 6,
            Some(_) => 5,
            None => 7,
        }
    }
}

/// A left turn watched: its link, index, the link it goes to, its line and kind of link.
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
}

/// By bin: seconds watched in each tier, sends, micro's seconds with a crossing in use and its
/// vehicle-seconds by what they were doing, and meso's on the link and in its last cell.
#[derive(Default, Clone, Copy)]
struct Bin {
    micro_seconds: f64,
    meso_seconds: f64,
    micro_sent: f64,
    meso_sent: f64,
    in_use: f64,
    doing: [f64; 8],
    meso_on: f64,
    meso_last: f64,
}

#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    bins: [Bin; BINS],
}

/// Adds `b`, scaled by `f`, to `a`.
fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    for (s, t) in a.bins.iter_mut().zip(b.bins) {
        s.micro_seconds += t.micro_seconds * f;
        s.meso_seconds += t.meso_seconds * f;
        s.micro_sent += t.micro_sent * f;
        s.meso_sent += t.meso_sent * f;
        s.in_use += t.in_use * f;
        for (x, y) in s.doing.iter_mut().zip(t.doing) {
            *x += y * f;
        }
        s.meso_on += t.meso_on * f;
        s.meso_last += t.meso_last * f;
    }
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(6), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let p = PedestrianDefaults::load(&root)?;
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    let s = &city.signals;
    let cycles = minutes * 60.0 / s.cycle;
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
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
        let mut meso_was = vec![0.0; lefts.len()];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let at: Vec<Option<usize>> = lefts.iter().map(|x| bin(since(&x.line, now))).collect();
                for (w, x) in lefts.iter().enumerate() {
                    if let Some(b) = at[w] {
                        let c = &mut rows[x.kind].bins[b];
                        c.micro_seconds += MICRO_STEP;
                        if m.crossing_walked(LinkId(x.link), true) || m.crossing_walked(x.to, false) {
                            c.in_use += MICRO_STEP;
                        }
                    }
                }
                let held: HashSet<u64> = m.held_for_walkers().iter().copied().collect();
                let giving: HashSet<u64> = m.giving_way().iter().map(|&(id, _)| id).collect();
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let next = next_link(&gr, v);
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && planned == l {
                            if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                                if let Some(b) = at[w] {
                                    rows[lefts[w].kind].bins[b].micro_sent += 1.0;
                                }
                            }
                        }
                    }
                    if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                        if let Some(b) = at[w] {
                            let x = &lefts[w];
                            rows[x.kind].bins[b].doing[doing(m, v, x.to, &held, &giving)] += MICRO_STEP;
                        }
                    }
                    now_on.insert(v.id, (l, next));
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
            let start = meso.time();
            meso.step();
            let dt = meso.dt();
            for (w, x) in lefts.iter().enumerate() {
                let sent = meso.log().movement_sent[x.link][x.mi];
                let Some(b) = bin(since(&x.line, start)) else {
                    meso_was[w] = sent;
                    continue;
                };
                let link = LinkId(x.link);
                let cells = meso.densities(link).len();
                let c = &mut rows[x.kind].bins[b];
                c.meso_seconds += dt;
                c.meso_sent += sent - meso_was[w];
                c.meso_on += meso.movement_vehicles(link)[x.mi] * dt;
                c.meso_last += meso.cell_vehicles(link, cells - 1)[x.mi] * dt;
                meso_was[w] = sent;
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let per = (x.lefts * cycles).max(1e-9);
            println!("    {kn}: {:.0} left turns", x.lefts);
            for (b, t) in x.bins.iter().enumerate() {
                let (ms, es) = (t.micro_seconds.max(1e-9), t.meso_seconds.max(1e-9));
                let on: f64 = t.doing.iter().sum::<f64>() / ms;
                let by: Vec<String> = DOING.iter().zip(t.doing).map(|(d, v)| format!("{d} {:.3}", v / ms)).collect();
                println!(
                    "      {:.0}-{:.0} s: sent on micro {:.3}, meso {:.3}; a crossing in use on micro {:.3}; micro's left-bound on the link {:.3}: {}; meso's {:.3}, {:.3} in its last cell",
                    FIRST + b as f64 * BIN,
                    FIRST + (b + 1) as f64 * BIN,
                    t.micro_sent / per,
                    t.meso_sent / per,
                    t.in_use / ms,
                    on,
                    by.join(", "),
                    t.meso_on / es,
                    t.meso_last / es
                );
            }
        }
    };
    println!(
        "{minutes} min; cycle {:.0} s, left arrow {:.0} s, amber {:.0} s, all-red {:.0} s; by 3 s since a left turn's arrow began, its sends a cycle and its left-turners on the link on the mean:",
        s.cycle, s.left_arrow, s.amber, s.all_red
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
