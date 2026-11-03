//! Why micro's vehicles still miss their turn when they are let in, on a link from a gate to a
//! signal or between signals, over route seeds, in the starter city from empty at the busiest
//! hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1
//! (default 6) and each plan, the lens with walkers, as the level has it. The plans are the
//! trials off, and letting in, an off-by-default trial in which the nearest vehicle wholly behind
//! one refused a lane nearer its course holds back from its rear while it comfortably can. A
//! vehicle is watched on each link whose movement to the link its route goes to next is
//! signalled, a left turn, straight on or a right turn as the link probe numbers them. It misses
//! if it goes on to another link. Each step micro keeps it, by a reason other than incentive,
//! from a lane of its link nearer one that leads to that next link than its own, the probe notes
//! the reason, its distance to its lane's end, and whether the vehicles in that lane beside it,
//! any overlapping it, all stand. For each vehicle that
//! missed or was sent after being kept so, it notes its distance when first kept and, at the
//! last step kept, the reason and whether the lane beside stood. It prints, for each seed and on
//! the mean over them, by plan and kind of link, by turn the misses, and for the kept that missed
//! and were sent, their count, mean distance when first and last kept, the share last kept beside
//! a standing lane, and the share last kept by each reason.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example let-in-miss-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Kept, Route, Vehicle};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const PLANS: [&str; 2] = ["trials off", "letting in"];
const WHY: [&str; 5] = ["busy", "no room", "own braking", "follower", "across"];
const ENDS: [&str; 2] = ["sent", "missed"];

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

/// By kind of link: misses by turn; and for those kept, by sent `[0]` or missed `[1]`, their
/// count, summed distance when first and last kept, those last kept beside a standing lane, and
/// those last kept by each reason.
#[derive(Default, Clone, Copy)]
struct Row {
    missed: [f64; 3],
    kept: [f64; 2],
    first: [f64; 2],
    last: [f64; 2],
    standing: [f64; 2],
    why: [[f64; 5]; 2],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    for t in 0..3 {
        a.missed[t] += b.missed[t] * f;
    }
    for e in 0..2 {
        a.kept[e] += b.kept[e] * f;
        a.first[e] += b.first[e] * f;
        a.last[e] += b.last[e] * f;
        a.standing[e] += b.standing[e] * f;
        for y in 0..5 {
            a.why[e][y] += b.why[e][y] * f;
        }
    }
}

/// A vehicle on a watched link: the kind, link, the link it goes to and the turn; and if kept,
/// its distance when first kept, and at the last step kept, its distance, the reason and whether
/// the lane beside stood.
struct Seen {
    kind: usize,
    link: LinkId,
    to: LinkId,
    turn: usize,
    first: Option<f64>,
    last: (f64, usize, bool),
}

fn why(k: &Kept) -> Option<usize> {
    match k {
        Kept::Busy => Some(0),
        Kept::NoRoom => Some(1),
        Kept::OwnBraking => Some(2),
        Kept::Follower => Some(3),
        Kept::Across => Some(4),
        Kept::Incentive(_) => None,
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
    let meso = meso_city(&city, &meso_d, &macro_d, peak);
    let gr = meso.graph().clone();
    let n = gr.link_count();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each signalled movement: its link and the link it goes to, with the kind of link and turn.
    let mut moves = HashMap::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        for mv in meso.movements(LinkId(l)) {
            if mv.signal.is_some() {
                moves.insert((l, mv.to.0), (usize::from(!edge(link.from)), turn(&gr, LinkId(l), mv.to)));
            }
        }
    }
    let mut runs: Vec<[[Row; 2]; 2]> = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [[Row::default(); 2]; 2];
        for (plan, rows) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_let_in(plan == 1);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            let mut was: HashMap<u64, LinkId> = HashMap::new();
            let mut seen: HashMap<u64, Seen> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mut on_lane: HashMap<usize, Vec<&Vehicle>> = HashMap::new();
                for v in m.vehicles() {
                    on_lane.entry(v.lane.0).or_default().push(v);
                }
                // Each vehicle's lanes kept from, by why.
                let mut kept: HashMap<u64, Vec<(LaneId, usize)>> = HashMap::new();
                for (id, target, k) in m.kept_lanes() {
                    if let Some(y) = why(k) {
                        kept.entry(*id).or_default().push((*target, y));
                    }
                }
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(s) = seen.get_mut(&v.id) {
                        if s.link == l {
                            // Lanes across from the nearest of its link that leads to its next link.
                            let off = |lane: LaneId| {
                                gr.link(l)
                                    .lanes
                                    .iter()
                                    .filter(|&&c| gr.successors(c).iter().any(|&x| gr.lane(x).link == s.to))
                                    .map(|&c| gr.lane(c).index.abs_diff(gr.lane(lane).index))
                                    .min()
                            };
                            let toward = kept.get(&v.id).into_iter().flatten().find(|&&(target, _)| off(target) < off(v.lane));
                            if let Some(&(target, y)) = toward {
                                let rear = v.s - v.driver().length;
                                let beside: Vec<&&Vehicle> = on_lane
                                    .get(&target.0)
                                    .map_or(&[][..], |x| &x[..])
                                    .iter()
                                    .filter(|o| o.s > rear && o.s - o.driver().length < v.s)
                                    .collect();
                                let standing = !beside.is_empty() && beside.iter().all(|o| o.v < 0.1);
                                let dist = m.graph().lane_length(v.lane) - v.s;
                                s.first.get_or_insert(dist);
                                s.last = (dist, y, standing);
                            }
                        } else {
                            let s = seen.remove(&v.id).expect("just found");
                            let r = &mut rows[s.kind];
                            let e = usize::from(l != s.to);
                            if e == 1 {
                                r.missed[s.turn] += 1.0;
                            }
                            if let Some(first) = s.first {
                                r.kept[e] += 1.0;
                                r.first[e] += first;
                                r.last[e] += s.last.0;
                                r.standing[e] += f64::from(u8::from(s.last.2));
                                r.why[e][s.last.1] += 1.0;
                            }
                        }
                    }
                    if !seen.contains_key(&v.id) && was.get(&v.id) != Some(&l) {
                        if let Some((&(kind, turn), to)) = next_link(&gr, v).and_then(|to| moves.get(&(l.0, to.0)).map(|k| (k, to))) {
                            seen.insert(v.id, Seen { kind, link: l, to, turn, first: None, last: (0.0, 0, false) });
                        }
                    }
                    now_on.insert(v.id, l);
                }
                was = now_on;
            }
        }
        runs.push(by_plan);
    }
    let show = |c: &[[Row; 2]; 2]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            println!("   {pn}:");
            for (k, kn) in KINDS.iter().enumerate() {
                let x = c[pi][k];
                let missed: Vec<String> = TURNS.iter().enumerate().map(|(t, tn)| format!("{tn} {:.2}", x.missed[t])).collect();
                println!("    {kn}: missed {}", missed.join(", "));
                for (e, en) in ENDS.iter().enumerate() {
                    let o = x.kept[e].max(1e-9);
                    let why: Vec<String> = WHY.iter().enumerate().map(|(y, yn)| format!("{yn} {:.3}", x.why[e][y] / o)).collect();
                    println!(
                        "      kept and {en}: {:.2}, first kept {:.1} m out, last {:.1} m out, last beside a standing lane {:.3}; last kept by {}",
                        x.kept[e],
                        x.first[e] / o,
                        x.last[e] / o,
                        x.standing[e] / o,
                        why.join(", ")
                    );
                }
            }
        }
    };
    println!("{minutes} min; why micro's vehicles miss their turn, by plan:");
    let r = runs.len() as f64;
    let mut mean = [[Row::default(); 2]; 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for p in 0..2 {
            for k in 0..2 {
                add(&mut mean[p][k], &run[p][k], 1.0 / r);
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
