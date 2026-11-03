//! What room micro's left-turner finds on the link it goes to when held at the head of its left
//! turn with its gap clear, in the permissive part of its green with both crossings free, on a link
//! from a gate to a signal or between signals, over route seeds, in the starter city from empty at
//! the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds
//! from 1 (default 6), the lens with walkers. Left turns, their states, a left turn held at its
//! head and what holds its head are the left-head-hold probe's. Where neither its gap nor its
//! headway is short, each step is put by the room at the start of the link the left turn goes to as
//! the step begins: the least distance from that link's start to the rear of a vehicle on it, under
//! 10 m, 10 m to 40 m, or 40 m or more or none on it. It prints, for each seed and on the mean over
//! them, by the kind of link, the seconds a left turn spends so held, the share in each class, its
//! left-turners sent on a minute in each, and the share of each with the head below 2 m/s.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-exit-room-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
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

/// A left turn watched: its link, the link it goes to, its line, kind of link, its cell
/// length, and the lines of the movements it gives way to.
struct Left {
    link: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    cell: f64,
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
        } else {
            3
        }
    }
}

/// What holds a head left-turner: the gap short, the headway short, neither by the room on the
/// link it goes to, or no yield.
const CLASSES: [&str; 6] = [
    "gap short",
    "headway short",
    "neither, room under 10 m",
    "neither, room 10 to 40 m",
    "neither, room 40 m or more",
    "lane does not give way",
];

/// By kind of link: left turns watched, and by class the seconds held, the sends, and the
/// seconds with the head below 2 m/s.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    seconds: [f64; 6],
    sent: [f64; 6],
    slow: [f64; 6],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    for c in 0..6 {
        a.seconds[c] += b.seconds[c] * f;
        a.sent[c] += b.sent[c] * f;
        a.slow[c] += b.slow[c] * f;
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
        let meso = meso_city(&city, &meso_d, &macro_d, peak);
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
            for mv in meso.movements(LinkId(l)) {
                let Some(line) = mv.signal else { continue };
                if turn(&gr, LinkId(l), mv.to) != 0 {
                    continue;
                }
                let opposed = mv.yields.as_ref().map_or(Vec::new(), |y| {
                    y.to.iter().filter_map(|&(a, b)| meso.movements(a).iter().find(|o| o.to == b)?.signal).collect()
                });
                let kind = usize::from(!edge(link.from));
                lefts.push(Left { link: l, to: mv.to, line, kind, cell: meso.cell_length(LinkId(l)), opposed });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        for x in &lefts {
            rows[x.kind].lefts += 1.0;
        }
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        // For each left turn, the class of its head as micro's step began, if held there in the
        // permissive part with both crossings free.
        let mut held: Vec<Option<usize>> = vec![None; lefts.len()];
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let mut head: Vec<Option<(f64, &Vehicle)>> = vec![None; lefts.len()];
            let mut now_on = HashMap::new();
            // The least distance from each link's start to the rear of a vehicle on it.
            let mut room = vec![f64::INFINITY; gr.link_count()];
            for v in m.vehicles() {
                let r = &mut room[gr.lane(v.lane).link.0];
                *r = r.min(v.s - m.vehicle_length());
            }
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                let next = next_link(&gr, v);
                if let Some(&(from, Some(planned))) = was.get(&v.id) {
                    if from != l && planned == l {
                        if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                            if let Some(c) = held[w] {
                                rows[lefts[w].kind].sent[c] += 1.0;
                            }
                        }
                    }
                }
                if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                    let dist = gr.lane_length(v.lane) - v.s;
                    if dist < lefts[w].cell && head[w].is_none_or(|(d, _)| dist < d) {
                        head[w] = Some((dist, v));
                    }
                }
                now_on.insert(v.id, (l, next));
            }
            was = now_on;
            let now = m.time();
            for (w, x) in lefts.iter().enumerate() {
                held[w] = None;
                if x.state(now, |l, e| m.crossing_walked(l, e)) != 3 {
                    continue;
                }
                let Some((dist, v)) = head[w] else { continue };
                let c = match (m.yield_margins(v.lane, dist, v.v), m.yields_to(v.lane)) {
                    (Some((gap, headway)), Some((_, ga))) => {
                        if gap < ga.critical_gap {
                            0
                        } else if headway < ga.turn_headway {
                            1
                        } else {
                            match room[x.to.0] {
                                r if r < 10.0 => 2,
                                r if r < 40.0 => 3,
                                _ => 4,
                            }
                        }
                    }
                    _ => 5,
                };
                held[w] = Some(c);
                let r = &mut rows[x.kind];
                r.seconds[c] += MICRO_STEP;
                if v.v < 2.0 {
                    r.slow[c] += MICRO_STEP;
                }
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let all: f64 = x.seconds.iter().sum();
            println!("    {kn}: {:.0} left turns; seconds a left turn held at its head {:.1}", x.lefts, all / x.lefts.max(1.0));
            for (cl, cn) in CLASSES.iter().enumerate() {
                let sec = x.seconds[cl].max(1e-9);
                println!(
                    "      {cn}: share {:.3}; sends a minute {:.2}; share below 2 m/s {:.3}",
                    x.seconds[cl] / all.max(1e-9),
                    60.0 * x.sent[cl] / sec,
                    x.slow[cl] / sec
                );
            }
        }
    };
    println!(
        "{minutes} min; what holds micro's left-turner at the head, permissive with both crossings free, by room on the link it goes to:"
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
