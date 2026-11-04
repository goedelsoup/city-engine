//! How micro's vehicles bound right between signals came on to the link they miss from, with
//! letting in and falling in, in the starter city from empty at the busiest hour over `minutes` of
//! game time (default 60): for each of `seeds` lens route seeds from 1 (default 8), the lens with
//! walkers, as the level has it, letting in as the game has it, falling in, an off-by-default
//! trial, on, and the whole city in view. A vehicle is watched on each link between signals whose
//! signalled movement to the link its route goes to next is a right turn, as the link probe
//! numbers them; it misses if it goes on to another link. As it comes on, the probe notes the turn
//! it came by from the link it left, as the link probe numbers them, or none if it was not on
//! one; whether it is off course, in no lane of the link leading to that next link; whether the
//! lane it came on in is the one its path named for the link the step before, micro naming the
//! lane a vehicle enters once it is on it; whether that named lane leads to the next link;
//! and whether any lane it could have come on in from the lane it left leads there. It prints, for
//! each seed and on the mean over them, for the vehicles sent and missed that came on off course,
//! their count by the turn they came by, and the shares in the lane their path named, with a
//! named lane on course, and that could have come on on course.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example came-on-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const ENDS: [&str; 2] = ["sent", "missed"];
const BY: [&str; 4] = ["left", "straight on", "right", "none"];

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

/// By sent `[0]` or missed `[1]`, of those that came on off course: counts by the turn they came
/// by, and those in the lane their path named, with a named lane on course, and that could have
/// come on on course.
#[derive(Default, Clone, Copy)]
struct Row {
    by: [[f64; 4]; 2],
    named: [f64; 2],
    named_on: [f64; 2],
    could: [f64; 2],
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(8), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let p = PedestrianDefaults::load(&root)?;
    let meso = meso_city(&city, &meso_d, &macro_d, peak);
    let gr = meso.graph().clone();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each signalled right turn between signals: its link and the link it goes to.
    let mut rights = std::collections::HashSet::new();
    for l in 0..gr.link_count() {
        let link = gr.link(LinkId(l));
        if edge(link.from) || edge(link.to) {
            continue;
        }
        for mv in meso.movements(LinkId(l)) {
            if mv.signal.is_some() && turn(&gr, LinkId(l), mv.to) == 2 {
                rights.insert((l, mv.to.0));
            }
        }
    }
    let leads = |c: LaneId, to: LinkId| gr.successors(c).iter().any(|&x| gr.lane(x).link == to);
    let mut runs: Vec<Row> = Vec::new();
    for seed in 1..=seeds {
        let mut r = Row::default();
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_fall_in(true);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        // Each vehicle's lane last step, and the lane its path then named on the link after.
        let mut was: HashMap<u64, (LaneId, Option<LaneId>)> = HashMap::new();
        // Each watched vehicle that came on off course: its link, the link it goes to, the turn
        // it came by, and in the lane its path named, that lane on course, could have come on on
        // course.
        let mut seen: HashMap<u64, (LinkId, LinkId, usize, [bool; 3])> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let mut now_on = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                if let Some(&(from, to, by, f)) = seen.get(&v.id) {
                    if from != l {
                        seen.remove(&v.id);
                        let e = usize::from(l != to);
                        r.by[e][by] += 1.0;
                        r.named[e] += f64::from(u8::from(f[0]));
                        r.named_on[e] += f64::from(u8::from(f[1]));
                        r.could[e] += f64::from(u8::from(f[2]));
                    }
                }
                let (before, named) = was.get(&v.id).map_or((None, None), |&(x, n)| (Some(x), n));
                if !seen.contains_key(&v.id) && before.map(|x| gr.lane(x).link) != Some(l) {
                    if let Some(to) = next_link(&gr, v).filter(|to| rights.contains(&(l.0, to.0))) {
                        if !leads(v.lane, to) {
                            let by = before.map_or(3, |x| turn(&gr, gr.lane(x).link, l));
                            let could = before.is_some_and(|x| gr.successors(x).iter().any(|&c| gr.lane(c).link == l && leads(c, to)));
                            let f = [named == Some(v.lane), named.is_some_and(|c| leads(c, to)), could];
                            seen.insert(v.id, (l, to, by, f));
                        }
                    }
                }
                let ahead = match v.route() {
                    Route::Path(p) => p.get(v.leg() + 1).copied(),
                    Route::Follow => None,
                };
                now_on.insert(v.id, (v.lane, ahead));
            }
            was = now_on;
        }
        runs.push(r);
    }
    let show = |x: &Row| {
        for (e, en) in ENDS.iter().enumerate() {
            let o = x.by[e].iter().sum::<f64>().max(1e-9);
            let by: Vec<String> = BY.iter().enumerate().map(|(b, bn)| format!("{bn} {:.2}", x.by[e][b])).collect();
            println!(
                "   {en}, off course: came by {}; in the lane their path named {:.3}, the named lane on course {:.3}, could have come on on course {:.3}",
                by.join(", "),
                x.named[e] / o,
                x.named_on[e] / o,
                x.could[e] / o
            );
        }
    };
    println!(
        "{minutes} min; micro's vehicles bound right between signals with walkers, letting in and falling in, off course as they came on:"
    );
    let n = runs.len() as f64;
    let mut mean = Row::default();
    for (i, x) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(x);
        for e in 0..2 {
            for b in 0..4 {
                mean.by[e][b] += x.by[e][b] / n;
            }
            mean.named[e] += x.named[e] / n;
            mean.named_on[e] += x.named_on[e] / n;
            mean.could[e] += x.could[e] / n;
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
