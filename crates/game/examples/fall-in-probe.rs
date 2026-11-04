//! What falling in does with letting in, in the starter city from empty at the busiest hour over
//! `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8)
//! and each plan, the lens with walkers, as the level has it, and the whole city in view. The
//! plans are letting in, the game's default, and letting in with falling in, an off-by-default
//! trial in which a vehicle off course refused a lane nearer its course slows, braking no harder
//! than b_safe, to fall in behind that lane's rearmost vehicle ahead of its rear. A vehicle is
//! watched on each link into a signal whose signalled movement to the link its route goes to next
//! is a left turn, straight on or a right turn, as the link probe numbers them, on a link from a
//! gate or between signals; it misses if it goes on to another link. It prints, for each seed and
//! on the mean over them, by plan: the vehicle-seconds in the city over the vehicles entered, the
//! vehicles entered, gone out and in the city, micro's missed turns, the vehicle-seconds of
//! vehicles falling in and of those holding back to let one in, and by kind of link the watched
//! misses by turn.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example fall-in-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const PLANS: [&str; 2] = ["letting in", "letting in and falling in"];
const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];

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

/// One plan's run: vehicle-seconds, entered, gone out, in the city, micro's misses, the
/// vehicle-seconds falling in and letting in, and the watched misses by kind and turn.
#[derive(Default, Clone, Copy)]
struct Row {
    vs: f64,
    entered: f64,
    out: f64,
    in_city: f64,
    missed: f64,
    falling: f64,
    letting: f64,
    by: [[f64; 3]; 2],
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
    // Each signalled movement on a link into a signal: its link and the link it goes to, with the
    // kind of link and turn.
    let mut moves = HashMap::new();
    for l in 0..gr.link_count() {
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
    let mut runs: Vec<[Row; 2]> = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [Row::default(); 2];
        for (plan, r) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_fall_in(plan == 1);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            let mut was: HashMap<u64, LinkId> = HashMap::new();
            // Each watched vehicle: its link, the link it goes to, kind of link and turn.
            let mut seen: HashMap<u64, (LinkId, LinkId, usize, usize)> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                r.falling += m.falling_in().len() as f64 * MICRO_STEP;
                r.letting += m.letting_in().len() as f64 * MICRO_STEP;
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&(from, to, kind, t)) = seen.get(&v.id) {
                        if from != l {
                            seen.remove(&v.id);
                            if l != to {
                                r.by[kind][t] += 1.0;
                            }
                        }
                    }
                    if !seen.contains_key(&v.id) && was.get(&v.id) != Some(&l) {
                        if let Some((&(kind, t), to)) = next_link(&gr, v).and_then(|to| moves.get(&(l.0, to.0)).map(|k| (k, to))) {
                            seen.insert(v.id, (l, to, kind, t));
                        }
                    }
                    now_on.insert(v.id, l);
                }
                was = now_on;
            }
            let l = g.lens();
            r.vs = l.vehicle_seconds();
            r.entered = l.entered();
            r.out = l.exited();
            r.in_city = l.in_city();
            r.missed = l.micro().log().missed as f64;
        }
        runs.push(by_plan);
    }
    let show = |c: &[Row; 2]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let x = c[pi];
            println!(
                "   {pn}: {:.3} s a vehicle entered; entered {:.1}, gone out {:.1}, in the city {:.1}; missed {:.2}; falling in {:.1} vehicle-s, letting in {:.1} vehicle-s",
                x.vs / x.entered,
                x.entered,
                x.out,
                x.in_city,
                x.missed,
                x.falling,
                x.letting
            );
            for (k, kn) in KINDS.iter().enumerate() {
                let by: Vec<String> = TURNS.iter().enumerate().map(|(t, tn)| format!("{tn} {:.2}", x.by[k][t])).collect();
                println!("    {kn}: missed {}", by.join(", "));
            }
        }
    };
    println!("{minutes} min; micro with walkers, by plan:");
    let n = runs.len() as f64;
    let mut mean = [Row::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for (pi, x) in run.iter().enumerate() {
            let y = &mut mean[pi];
            y.vs += x.vs / n;
            y.entered += x.entered / n;
            y.out += x.out / n;
            y.in_city += x.in_city / n;
            y.missed += x.missed / n;
            y.falling += x.falling / n;
            y.letting += x.letting / n;
            for k in 0..2 {
                for t in 0..3 {
                    y.by[k][t] += x.by[k][t] / n;
                }
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
