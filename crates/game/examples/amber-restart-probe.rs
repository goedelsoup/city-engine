//! What becomes of micro's left-turner standing at the head of its left turn as the amber of its
//! own line comes on, permissive with both crossings free, with micro's yield-on-amber trials off
//! and with yield on amber kept to vehicles that could still stop, on a link from a gate to a
//! signal or between signals, over route seeds, in the starter city from empty at the busiest
//! hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1
//! (default 6) and each plan, the lens with walkers, micro alone. Left turns, their states, the
//! ambers watched and their heads are the amber-head-window probe's. For each amber whose head
//! stands below 2 m/s as it comes on, it follows that head while it is still the head, until it
//! leaves its link or the all-red after the amber ends: it goes on to its left turn's link in the
//! amber or after it; it starts, reaching 0.5 m/s, and stands again below 0.1 m/s; it starts and
//! is still moving; or it never starts. It prints, for each seed and on the mean over them, by
//! plan and by the kind of link, the left turns watched, the ambers with a standing head a left
//! turn, and the share of those ambers in each class, with, for heads that start and stand again,
//! their mean top speed and the mean seconds since the green's end at which they stood again.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example amber-restart-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const ENDS: [&str; 6] = [
    "goes in the amber",
    "goes after the amber",
    "starts and stands again",
    "starts and is still moving",
    "never starts",
    "gone otherwise",
];

/// The plans: both trials off, and yield on amber kept stoppable.
const PLANS: [&str; 2] = ["trials off", "yield on amber, stoppable"];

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

/// By kind of link: left turns watched, the ambers with a standing head, those ambers by how
/// the head's ends, and for heads that start and stand again their top speed and the seconds
/// since the green's end they stood again summed.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    ambers: f64,
    ends: [f64; 6],
    top: f64,
    stood_at: f64,
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    a.ambers += b.ambers * f;
    a.top += b.top * f;
    a.stood_at += b.stood_at * f;
    for c in 0..6 {
        a.ends[c] += b.ends[c] * f;
    }
}

/// A standing head being followed: its id, its top speed so far, and when it stood again after
/// starting, if it has.
#[derive(Clone, Copy)]
struct Followed {
    id: u64,
    top: f64,
    stood: Option<f64>,
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(6), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let (amber, all_red) = (city.signals.amber, city.signals.all_red);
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
            }
            let mut amber_was = vec![false; lefts.len()];
            let mut followed: Vec<Option<Followed>> = vec![None; lefts.len()];
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let mut head: Vec<Option<(f64, &Vehicle)>> = vec![None; lefts.len()];
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&w) = next_link(&gr, v).and_then(|next| by_pair.get(&(l.0, next.0))) {
                        let dist = gr.lane_length(v.lane) - v.s;
                        if dist < cells[w] && head[w].is_none_or(|(d, _)| dist < d) {
                            head[w] = Some((dist, v));
                        }
                    }
                }
                for (w, x) in lefts.iter().enumerate() {
                    let r = &mut rows[x.kind];
                    let is_amber = x.line.is_amber(now);
                    if is_amber && !amber_was[w] && x.state(now, |l, e| m.crossing_walked(l, e)) == 4 {
                        if let Some((_, v)) = head[w].filter(|(_, v)| v.v < 2.0) {
                            r.ambers += 1.0;
                            followed[w] = Some(Followed { id: v.id, top: v.v, stood: None });
                        }
                    }
                    amber_was[w] = is_amber;
                    let Some(f) = followed[w].as_mut() else { continue };
                    let since = x.line.since_green_end(now);
                    let class = match m.vehicle(f.id) {
                        Some(v) if gr.lane(v.lane).link == x.to => Some(if since < amber { 0 } else { 1 }),
                        Some(v) if gr.lane(v.lane).link == LinkId(x.link) => {
                            f.top = f.top.max(v.v);
                            if f.top >= 0.5 && v.v < 0.1 && f.stood.is_none() {
                                f.stood = Some(since);
                            }
                            (x.line.is_green(now) || since >= amber + all_red).then_some(match f.stood {
                                Some(_) => 2,
                                None if f.top >= 0.5 => 3,
                                None => 4,
                            })
                        }
                        _ => Some(5),
                    };
                    if let Some(c) = class {
                        r.ends[c] += 1.0;
                        if c == 2 {
                            r.top += f.top;
                            r.stood_at += f.stood.unwrap_or(0.0);
                        }
                        followed[w] = None;
                    }
                }
            }
        }
        runs.push(by_plan);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let a = x.ambers.max(1e-9);
            println!("    {kn}: {:.0} left turns, ambers with a standing head a left turn {:.2}", x.lefts, x.ambers / x.lefts.max(1.0));
            for (c, cn) in ENDS.iter().enumerate() {
                println!("      {cn}: {:.3}", x.ends[c] / a);
            }
            let s = x.ends[2].max(1e-9);
            println!(
                "      starts and stands again: top speed {:.2} m/s, stands again {:.2} s after the green's end",
                x.top / s,
                x.stood_at / s
            );
        }
    };
    let show_plans = |runs: &[[Row; 2]; 2]| {
        for (plan, pn) in PLANS.iter().enumerate() {
            println!("   {pn}:");
            show(&runs[plan]);
        }
    };
    println!("{minutes} min; what becomes of micro's left-turn head standing as its own amber comes on, by plan; amber {amber} s, all-red {all_red} s:");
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
