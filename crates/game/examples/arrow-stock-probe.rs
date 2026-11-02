//! When micro's left-turners waiting as their arrow begins came on to the link, where they are and
//! whether they are standing, and how each tier sends its left-turners through the arrow, on a link
//! from a gate to a signal or between signals, over route seeds, in the starter city from empty at
//! the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds
//! from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use,
//! stepped as the link probe steps them. A left turn's parts are as the left-when probe has them:
//! the arrow while its own line is green and no line of the movements it gives way to, by meso's,
//! is green or amber; permissive while its own line is green and one of them is; amber while its
//! own line is amber; and red while it is red. Micro's vehicles on the link bound for the link the
//! left turn goes to, as its route has it, are read on the lens's step the arrow begins, and each
//! is named by how long it had been on the link, within 5 s, 5 to 20 s, 20 to 45 s, or longer; by
//! its distance from its lane's end, within 20 m, 20 to 60 m, 60 to 100 m, or farther; and by
//! whether it is standing, below 0.1 m/s. Each is then followed through the arrow: sent on in it,
//! one crossing on the step the arrow ends counted as going in it, or still on the link bound for
//! it as it ends; only arrows followed to their end are counted. Each tier's left-turners sent on
//! in the arrow are also counted by the seconds since it began, within 4 s, 4 to 8 s, 8 to 12 s, or
//! later, micro's as they cross on to the link they go to and meso's from its log; and meso's
//! vehicles of the left movement on the link and in its last cell are read as meso steps into the
//! arrow. It prints, for each seed and on the mean over them, by the kind of link, each arrow's
//! micro vehicles waiting as it began, by how long they had been on the link and by distance and
//! standing, with those of them sent on in it and left as it ended; and each tier's sends in it by
//! the seconds since it began. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example arrow-stock-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const STOOD: f64 = 0.1;
const AGES: [f64; 3] = [5.0, 20.0, 45.0];
const AGE_NAMES: [&str; 4] = ["on within 5 s", "5-20 s", "20-45 s", "longer"];
const BINS: [f64; 3] = [20.0, 60.0, 100.0];
const BIN_NAMES: [&str; 4] = ["within 20 m", "20-60 m", "60-100 m", "farther"];
const TIMES: [f64; 3] = [4.0, 8.0, 12.0];
const TIME_NAMES: [&str; 4] = ["within 4 s", "4-8 s", "8-12 s", "later"];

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

/// The bin `x` falls in, by the upper bounds `bounds`.
fn bin(bounds: &[f64; 3], x: f64) -> usize {
    bounds.iter().position(|&b| x <= b).unwrap_or(bounds.len())
}

/// The link a micro vehicle goes on to next, if it follows a path.
fn next_link(g: &LaneGraph, v: &Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
        Route::Follow => None,
    }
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

/// Micro's vehicles waiting as an arrow began, by how long they had been on the link, distance and
/// standing: all of them, those sent on in it, and those left as it ended.
type Grid = [[[f64; 2]; 4]; 4];

#[derive(Default, Clone, Copy)]
struct Row {
    arrows: f64,
    held: Grid,
    sent: Grid,
    left: Grid,
    micro_sends: [f64; 4],
    meso_arrows: f64,
    meso_at_start: f64,
    meso_last: f64,
    meso_sends: [f64; 4],
}

/// Adds `b`, scaled by `f`, to `a`.
fn add(a: &mut Row, b: &Row, f: f64) {
    a.arrows += b.arrows * f;
    a.meso_arrows += b.meso_arrows * f;
    a.meso_at_start += b.meso_at_start * f;
    a.meso_last += b.meso_last * f;
    for i in 0..4 {
        a.micro_sends[i] += b.micro_sends[i] * f;
        a.meso_sends[i] += b.meso_sends[i] * f;
        for d in 0..4 {
            for s in 0..2 {
                a.held[i][d][s] += b.held[i][d][s] * f;
                a.sent[i][d][s] += b.sent[i][d][s] * f;
                a.left[i][d][s] += b.left[i][d][s] * f;
            }
        }
    }
}

/// One left turn's arrow followed from its start on micro: when it began, the vehicles waiting
/// then by their cell of the grid, and what is counted of it.
struct Arrow {
    start: f64,
    held: HashMap<u64, (usize, usize, usize)>,
    row: Row,
}

/// One left turn's arrow followed from its start on meso.
struct MesoArrow {
    start: f64,
    row: Row,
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
        let mut micro_part = vec![None; lefts.len()];
        let mut meso_part = vec![None; lefts.len()];
        let mut arrow: Vec<Option<Arrow>> = (0..lefts.len()).map(|_| None).collect();
        let mut meso_arrow: Vec<Option<MesoArrow>> = (0..lefts.len()).map(|_| None).collect();
        let mut meso_was = vec![0.0; lefts.len()];
        // Each micro vehicle's link and the link it goes to next, as last read, and when it came on
        // to that link.
        let mut was: HashMap<u64, (LinkId, Option<LinkId>, f64)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let part: Vec<usize> = lefts.iter().map(|x| x.part(now)).collect();
                let mut now_on = HashMap::new();
                let mut bound: Vec<Vec<usize>> = vec![Vec::new(); lefts.len()];
                for (i, v) in m.vehicles().iter().enumerate() {
                    let l = gr.lane(v.lane).link;
                    let next = next_link(&gr, v);
                    let mut since = now;
                    if let Some(&(from, planned, t)) = was.get(&v.id) {
                        if from == l {
                            since = t;
                        } else if let Some(planned) = planned.filter(|&p| p == l) {
                            if let Some(a) = by_pair.get(&(from.0, planned.0)).and_then(|&w| arrow[w].as_mut()) {
                                a.row.micro_sends[bin(&TIMES, now - a.start)] += 1.0;
                                if let Some(&(y, d, s)) = a.held.get(&v.id) {
                                    a.row.sent[y][d][s] += 1.0;
                                }
                            }
                        }
                    }
                    if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                        bound[w].push(i);
                    }
                    now_on.insert(v.id, (l, next, since));
                }
                for (w, x) in lefts.iter().enumerate() {
                    if micro_part[w].is_some_and(|k| k != part[w]) {
                        let vs = m.vehicles();
                        if part[w] == 0 {
                            let mut a = Arrow { start: now, held: HashMap::new(), row: Row { arrows: 1.0, ..Row::default() } };
                            for &i in &bound[w] {
                                let v = &vs[i];
                                let y = bin(&AGES, now - now_on[&v.id].2);
                                let d = bin(&BINS, gr.lane_length(v.lane) - v.s);
                                let s = usize::from(v.v < STOOD);
                                a.row.held[y][d][s] += 1.0;
                                a.held.insert(v.id, (y, d, s));
                            }
                            arrow[w] = Some(a);
                        } else if let Some(mut a) = arrow[w].take() {
                            for &i in &bound[w] {
                                if let Some(&(y, d, s)) = a.held.get(&vs[i].id) {
                                    a.row.left[y][d][s] += 1.0;
                                }
                            }
                            add(&mut rows[x.kind], &a.row, 1.0);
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
                let sent = meso.log().movement_sent[x.link][x.mi];
                if let Some(a) = meso_arrow[w].as_mut() {
                    a.row.meso_sends[bin(&TIMES, now - a.start)] += sent - meso_was[w];
                }
                meso_was[w] = sent;
                if meso_part[w].is_some_and(|j| j != k) {
                    if k == 0 {
                        let link = LinkId(x.link);
                        let cells = meso.densities(link).len();
                        let row = Row {
                            meso_arrows: 1.0,
                            meso_at_start: meso.movement_vehicles(link)[x.mi],
                            meso_last: meso.cell_vehicles(link, cells - 1)[x.mi],
                            ..Row::default()
                        };
                        meso_arrow[w] = Some(MesoArrow { start: now, row });
                    } else if let Some(a) = meso_arrow[w].take() {
                        add(&mut rows[x.kind], &a.row, 1.0);
                    }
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
            let ma = x.meso_arrows.max(1.0);
            let sum = |g: &Grid| g.iter().flatten().flatten().sum::<f64>() / a;
            println!(
                "    {kn}: {:.0} micro arrows, {:.0} meso; each, micro's left-bound waiting as it began {:.3}, of them sent on in it {:.3}, left as it ended {:.3}; meso's {:.3}, {:.3} in its last cell",
                x.arrows,
                x.meso_arrows,
                sum(&x.held),
                sum(&x.sent),
                sum(&x.left),
                x.meso_at_start / ma,
                x.meso_last / ma
            );
            for (y, yn) in AGE_NAMES.iter().enumerate() {
                let f = |g: &Grid| g[y].iter().flatten().sum::<f64>() / a;
                println!("      {yn}: waiting {:.3}, sent {:.3}, left {:.3}", f(&x.held), f(&x.sent), f(&x.left));
            }
            for (d, dn) in BIN_NAMES.iter().enumerate() {
                let cells: Vec<String> = ["moving", "standing"]
                    .iter()
                    .enumerate()
                    .map(|(s, sn)| {
                        let f = |g: &Grid| g.iter().map(|r| r[d][s]).sum::<f64>() / a;
                        format!("{sn} waiting {:.3}, sent {:.3}, left {:.3}", f(&x.held), f(&x.sent), f(&x.left))
                    })
                    .collect();
                println!("      {dn}: {}", cells.join("; "));
            }
            let sends: Vec<String> = TIME_NAMES
                .iter()
                .enumerate()
                .map(|(t, tn)| format!("{tn} micro {:.3}, meso {:.3}", x.micro_sends[t] / a, x.meso_sends[t] / ma))
                .collect();
            println!("      sent on in the arrow: {}", sends.join("; "));
        }
    };
    println!("{minutes} min; each arrow followed, micro's left-bound vehicles waiting as it began, by how long they had been on the link, distance and standing, and each tier's sends in it by the seconds since it began:");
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
