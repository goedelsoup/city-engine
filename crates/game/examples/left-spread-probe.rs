//! How each of micro's left-turners' times on the link to their left turn spread, on a link from a
//! gate to a signal or between signals, over route seeds, in the starter city from empty at the
//! busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from
//! 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and their
//! sends are the left-trials probe's. Each left-turner is timed from the step it is first seen on
//! the link bound for the left turn to the step it crosses on to the link it goes to, and sorted by
//! whether the line of the link's pocket was green when it was first seen. It prints, for each seed
//! and over all of them, by the kind of link and by that, the sends timed, their mean time, the
//! 10th, 50th, 90th and 99th percentiles, and the shares over 45 s and over 90 s, the cycle.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-spread-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const CAME: [&str; 2] = ["came on with the line green", "came on with it not green"];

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

fn main() -> Result<(), String> {
    let show = |c: &[[Vec<f64>; 2]; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            println!("    {kn}:");
            for (s, sn) in CAME.iter().enumerate() {
                let mut x = c[k][s].clone();
                x.sort_by(f64::total_cmp);
                let n = x.len();
                let at = |q: f64| if n == 0 { 0.0 } else { x[((q * n as f64) as usize).min(n - 1)] };
                let over = |y: f64| x.iter().filter(|&&z| z > y).count() as f64 / n.max(1) as f64;
                println!(
                    "      {sn}: {n} sends, mean {:.2} s; 10th {:.1}, 50th {:.1}, 90th {:.1}, 99th {:.1}; over 45 s {:.3}, over 90 s {:.3}",
                    x.iter().sum::<f64>() / n.max(1) as f64,
                    at(0.1),
                    at(0.5),
                    at(0.9),
                    at(0.99),
                    over(45.0),
                    over(90.0)
                );
            }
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
    let mut all: [[Vec<f64>; 2]; 2] = Default::default();
    for seed in 1..=seeds {
        let mut times: [[Vec<f64>; 2]; 2] = Default::default();
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        // Each left-turner's link, when it was first seen there and whether its pocket's line was green.
        let mut came: HashMap<u64, (LinkId, f64, usize)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let t = m.time();
            let mut now_on = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                let next = next_link(&gr, v);
                if let Some(&(from, Some(planned))) = was.get(&v.id) {
                    if from != l && planned == l {
                        if let Some(&k) = lefts.get(&(from.0, planned.0)) {
                            if let Some(&(_, at, s)) = came.get(&v.id).filter(|c| c.0 == from) {
                                times[k][s].push(t - at);
                            }
                        }
                    }
                }
                if next.and_then(|next| lefts.get(&(l.0, next.0))).is_some() && came.get(&v.id).is_none_or(|c| c.0 != l) {
                    let pocket = gr.link(l).lanes[2];
                    let s = usize::from(!m.stop_line(pocket).is_some_and(|x| x.is_green(t)));
                    came.insert(v.id, (l, t, s));
                }
                now_on.insert(v.id, (l, next));
            }
            was = now_on;
        }
        println!("  seed {seed}:");
        show(&times);
        for k in 0..2 {
            for s in 0..2 {
                all[k][s].extend_from_slice(&times[k][s]);
            }
        }
    }
    println!("  all seeds:");
    show(&all);
    Ok(())
}
