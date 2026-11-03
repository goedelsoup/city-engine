//! Where micro's vehicles that miss their turn came onto their link from, on a link from a gate to
//! a signal or between signals, in the starter city from empty at the busiest hour over
//! `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6)
//! and each plan, the lens with walkers, as the level has it. The plans are the trials off, and
//! letting in, an off-by-default trial in which the nearest vehicle wholly behind one refused a
//! lane nearer its course holds back from its rear while it comfortably can. A vehicle is
//! watched on each link whose movement to the link its route goes to next is signalled, a left
//! turn, straight on or a right turn as the link probe numbers them. It misses if it goes on to
//! another link. The probe notes how it came onto the link, by a left turn, straight on or a
//! right turn from the link before, or by beginning there, and the lane it was first seen in:
//! the kerb lane, the inner lane or the pocket. It prints, for each seed and on the mean over
//! them, by plan, kind of link and turn, those sent and those missed by how they came on and by
//! their first lane.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example miss-origin-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const PLANS: [&str; 2] = ["trials off", "letting in"];
const CAME: [&str; 4] = ["by a left turn", "straight on", "by a right turn", "beginning there"];
const FIRST: [&str; 3] = ["kerb lane", "inner lane", "pocket"];
const ENDS: [&str; 2] = ["sent", "missed"];

/// How a vehicle turns from `from` onto `to`, as the link probe numbers them: 0 left, 1 straight
/// on, 2 right.
fn turn_of(g: &LaneGraph, from: LinkId, to: LinkId) -> usize {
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

/// By kind of link and turn, by sent `[0]` or missed `[1]`: the count by how it came on and by
/// its first lane.
#[derive(Default, Clone, Copy)]
struct Row {
    came: [[f64; 4]; 2],
    first: [[f64; 3]; 2],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    for e in 0..2 {
        for c in 0..4 {
            a.came[e][c] += b.came[e][c] * f;
        }
        for l in 0..3 {
            a.first[e][l] += b.first[e][l] * f;
        }
    }
}

/// A vehicle on a watched link: the kind, link, the link it goes to and the turn, how it came on
/// and its first lane.
struct Seen {
    kind: usize,
    link: LinkId,
    to: LinkId,
    turn: usize,
    came: usize,
    first: usize,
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
                moves.insert((l, mv.to.0), (usize::from(!edge(link.from)), turn_of(&gr, LinkId(l), mv.to)));
            }
        }
    }
    let mut runs: Vec<[[[Row; 3]; 2]; 2]> = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [[[Row::default(); 3]; 2]; 2];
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
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if seen.get(&v.id).is_some_and(|s| s.link != l) {
                        let s = seen.remove(&v.id).expect("just found");
                        let e = usize::from(l != s.to);
                        let r = &mut rows[s.kind][s.turn];
                        r.came[e][s.came] += 1.0;
                        r.first[e][s.first] += 1.0;
                    }
                    if !seen.contains_key(&v.id) && was.get(&v.id) != Some(&l) {
                        if let Some((&(kind, turn), to)) = next_link(&gr, v).and_then(|to| moves.get(&(l.0, to.0)).map(|k| (k, to))) {
                            let came = was.get(&v.id).map_or(3, |&from| turn_of(&gr, from, l));
                            let first = gr.lane(v.lane).index.min(2);
                            seen.insert(v.id, Seen { kind, link: l, to, turn, came, first });
                        }
                    }
                    now_on.insert(v.id, l);
                }
                was = now_on;
            }
        }
        runs.push(by_plan);
    }
    let show = |c: &[[[Row; 3]; 2]; 2]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            println!("   {pn}:");
            for (k, kn) in KINDS.iter().enumerate() {
                for (t, tn) in TURNS.iter().enumerate() {
                    let x = c[pi][k][t];
                    for (e, en) in ENDS.iter().enumerate() {
                        let came: Vec<String> = CAME.iter().enumerate().map(|(i, n)| format!("{n} {:.2}", x.came[e][i])).collect();
                        let first: Vec<String> = FIRST.iter().enumerate().map(|(i, n)| format!("{n} {:.2}", x.first[e][i])).collect();
                        println!("    {kn}, {tn}, {en}: came on {}; first in the {}", came.join(", "), first.join(", "));
                    }
                }
            }
        }
    };
    println!("{minutes} min; where micro's vehicles that miss their turn came on from, by plan:");
    let r = runs.len() as f64;
    let mut mean = [[[Row::default(); 3]; 2]; 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for p in 0..2 {
            for k in 0..2 {
                for t in 0..3 {
                    add(&mut mean[p][k][t], &run[p][k][t], 1.0 / r);
                }
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
