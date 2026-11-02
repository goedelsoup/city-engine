//! When each tier's left-turners go, by the part of their own line's cycle, on a link from a gate
//! to a signal or between signals, over route seeds, in the starter city from empty at the busiest
//! hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1
//! (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped
//! as the link probe steps them. A left-turner goes in the arrow while its own line is green and no
//! line of the movements it gives way to, by meso's, is green or amber; permissive while its own
//! line is green and one of them is; on amber while its own line is amber; and on red while it is
//! red. Each tier counts its left-turners sent on in each part, micro's as they cross on to the
//! link they go to and meso's from its log, and the seconds of each part; micro also counts the
//! vehicles that come on to the link bound for the link the left turn goes to, as its route has it,
//! and those of them that leave the link on to another, missing the turn. It prints, for each seed
//! and on the mean over them, by the kind of link, each green's seconds in each part and each
//! tier's left-turners sent on in it, and their sum; and micro's left-bound vehicles coming on and
//! missing the turn, each green. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-when-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const PARTS: [&str; 4] = ["arrow", "permissive", "amber", "red"];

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
    micro_seconds: [f64; 4],
    meso_seconds: [f64; 4],
    micro_sent: [f64; 4],
    meso_sent: [f64; 4],
    came: f64,
    missed: f64,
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
                    rows[x.kind].micro_seconds[part[w]] += MICRO_STEP;
                }
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let next = match v.route() {
                        Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                        Route::Follow => None,
                    };
                    match was.get(&v.id) {
                        Some(&(from, planned)) if from != l => {
                            if let Some(&w) = planned.and_then(|planned| by_pair.get(&(from.0, planned.0))) {
                                if Some(l) == planned {
                                    rows[lefts[w].kind].micro_sent[part[w]] += 1.0;
                                } else {
                                    rows[lefts[w].kind].missed += 1.0;
                                }
                            }
                            if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                                rows[lefts[w].kind].came += 1.0;
                            }
                        }
                        None => {
                            if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                                rows[lefts[w].kind].came += 1.0;
                            }
                        }
                        _ => {}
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
            meso.step();
            let (now, dt) = (meso.time(), meso.dt());
            for (w, x) in lefts.iter().enumerate() {
                let sent = meso.log().movement_sent[x.link][x.mi];
                let k = x.part(now);
                let r = &mut rows[x.kind];
                r.meso_seconds[k] += dt;
                r.meso_sent[k] += sent - meso_was[w];
                meso_was[w] = sent;
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let gs = x.greens.max(1.0);
            println!(
                "    {kn}: {:.0} greens; left-turners sent on micro {:.3}, meso {:.3}; micro's left-bound coming on {:.3}, missing the turn {:.3}",
                x.greens,
                x.micro_sent.iter().sum::<f64>() / gs,
                x.meso_sent.iter().sum::<f64>() / gs,
                x.came / gs,
                x.missed / gs
            );
            for (i, pn) in PARTS.iter().enumerate() {
                println!(
                    "      {pn}: {:.2} s in micro and {:.2} in meso; sent on micro {:.3}, meso {:.3}",
                    x.micro_seconds[i] / gs,
                    x.meso_seconds[i] / gs,
                    x.micro_sent[i] / gs,
                    x.meso_sent[i] / gs
                );
            }
        }
    };
    println!("{minutes} min; each green, the left-turners each tier sends on by the part of their own line's cycle, and micro's left-bound vehicles coming on and missing the turn:");
    let r = runs.len() as f64;
    let mut mean = [Row::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            let (a, b) = (&mut mean[k], run[k]);
            a.greens += b.greens / r;
            a.came += b.came / r;
            a.missed += b.missed / r;
            for i in 0..4 {
                a.micro_seconds[i] += b.micro_seconds[i] / r;
                a.meso_seconds[i] += b.meso_seconds[i] / r;
                a.micro_sent[i] += b.micro_sent[i] / r;
                a.meso_sent[i] += b.meso_sent[i] / r;
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
