//! How many left-turners each green of micro's left turn sends, and the queue it leaves, on a link
//! from a gate to a signal or between signals, over route seeds, in the starter city from empty at
//! the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds
//! from 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and
//! their sends are the left-trials probe's. A left turn's green runs from when the line of its
//! link's pocket turns green until its amber after is out; its sends are the left-turners that
//! cross on to the link it goes to within it, and the queue it leaves is the left-turners standing
//! in the pocket, below 0.1 m/s, as it ends. Greens are counted from the first to begin after 600
//! s. It prints, for each seed and over all of them, by the kind of link, the greens, the mean
//! sends a green, the share of greens that leave a queue, the mean sends of those that do and of
//! those that do not, the mean queue left by those that do, and how many greens sent each number, 0
//! to 7 and 8 or more.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-per-green-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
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

/// By kind of link: greens that leave some left-turners and none, their sends, what those
/// that leave some leave, and greens by their sends.
#[derive(Default, Clone, Copy)]
struct Row {
    left_some: f64,
    left_none: f64,
    sent_some: f64,
    sent_none: f64,
    left: f64,
    sends: [f64; 9],
}

fn add(a: &mut Row, b: &Row) {
    a.left_some += b.left_some;
    a.left_none += b.left_none;
    a.sent_some += b.sent_some;
    a.sent_none += b.sent_none;
    a.left += b.left;
    for i in 0..9 {
        a.sends[i] += b.sends[i];
    }
}

fn main() -> Result<(), String> {
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let r = &c[k];
            let greens = r.left_some + r.left_none;
            println!(
                "    {kn}: {greens:.0} greens, sends a green {:.2}; share leaving a queue {:.3}; sends a green leaving a queue {:.2}, leaving none {:.2}; left standing a green leaving a queue {:.2}",
                (r.sent_some + r.sent_none) / greens.max(1.0),
                r.left_some / greens.max(1.0),
                r.sent_some / r.left_some.max(1.0),
                r.sent_none / r.left_none.max(1.0),
                r.left / r.left_some.max(1.0)
            );
            let h: Vec<String> =
                r.sends.iter().enumerate().map(|(i, x)| format!("{}{} {x:.0}", i, if i == 8 { "+" } else { "" })).collect();
            println!("      greens by sends: {}", h.join(", "));
        }
    };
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
    let mut all = [Row::default(); 2];
    let keys: Vec<(usize, usize)> = lefts.keys().copied().collect();
    for seed in 1..=seeds {
        let mut rows = [Row::default(); 2];
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        // Each left turn's sends in its green so far, while one is open and counted.
        let mut open: HashMap<(usize, usize), Option<f64>> = keys.iter().map(|&x| (x, None)).collect();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let t = m.time();
            let mut now_on = HashMap::new();
            let mut bound: HashMap<(usize, usize), f64> = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                let next = next_link(&gr, v);
                if let Some(&(from, Some(planned))) = was.get(&v.id) {
                    if from != l && planned == l {
                        if let Some(Some(n)) = open.get_mut(&(from.0, planned.0)) {
                            *n += 1.0;
                        }
                    }
                }
                if let Some(next) = next.filter(|next| lefts.contains_key(&(l.0, next.0))) {
                    if v.lane == gr.link(l).lanes[2] && v.v < 0.1 {
                        *bound.entry((l.0, next.0)).or_insert(0.0) += 1.0;
                    }
                }
                now_on.insert(v.id, (l, next));
            }
            was = now_on;
            for &key in &keys {
                let line = m.stop_line(gr.link(LinkId(key.0)).lanes[2]).expect("a pocket has a line");
                let lit = line.is_green(t) || line.is_amber(t);
                let o = open.get_mut(&key).expect("each left turn");
                match (*o, lit) {
                    (None, true) if line.is_green(t) && t > 600.0 && line.since_green_end(t) > line.amber => *o = Some(0.0),
                    (Some(n), false) => {
                        let r = &mut rows[lefts[&key]];
                        let left = bound.get(&key).copied().unwrap_or(0.0);
                        if left > 0.0 {
                            r.left_some += 1.0;
                            r.sent_some += n;
                            r.left += left;
                        } else {
                            r.left_none += 1.0;
                            r.sent_none += n;
                        }
                        r.sends[(n as usize).min(8)] += 1.0;
                        *o = None;
                    }
                    _ => {}
                }
            }
        }
        println!("  seed {seed}:");
        show(&rows);
        for k in 0..2 {
            add(&mut all[k], &rows[k]);
        }
    }
    println!("  all seeds:");
    show(&all);
    Ok(())
}
