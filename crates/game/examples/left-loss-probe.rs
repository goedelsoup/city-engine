//! Where on the link to their left turn micro's left-turners lose time moving, on a link from a
//! gate to a signal or between signals, over route seeds, in the starter city from empty at the
//! busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from
//! 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and their
//! sends are the left-trials probe's, moving at 0.1 m/s or more and losing 1 - v/v0 of each step
//! against its own v0, as the left-move probe has it. Each step, each moving left-turner's seconds
//! and loss are summed by how far its front is from the end of its lane, 60 m or more, 20 to 60 m
//! or under 20 m, and by whether the line of the link's pocket is green. It prints, for each seed
//! and on the mean over them, by the kind of link, the left turns watched and sends, and the
//! seconds a send moving and lost moving by distance and line.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-loss-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const BANDS: [&str; 3] = ["60 m or more from the line", "20 to 60 m", "under 20 m"];
const LINE: [&str; 2] = ["line green", "line not green"];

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

/// By kind of link: left turns watched, sends, and left-turners' vehicle-seconds moving and lost
/// moving, by whether the pocket's line is green and by distance from the line.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    sent: f64,
    moving: [[f64; 3]; 2],
    lost: [[f64; 3]; 2],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    a.sent += b.sent * f;
    for s in 0..2 {
        for i in 0..3 {
            a.moving[s][i] += b.moving[s][i] * f;
            a.lost[s][i] += b.lost[s][i] * f;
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
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let mut now_on = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                let next = next_link(&gr, v);
                if let Some(&(from, Some(planned))) = was.get(&v.id) {
                    if from != l && planned == l {
                        if let Some(&k) = lefts.get(&(from.0, planned.0)) {
                            rows[k].sent += 1.0;
                        }
                    }
                }
                if let Some(&k) = next.and_then(|next| lefts.get(&(l.0, next.0))) {
                    if v.v >= 0.1 {
                        let r = &mut rows[k];
                        let to_line = gr.lane_length(v.lane) - v.s;
                        let b = usize::from(to_line < 60.0) + usize::from(to_line < 20.0);
                        let pocket = gr.link(l).lanes[2];
                        let s = usize::from(!m.stop_line(pocket).is_some_and(|x| x.is_green(m.time())));
                        r.moving[s][b] += MICRO_STEP;
                        r.lost[s][b] += (1.0 - v.v / v.driver().v0).max(0.0) * MICRO_STEP;
                    }
                }
                now_on.insert(v.id, (l, next));
            }
            was = now_on;
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let r = c[k];
            let sent = r.sent.max(1e-9);
            let all: f64 = r.lost.iter().flatten().sum();
            println!("    {kn}, {:.0} left turns: sent {:.1}; seconds a send lost moving {:.2}", r.lefts, r.sent, all / sent);
            for (s, sn) in LINE.iter().enumerate() {
                for (b, bn) in BANDS.iter().enumerate() {
                    println!("      {sn}, {bn}: seconds a send moving {:.2}, lost {:.2}", r.moving[s][b] / sent, r.lost[s][b] / sent);
                }
            }
        }
    };
    println!("{minutes} min; micro's left-turners' loss moving on the link to their left turn, by distance and line:");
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
