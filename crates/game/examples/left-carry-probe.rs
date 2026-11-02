//! What each tier's left-turners carry from one part of their own line's cycle to the next, on a
//! link from a gate to a signal or between signals, over route seeds, in the starter city from
//! empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens
//! route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it
//! has in use, stepped as the link probe steps them. A left turn's parts are as the left-when probe
//! has them: the arrow while its own line is green and no line of the movements it gives way to, by
//! meso's, is green or amber; permissive while its own line is green and one of them is; amber
//! while its own line is amber; and red while it is red. As each part begins, micro's vehicles on
//! the link bound for the link the left turn goes to, as its route has it, are counted, all of them
//! and those standing, below 0.1 m/s as the residual-queue probe has it, on the lens's step the
//! part begins; and meso's vehicles of the left movement on the link and in its last cell as meso
//! steps into it. Over each part each tier counts its left-turners sent on, micro's as they cross
//! on to the link they go to and meso's from its log; micro also counts its left-bound vehicles
//! coming on to the link, its left-bound vehicles leaving it on to another, missing the turn, and
//! of those it sends in the arrow, those on the link as the arrow began. It prints, for each seed
//! and on the mean over them, by the kind of link and the part, each tier's left-bound vehicles as
//! the part begins and its left-turners sent on in it, each green, and micro's coming on, missing
//! the turn, and in the arrow sent from those on the link as it began. A probe; output is evidence
//! about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-carry-probe -- [minutes] [seeds]

use std::collections::{HashMap, HashSet};

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const PARTS: [&str; 4] = ["arrow", "permissive", "amber", "red"];
const STANDING: f64 = 0.1;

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

fn open(s: &StopLine, t: f64) -> bool {
    s.is_green(t) || s.is_amber(t)
}

/// A left turn watched: its link, index, the link it goes to, its line, kind of link, and the
/// lines of the movements it gives way to.
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    opposed: Vec<StopLine>,
}

impl Left {
    /// The part of its line's cycle at `t`, as [`PARTS`] numbers them.
    fn part(&self, t: f64) -> usize {
        if self.line.is_green(t) {
            usize::from(self.opposed.iter().any(|o| open(o, t)))
        } else if self.line.is_amber(t) {
            2
        } else {
            3
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Row {
    greens: f64,
    micro_starts: [f64; 4],
    meso_starts: [f64; 4],
    micro_at: [f64; 4],
    micro_standing: [f64; 4],
    meso_at: [f64; 4],
    meso_last: [f64; 4],
    micro_sent: [f64; 4],
    meso_sent: [f64; 4],
    came: [f64; 4],
    missed: [f64; 4],
    arrow_from_held: f64,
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
                let (Some(line), Some(y)) = (mv.signal, mv.yields.as_ref()) else { continue };
                if turn(&gr, LinkId(l), mv.to) != 0 {
                    continue;
                }
                let opposed =
                    y.to.iter().filter_map(|&(a, b)| meso.movements(a).iter().find(|o| o.to == b).and_then(|o| o.signal)).collect();
                lefts.push(Left { link: l, mi, to: mv.to, line, kind: usize::from(!edge(link.from)), opposed });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        let mut was_open = vec![false; lefts.len()];
        // Each left turn's part as micro and meso last stepped, none before the first step.
        let mut micro_part = vec![None; lefts.len()];
        let mut meso_part = vec![None; lefts.len()];
        // Micro's left-bound vehicles on each left turn's link as its arrow began.
        let mut held: Vec<HashSet<u64>> = vec![HashSet::new(); lefts.len()];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let mut meso_was = vec![0.0; lefts.len()];
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let part: Vec<usize> = lefts.iter().map(|x| x.part(now)).collect();
                for (w, x) in lefts.iter().enumerate() {
                    let o = open(&x.line, now);
                    if o && !was_open[w] {
                        rows[x.kind].greens += 1.0;
                    }
                    was_open[w] = o;
                }
                let mut now_on = HashMap::new();
                // Left-bound vehicles on each left turn's link this step: ids, and those standing.
                let mut bound: Vec<(Vec<u64>, usize)> = vec![(Vec::new(), 0); lefts.len()];
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let next = match v.route() {
                        Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                        Route::Follow => None,
                    };
                    let arrived = match was.get(&v.id) {
                        Some(&(from, planned)) if from != l => {
                            if let Some(&w) = planned.and_then(|planned| by_pair.get(&(from.0, planned.0))) {
                                let r = &mut rows[lefts[w].kind];
                                if Some(l) == planned {
                                    r.micro_sent[part[w]] += 1.0;
                                    if part[w] == 0 && held[w].contains(&v.id) {
                                        r.arrow_from_held += 1.0;
                                    }
                                } else {
                                    r.missed[part[w]] += 1.0;
                                }
                            }
                            true
                        }
                        None => true,
                        _ => false,
                    };
                    if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                        if arrived {
                            rows[lefts[w].kind].came[part[w]] += 1.0;
                        }
                        bound[w].0.push(v.id);
                        bound[w].1 += usize::from(v.v < STANDING);
                    }
                    now_on.insert(v.id, (l, next));
                }
                for (w, x) in lefts.iter().enumerate() {
                    if micro_part[w].is_some_and(|k| k != part[w]) {
                        let (r, k) = (&mut rows[x.kind], part[w]);
                        r.micro_starts[k] += 1.0;
                        r.micro_at[k] += bound[w].0.len() as f64;
                        r.micro_standing[k] += bound[w].1 as f64;
                        if k == 0 {
                            held[w] = bound[w].0.iter().copied().collect();
                        }
                    }
                    micro_part[w] = Some(part[w]);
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
            meso.step();
            let now = meso.time();
            for (w, x) in lefts.iter().enumerate() {
                let sent = meso.log().movement_sent[x.link][x.mi];
                let k = x.part(now);
                let r = &mut rows[x.kind];
                r.meso_sent[k] += sent - meso_was[w];
                meso_was[w] = sent;
                if meso_part[w].is_some_and(|j| j != k) {
                    let link = LinkId(x.link);
                    let cells = meso.densities(link).len();
                    r.meso_starts[k] += 1.0;
                    r.meso_at[k] += meso.movement_vehicles(link)[x.mi];
                    r.meso_last[k] += meso.cell_vehicles(link, cells - 1)[x.mi];
                }
                meso_part[w] = Some(k);
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let gs = x.greens.max(1.0);
            println!(
                "    {kn}: {:.0} greens; micro's left-turners sent on in the arrow from those on the link as it began {:.3}",
                x.greens,
                x.arrow_from_held / gs
            );
            for (i, pn) in PARTS.iter().enumerate() {
                let (ms, ns) = (x.micro_starts[i].max(1.0), x.meso_starts[i].max(1.0));
                println!(
                    "      {pn}: begins {:.3} times in micro and {:.3} in meso; as it begins micro {:.3}, {:.3} standing, meso {:.3}, {:.3} in its last cell; sent on micro {:.3}, meso {:.3}; micro's coming on {:.3}, missing the turn {:.3}",
                    x.micro_starts[i] / gs,
                    x.meso_starts[i] / gs,
                    x.micro_at[i] / ms,
                    x.micro_standing[i] / ms,
                    x.meso_at[i] / ns,
                    x.meso_last[i] / ns,
                    x.micro_sent[i] / gs,
                    x.meso_sent[i] / gs,
                    x.came[i] / gs,
                    x.missed[i] / gs
                );
            }
        }
    };
    println!("{minutes} min; each green, each tier's left-bound vehicles as each part of their own line's cycle begins and its left-turners sent on in it:");
    let r = runs.len() as f64;
    let mut mean = [Row::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            let (a, b) = (&mut mean[k], run[k]);
            a.greens += b.greens / r;
            a.arrow_from_held += b.arrow_from_held / r;
            for i in 0..4 {
                a.micro_starts[i] += b.micro_starts[i] / r;
                a.meso_starts[i] += b.meso_starts[i] / r;
                a.micro_at[i] += b.micro_at[i] / r;
                a.micro_standing[i] += b.micro_standing[i] / r;
                a.meso_at[i] += b.meso_at[i] / r;
                a.meso_last[i] += b.meso_last[i] / r;
                a.micro_sent[i] += b.micro_sent[i] / r;
                a.meso_sent[i] += b.meso_sent[i] / r;
                a.came[i] += b.came[i] / r;
                a.missed[i] += b.missed[i] / r;
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
