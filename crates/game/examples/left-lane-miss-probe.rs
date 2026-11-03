//! How micro's left-turners that come on to their link outside the pocket reach it or miss the
//! turn, on a link from a gate to a signal or between signals, over route seeds, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): for each of
//! `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it. Left
//! turns, left-turners and lanes are the left-lane probe's. Each left-turner is counted by the
//! lane it was first seen in on the link and how it came on: by a left turn, straight on or by a
//! right turn from the link before, or from outside the lens. It is sent if it goes on to the left
//! turn's link, misses if it goes on to another, and is held if still on the link at the end. For
//! each one that came on outside the pocket, the probe notes its distance to the line when first
//! seen, whether it reached the pocket, whether it stood outside it, and the steps micro kept it
//! from a lane nearer its course, by why. It prints, for each seed and on the mean over them, by
//! the kind of link, the left turns watched and, a left turn, the left-turners by how and where
//! they came on, sent, missed and held; and, for those that came on outside the pocket and were
//! sent or missed, the mean distance when first seen, the share that stood outside the pocket,
//! and the steps kept a left-turner by why.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-lane-miss-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Kept, Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const LANES: [&str; 3] = ["kerb lane", "inner lane", "pocket"];
const WAYS: [&str; 4] = ["by a left turn", "straight on", "by a right turn", "from outside"];
const WHY: [&str; 6] = ["busy", "no room", "own braking", "follower", "across", "incentive"];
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

/// By kind of link: left turns watched; left-turners by how and lane they came on, sent, missed
/// and held; and for those that came on outside the pocket, by sent `[0]` or missed `[1]`, their
/// count, summed distance when first seen, those that reached the pocket and that stood outside
/// it, and steps kept by why.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    came: [[f64; 3]; 4],
    sent: [[f64; 3]; 4],
    missed: [[f64; 3]; 4],
    held: [[f64; 3]; 4],
    outside: [f64; 2],
    dist: [f64; 2],
    reached: [f64; 2],
    stood: [f64; 2],
    kept: [[f64; 6]; 2],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    for w in 0..4 {
        for l in 0..3 {
            a.came[w][l] += b.came[w][l] * f;
            a.sent[w][l] += b.sent[w][l] * f;
            a.missed[w][l] += b.missed[w][l] * f;
            a.held[w][l] += b.held[w][l] * f;
        }
    }
    for e in 0..2 {
        a.outside[e] += b.outside[e] * f;
        a.dist[e] += b.dist[e] * f;
        a.reached[e] += b.reached[e] * f;
        a.stood[e] += b.stood[e] * f;
        for y in 0..6 {
            a.kept[e][y] += b.kept[e][y] * f;
        }
    }
}

/// A left-turner on its link: the left turn's kind and link, the link it goes to, how and in
/// which lane it came on, its distance then, whether it reached the pocket and stood outside it,
/// and the steps it was kept by why.
struct Seen {
    kind: usize,
    link: LinkId,
    to: LinkId,
    way: usize,
    lane: usize,
    dist: f64,
    reached: bool,
    stood: bool,
    kept: [f64; 6],
}

fn why(k: &Kept) -> usize {
    match k {
        Kept::Busy => 0,
        Kept::NoRoom => 1,
        Kept::OwnBraking => 2,
        Kept::Follower => 3,
        Kept::Across => 4,
        Kept::Incentive(_) => 5,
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
    // Each left turn: its link and the link it goes to, by kind of link.
    let mut lefts = HashMap::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        for mv in meso.movements(LinkId(l)) {
            if mv.signal.is_some() && turn(&gr, LinkId(l), mv.to) == 0 {
                lefts.insert((l, mv.to.0), usize::from(!edge(link.from)));
            }
        }
    }
    let mut runs: Vec<[Row; 2]> = Vec::new();
    for seed in 1..=seeds {
        let mut rows = [Row::default(); 2];
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        for &k in lefts.values() {
            rows[k].lefts += 1.0;
        }
        let mut was: HashMap<u64, LinkId> = HashMap::new();
        let mut seen: HashMap<u64, Seen> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let mut kept: HashMap<u64, [bool; 6]> = HashMap::new();
            for (id, _, k) in m.kept_lanes() {
                kept.entry(*id).or_default()[why(k)] = true;
            }
            let mut now_on = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                let lane = gr.link(l).lanes.iter().position(|&x| x == v.lane).expect("a lane of its link");
                if let Some(s) = seen.get_mut(&v.id) {
                    if s.link == l {
                        if lane == 2 {
                            s.reached = true;
                        } else {
                            s.stood |= v.v < 0.1;
                            if let Some(k) = kept.get(&v.id) {
                                for (n, &on) in s.kept.iter_mut().zip(k) {
                                    *n += f64::from(u8::from(on));
                                }
                            }
                        }
                    } else {
                        let s = seen.remove(&v.id).expect("just found");
                        let r = &mut rows[s.kind];
                        let e = usize::from(l != s.to);
                        if e == 0 {
                            r.sent[s.way][s.lane] += 1.0;
                        } else {
                            r.missed[s.way][s.lane] += 1.0;
                        }
                        if s.lane != 2 {
                            r.outside[e] += 1.0;
                            r.dist[e] += s.dist;
                            r.reached[e] += f64::from(u8::from(s.reached));
                            r.stood[e] += f64::from(u8::from(s.stood));
                            for y in 0..6 {
                                r.kept[e][y] += s.kept[y];
                            }
                        }
                    }
                }
                if !seen.contains_key(&v.id) && was.get(&v.id) != Some(&l) {
                    if let Some((&k, to)) = next_link(&gr, v).and_then(|to| lefts.get(&(l.0, to.0)).map(|k| (k, to))) {
                        let way = was.get(&v.id).map_or(3, |&from| turn(&gr, from, l));
                        rows[k].came[way][lane] += 1.0;
                        let dist = m.graph().lane_length(v.lane) - v.s;
                        seen.insert(v.id, Seen { kind: k, link: l, to, way, lane, dist, reached: lane == 2, stood: false, kept: [0.0; 6] });
                    }
                }
                now_on.insert(v.id, l);
            }
            was = now_on;
        }
        for s in seen.values() {
            rows[s.kind].held[s.way][s.lane] += 1.0;
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let d = x.lefts.max(1.0);
            println!("    {kn}: {:.0} left turns", x.lefts);
            for (w, wn) in WAYS.iter().enumerate() {
                for (l, ln) in LANES.iter().enumerate() {
                    if x.came[w][l] == 0.0 {
                        continue;
                    }
                    println!(
                        "      {wn}, {ln}: came on {:.2}, sent {:.2}, missed {:.2}, held {:.2}",
                        x.came[w][l] / d,
                        x.sent[w][l] / d,
                        x.missed[w][l] / d,
                        x.held[w][l] / d
                    );
                }
            }
            for (e, en) in ENDS.iter().enumerate() {
                let o = x.outside[e].max(1e-9);
                let kept: Vec<String> = WHY.iter().enumerate().map(|(y, yn)| format!("{yn} {:.1}", x.kept[e][y] / o)).collect();
                println!(
                    "      came on outside the pocket and {en}: {:.2}, first seen {:.1} m out, reached the pocket {:.3}, stood outside it {:.3}; steps kept {}",
                    x.outside[e] / d,
                    x.dist[e] / o,
                    x.reached[e] / o,
                    x.stood[e] / o,
                    kept.join(", ")
                );
            }
        }
    };
    println!("{minutes} min; how micro's left-turners reach the pocket, a left turn:");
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
