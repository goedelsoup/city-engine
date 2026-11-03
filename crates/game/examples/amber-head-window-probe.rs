//! What micro's left-turner at the head of its left turn has to judge by when the amber of its own
//! line comes on, permissive with both crossings free, with micro's yield-on-amber trials off and
//! with yield on amber kept to vehicles that could still stop, on a link from a gate to a signal
//! or between signals, over route seeds, in the starter city from empty at the busiest hour over
//! `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6)
//! and each plan, the lens with walkers, micro alone. Left turns and their states are the
//! left-amber-sends probe's. An amber watched is one that comes on with the left turn in that
//! state; its head is the left-turner nearest the line within meso's last cell, standing below
//! 2 m/s or moving, or none. For a head, its time to judge is the δ + v/(2a) of the stop decision
//! at its speed v as the amber comes on, and its gap is clear if both its yield margins are. It
//! prints, for each seed and on the mean over them, by plan and by the kind of link, the left
//! turns watched, the stop decision's δ and a, the ambers watched a left turn, and for each class
//! of head their share, the head's mean speed and time to judge, the share with its gap clear as
//! the amber comes on, the share whose head goes in that amber, and the left-turners sent in it
//! an amber; and, for comparison, the mean over the left turns of meso's amber used by a queue
//! leaving at the start of a green, which the trials do not touch.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example amber-head-window-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const HEADS: [&str; 3] = ["no head", "head standing", "head moving"];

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

fn open(s: &StopLine, t: f64) -> bool {
    s.is_green(t) || s.is_amber(t)
}

/// A left turn watched: its link, the link it goes to, its line, kind of link, and the
/// lines of the movements it gives way to.
struct Left {
    link: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    opposed: Vec<StopLine>,
}

impl Left {
    /// The state of the left turn at `t`, by `walked(link, at_end)` for its crossings.
    fn state(&self, t: f64, walked: impl Fn(LinkId, bool) -> bool) -> usize {
        if !open(&self.line, t) {
            0
        } else if !self.opposed.iter().any(|o| open(o, t)) {
            1
        } else if walked(LinkId(self.link), true) || walked(self.to, false) {
            2
        } else if self.line.is_amber(t) {
            4
        } else {
            3
        }
    }
}

/// By kind of link: left turns watched, meso's amber a queue leaving uses summed over them,
/// and by class of head the ambers watched, the head's speed and time to judge summed, ambers
/// with its gap clear, ambers it went in, and left-turners sent in them.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    meso_amber: f64,
    ambers: [f64; 3],
    speed: [f64; 3],
    judge: [f64; 3],
    clear: [f64; 3],
    went: [f64; 3],
    sent: [f64; 3],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    a.meso_amber += b.meso_amber * f;
    for c in 0..3 {
        a.ambers[c] += b.ambers[c] * f;
        a.speed[c] += b.speed[c] * f;
        a.judge[c] += b.judge[c] * f;
        a.clear[c] += b.clear[c] * f;
        a.went[c] += b.went[c] * f;
        a.sent[c] += b.sent[c] * f;
    }
}

fn clear_at(m: &MicroSim, v: &Vehicle, dist: f64) -> bool {
    match (m.yield_margins(v.lane, dist, v.v), m.yields_to(v.lane)) {
        (Some((gap, headway)), Some((_, ga))) => gap >= ga.critical_gap && headway >= ga.turn_headway,
        _ => false,
    }
}

/// The plans: both trials off, and yield on amber kept stoppable.
const PLANS: [&str; 2] = ["trials off", "yield on amber, stoppable"];

/// An amber being watched: the class of its head and the head's id, if any.
#[derive(Clone, Copy)]
struct Amber {
    class: usize,
    head: Option<u64>,
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(6), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let stop = meso_d.amber.1;
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let p = PedestrianDefaults::load(&root)?;
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [[Row::default(); 2]; 2];
        for (plan, rows) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_yield_on_amber(plan == 1);
            g.set_yield_on_amber_stoppable(plan == 1);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            let meso = meso_city(&city, &meso_d, &macro_d, peak);
            let gr = meso.graph().clone();
            let n = gr.link_count();
            let edge = |j| {
                let q = gr.junction(j).position;
                q[0].min(q[1]) < city.grid.edge - 1e-6
                    || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
            };
            let mut lefts = Vec::new();
            let mut cells = Vec::new();
            for l in 0..n {
                let link = gr.link(LinkId(l));
                if edge(link.to) {
                    continue;
                }
                for mv in meso.movements(LinkId(l)) {
                    let Some(line) = mv.signal else { continue };
                    if turn(&gr, LinkId(l), mv.to) != 0 {
                        continue;
                    }
                    let opposed = mv.yields.as_ref().map_or(Vec::new(), |y| {
                        y.to.iter().filter_map(|&(a, b)| meso.movements(a).iter().find(|o| o.to == b)?.signal).collect()
                    });
                    let kind = usize::from(!edge(link.from));
                    lefts.push(Left { link: l, to: mv.to, line, kind, opposed });
                    cells.push(meso.cell_length(LinkId(l)));
                }
            }
            let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
            *rows = [Row::default(); 2];
            for x in &lefts {
                rows[x.kind].lefts += 1.0;
                rows[x.kind].meso_amber += meso.leaving_queue_amber(&x.line);
            }
            let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
            let mut amber_was = vec![false; lefts.len()];
            let mut watched: Vec<Option<Amber>> = vec![None; lefts.len()];
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                for (w, x) in lefts.iter().enumerate() {
                    if !x.line.is_amber(now) {
                        watched[w] = None;
                    }
                }
                let mut head: Vec<Option<(f64, &Vehicle)>> = vec![None; lefts.len()];
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let next = next_link(&gr, v);
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && planned == l {
                            if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                                if let Some(a) = watched[w] {
                                    let r = &mut rows[lefts[w].kind];
                                    r.sent[a.class] += 1.0;
                                    if a.head == Some(v.id) {
                                        r.went[a.class] += 1.0;
                                    }
                                }
                            }
                        }
                    }
                    if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                        let dist = gr.lane_length(v.lane) - v.s;
                        if dist < cells[w] && head[w].is_none_or(|(d, _)| dist < d) {
                            head[w] = Some((dist, v));
                        }
                    }
                    now_on.insert(v.id, (l, next));
                }
                was = now_on;
                for (w, x) in lefts.iter().enumerate() {
                    let amber = x.line.is_amber(now);
                    if amber && !amber_was[w] && x.state(now, |l, e| m.crossing_walked(l, e)) == 4 {
                        let r = &mut rows[x.kind];
                        let a = match head[w] {
                            None => Amber { class: 0, head: None },
                            Some((dist, v)) => {
                                let class = if v.v < 2.0 { 1 } else { 2 };
                                r.speed[class] += v.v;
                                r.judge[class] += stop.reaction + v.v / (2.0 * stop.deceleration);
                                if clear_at(m, v, dist) {
                                    r.clear[class] += 1.0;
                                }
                                Amber { class, head: Some(v.id) }
                            }
                        };
                        r.ambers[a.class] += 1.0;
                        watched[w] = Some(a);
                    }
                    amber_was[w] = amber;
                }
            }
        }
        runs.push(by_plan);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let lefts = x.lefts.max(1.0);
            let all: f64 = x.ambers.iter().sum();
            println!(
                "    {kn}: {:.0} left turns, ambers watched a left turn {:.2}, meso's amber used by a queue leaving {:.2} s",
                x.lefts,
                all / lefts,
                x.meso_amber / lefts
            );
            for (c, cn) in HEADS.iter().enumerate() {
                let a = x.ambers[c].max(1e-9);
                println!(
                    "      {cn}: share {:.3}, speed {:.2} m/s, time to judge {:.2} s, gap clear {:.3}, head went {:.3}, sent an amber {:.3}",
                    x.ambers[c] / all.max(1e-9),
                    x.speed[c] / a,
                    x.judge[c] / a,
                    x.clear[c] / a,
                    x.went[c] / a,
                    x.sent[c] / a
                );
            }
        }
    };
    let show_plans = |runs: &[[Row; 2]; 2]| {
        for (plan, pn) in PLANS.iter().enumerate() {
            println!("   {pn}:");
            show(&runs[plan]);
        }
    };
    println!(
        "{minutes} min; micro's left-turner at the head as its own amber comes on, by plan; stop decision δ {:.2} s, a {:.2} m/s²:",
        stop.reaction, stop.deceleration
    );
    let r = runs.len() as f64;
    let mut mean = [[Row::default(); 2]; 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show_plans(run);
        for (m, x) in mean.iter_mut().zip(run) {
            for k in 0..2 {
                add(&mut m[k], &x[k], 1.0 / r);
            }
        }
    }
    println!("  mean:");
    show_plans(&mean);
    Ok(())
}
