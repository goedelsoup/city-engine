//! Where micro's left-turners are that its arrow leaves unsent, on a link from a gate to a signal
//! or between signals, over route seeds, in the starter city from empty at the busiest hour over
//! `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6),
//! the lens with walkers and meso alone held for the crossings it has in use, stepped as the link
//! probe steps them. A left turn's parts are as the left-when probe has them: the arrow while its
//! own line is green and no line of the movements it gives way to, by meso's, is green or amber;
//! permissive while its own line is green and one of them is; amber while its own line is amber;
//! and red while it is red. Micro's vehicles on the link bound for the link the left turn goes to,
//! as its route has it, are read on the lens's step a part begins, and each left turn's cycle is
//! followed from its arrow's start to its red's, only cycles followed through counted. Of those on
//! the link as the arrow begins, the ones sent on in it, missing the turn in it, left on the link
//! bound for it as it ends, and gone from the lens are counted, one crossing on the step the arrow
//! ends counted as going in it. As the arrow ends, those left are each named, as the left-behind
//! probe names them, by their distance from their lane's end, within 20 m, 20 to 60 m, 60 to 100 m,
//! or farther; and by what they were doing: on a lane that does not lead on to it; moving, at or
//! above 0.1 m/s; or standing behind a vehicle bound elsewhere, behind one bound for the left turn,
//! or with none ahead on its lane. Each of them is then followed: sent on in the permissive part or
//! on amber, missing the turn, or still on the link bound for it as the red begins. Micro's
//! vehicles bound for it that came on to the link in the arrow are counted as it ends, as are
//! meso's vehicles of the left movement on the link and in its last cell as meso steps out of the
//! arrow; and the arrow's seconds with either of the left turn's crossings in use on micro, the one
//! over its link's end or over the start of the link it goes to. It prints, for each seed and on
//! the mean over them, by the kind of link, each cycle's vehicles on the link as the arrow began
//! and what became of them in it, the arrow's leftovers by distance and what they were doing, what
//! became of them, those come on in it, meso's, and the arrow's seconds with a crossing in use. A
//! probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example arrow-leftover-probe -- [minutes] [seeds]

use std::collections::{HashMap, HashSet};

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const STOOD: f64 = 0.1;
const BINS: [f64; 3] = [20.0, 60.0, 100.0];
const BIN_NAMES: [&str; 4] = ["within 20 m", "20-60 m", "60-100 m", "farther"];
const DOING: [&str; 5] = [
    "on a lane not leading on",
    "moving",
    "standing behind one bound elsewhere",
    "standing behind one bound for it",
    "standing with none ahead",
];
const FATES: [&str; 4] = ["sent on permissive", "sent on amber", "missing the turn", "still bound as the red begins"];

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

/// The link a micro vehicle goes on to next, if it follows a path.
fn next_link(g: &LaneGraph, v: &Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
        Route::Follow => None,
    }
}

/// A micro vehicle bound for `to`, by distance bin and what it was doing, as the left-behind
/// probe names them.
fn named(m: &MicroSim, v: &Vehicle, to: LinkId) -> (usize, usize) {
    let g = m.graph();
    let gap = g.lane_length(v.lane) - v.s;
    let bin = BINS.iter().position(|&b| gap <= b).unwrap_or(BINS.len());
    let doing = if !g.successors(v.lane).iter().any(|&x| g.lane(x).link == to) {
        0
    } else if v.v >= STOOD {
        1
    } else {
        let ahead = m.vehicles().iter().filter(|x| x.lane == v.lane && x.s > v.s).min_by(|a, b| a.s.total_cmp(&b.s));
        match ahead {
            Some(a) if next_link(g, a) == Some(to) => 3,
            Some(_) => 2,
            None => 4,
        }
    };
    (bin, doing)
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
    /// The part of its line's cycle at `t`: 0 arrow, 1 permissive, 2 amber, 3 red.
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
    arrows: f64,
    at_start: f64,
    sent: f64,
    missed: f64,
    left: [[f64; 5]; 4],
    fate: [f64; 4],
    came_in_arrow: f64,
    meso_arrows: f64,
    meso_left: f64,
    meso_last: f64,
    arrow_seconds: f64,
    walked_seconds: f64,
}

/// One left turn's cycle followed from its arrow's start: micro's left-bound vehicles on the link
/// then, and those of them left as the arrow ended, with what is counted of them until the red
/// begins.
#[derive(Default)]
struct Cycle {
    held: HashSet<u64>,
    ended: bool,
    leftover: HashSet<u64>,
    row: Row,
}

/// Adds `b`, scaled by `f`, to `a`.
fn add(a: &mut Row, b: &Row, f: f64) {
    a.greens += b.greens * f;
    a.arrows += b.arrows * f;
    a.at_start += b.at_start * f;
    a.sent += b.sent * f;
    a.missed += b.missed * f;
    a.came_in_arrow += b.came_in_arrow * f;
    a.meso_arrows += b.meso_arrows * f;
    a.meso_left += b.meso_left * f;
    a.meso_last += b.meso_last * f;
    a.arrow_seconds += b.arrow_seconds * f;
    a.walked_seconds += b.walked_seconds * f;
    for i in 0..4 {
        a.fate[i] += b.fate[i] * f;
        for d in 0..5 {
            a.left[i][d] += b.left[i][d] * f;
        }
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
        let mut micro_part = vec![None; lefts.len()];
        let mut meso_part = vec![None; lefts.len()];
        // Each left turn's cycle as micro follows it, from its arrow's start.
        let mut cycle: Vec<Option<Cycle>> = (0..lefts.len()).map(|_| None).collect();
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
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
                    if let (0, Some(c)) = (part[w], cycle[w].as_mut()) {
                        c.row.arrow_seconds += MICRO_STEP;
                        if m.crossing_walked(LinkId(x.link), true) || m.crossing_walked(x.to, false) {
                            c.row.walked_seconds += MICRO_STEP;
                        }
                    }
                }
                let mut now_on = HashMap::new();
                let mut bound: Vec<Vec<usize>> = vec![Vec::new(); lefts.len()];
                for (i, v) in m.vehicles().iter().enumerate() {
                    let l = gr.lane(v.lane).link;
                    let next = next_link(&gr, v);
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l {
                            if let Some(c) = by_pair.get(&(from.0, planned.0)).and_then(|&w| cycle[w].as_mut().map(|c| (c, part[w]))) {
                                let (c, k) = c;
                                if !c.ended && c.held.contains(&v.id) {
                                    if l == planned {
                                        c.row.sent += 1.0;
                                    } else {
                                        c.row.missed += 1.0;
                                    }
                                } else if c.ended && c.leftover.remove(&v.id) {
                                    c.row.fate[if l != planned { 2 } else { usize::from(k == 2) }] += 1.0;
                                }
                            }
                        }
                    }
                    if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                        bound[w].push(i);
                    }
                    now_on.insert(v.id, (l, next));
                }
                for (w, x) in lefts.iter().enumerate() {
                    if micro_part[w].is_some_and(|k| k != part[w]) {
                        let vs = m.vehicles();
                        match (part[w], cycle[w].as_mut()) {
                            (0, _) => {
                                let held: HashSet<u64> = bound[w].iter().map(|&i| vs[i].id).collect();
                                let row = Row { at_start: held.len() as f64, ..Row::default() };
                                cycle[w] = Some(Cycle { held, row, ..Cycle::default() });
                            }
                            (1, Some(c)) if !c.ended => {
                                c.ended = true;
                                for &i in &bound[w] {
                                    let v = &vs[i];
                                    if c.held.contains(&v.id) {
                                        let (b, d) = named(m, v, x.to);
                                        c.row.left[b][d] += 1.0;
                                        c.leftover.insert(v.id);
                                    } else {
                                        c.row.came_in_arrow += 1.0;
                                    }
                                }
                            }
                            (3, Some(c)) if c.ended => {
                                let on: HashSet<u64> = bound[w].iter().map(|&i| vs[i].id).collect();
                                c.row.fate[3] += c.leftover.iter().filter(|id| on.contains(id)).count() as f64;
                                c.row.arrows = 1.0;
                                add(&mut rows[x.kind], &c.row, 1.0);
                                cycle[w] = None;
                            }
                            _ => {}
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
                let k = x.part(now);
                if meso_part[w] == Some(0) && k != 0 {
                    let link = LinkId(x.link);
                    let cells = meso.densities(link).len();
                    let r = &mut rows[x.kind];
                    r.meso_arrows += 1.0;
                    r.meso_left += meso.movement_vehicles(link)[x.mi];
                    r.meso_last += meso.cell_vehicles(link, cells - 1)[x.mi];
                }
                meso_part[w] = Some(k);
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let a = x.arrows.max(1.0);
            let total: f64 = x.left.iter().flatten().sum();
            println!(
                "    {kn}: {:.0} greens, {:.0} cycles followed; each, micro's left-bound on the link as the arrow began {:.3}, of them sent on in it {:.3}, missing the turn {:.3}, left as it ended {:.3}, gone from the lens {:.3}; come on in it and left {:.3}; meso's left as it ended {:.3}, {:.3} in its last cell; a crossing in use {:.2} s of {:.2}",
                x.greens,
                x.arrows,
                x.at_start / a,
                x.sent / a,
                x.missed / a,
                total / a,
                (x.at_start - x.sent - x.missed - total) / a,
                x.came_in_arrow / a,
                x.meso_left / x.meso_arrows.max(1.0),
                x.meso_last / x.meso_arrows.max(1.0),
                x.walked_seconds / a,
                x.arrow_seconds / a
            );
            for (b, bn) in BIN_NAMES.iter().enumerate() {
                let cells: Vec<String> = DOING.iter().zip(x.left[b]).map(|(dn, v)| format!("{dn} {:.3}", v / a)).collect();
                println!("      {bn}: {}", cells.join(", "));
            }
            let fates: Vec<String> = FATES.iter().zip(x.fate).map(|(f, v)| format!("{f} {:.3}", v / a)).collect();
            println!("      then: {}", fates.join(", "));
        }
    };
    println!("{minutes} min; each cycle followed, micro's left-bound vehicles on the link as its arrow began and left as it ended, by distance and what they were doing, and what became of them:");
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
