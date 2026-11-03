//! Whether micro's left-turners that come on to the link to their left turn while its line is green
//! go in that green, by how much green is left against the time they would take to reach the line
//! at v0, on a link from a gate to a signal or between signals, over route seeds, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): for each of
//! `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it. Left
//! turns, left-turners and their sends are the left-trials probe's, each timed from when it is
//! first seen on the link bound for the left turn as the left-spread probe times it. For each that
//! was first seen with the line of the link's pocket green, its margin is the green left then less
//! its distance to the end of its lane over its own v0; it goes in that green if it crosses on to
//! the link it goes to before that green and its amber are out. It prints, for each seed and over
//! all of them, by the kind of link and the margin, below 0, 0 to 5 s, 5 to 15 s and 15 s or more,
//! the sends, the share that went in that green, and the mean time on the link of those that went
//! and those that did not.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-catch-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const MARGIN: [&str; 4] = ["below 0 s", "0 to 5 s", "5 to 15 s", "15 s or more"];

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

/// A left-turner's margin's bin and when the green it came on in has its amber out, if it came
/// on in a green.
type Green = Option<(usize, f64)>;

fn main() -> Result<(), String> {
    // Each margin's sends: went in that green or not, and summed time on the link of each.
    let show = |c: &[[[f64; 4]; 4]; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            println!("    {kn}:");
            for (b, bn) in MARGIN.iter().enumerate() {
                let [went, not, went_t, not_t] = c[k][b];
                let n = went + not;
                println!(
                    "      margin {bn}: {n:.0} sends, share in that green {:.3}; mean seconds on the link went {:.2}, not {:.2}",
                    went / n.max(1.0),
                    went_t / went.max(1.0),
                    not_t / not.max(1.0)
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
    let mut all = [[[0.0; 4]; 4]; 2];
    for seed in 1..=seeds {
        let mut rows = [[[0.0; 4]; 4]; 2];
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        // Each left-turner's link, when it was first seen there, and, if its pocket's line was
        // green then, its margin's bin and when that green's amber is out.
        let mut came: HashMap<u64, (LinkId, f64, Green)> = HashMap::new();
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
                            if let Some(&(_, at, Some((b, out)))) = came.get(&v.id).filter(|c| c.0 == from) {
                                let r = &mut rows[k][b];
                                let late = usize::from(t > out);
                                r[late] += 1.0;
                                r[2 + late] += t - at;
                            }
                        }
                    }
                }
                if next.and_then(|next| lefts.get(&(l.0, next.0))).is_some() && came.get(&v.id).is_none_or(|c| c.0 != l) {
                    let line = m.stop_line(gr.link(l).lanes[2]).filter(|x| x.is_green(t));
                    let green = line.map(|x| {
                        let u = (t - x.offset).rem_euclid(x.cycle);
                        let (a, len) = x.green_before(u);
                        let left = len - (u - a).rem_euclid(x.cycle);
                        let margin = left - (gr.lane_length(v.lane) - v.s) / v.driver().v0;
                        let b = usize::from(margin >= 0.0) + usize::from(margin >= 5.0) + usize::from(margin >= 15.0);
                        (b, t + left + x.amber)
                    });
                    came.insert(v.id, (l, t, green));
                }
                now_on.insert(v.id, (l, next));
            }
            was = now_on;
        }
        println!("  seed {seed}:");
        show(&rows);
        for k in 0..2 {
            for b in 0..4 {
                for i in 0..4 {
                    all[k][b][i] += rows[k][b][i];
                }
            }
        }
    }
    println!("  all seeds:");
    show(&all);
    Ok(())
}
