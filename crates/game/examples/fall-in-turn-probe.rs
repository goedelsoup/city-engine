//! Which turns falling in's time between signals goes to, in the starter city from empty at the
//! busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds
//! from 1 (default 8) and each plan, the lens with walkers, as the level has it, and the whole
//! city in view. The plans are letting in, the game's default, and letting in with falling in, an
//! off-by-default trial. Each step it
//! adds each micro vehicle's step on a link between signals to the turn it next makes, a left
//! turn, straight on or a right turn as the link probe numbers them, as stood, below 0.1 m/s, or
//! moving, and the step of each vehicle there waiting at its lane's end to give way; and it counts
//! the vehicles leaving such a link onto the next by the turn they make, missed or not. It prints, for each seed and on the
//! mean over them, by plan, the vehicle-seconds a vehicle entered by turn, stood and moving, those
//! giving way, and the turns made.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example fall-in-turn-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const PLANS: [&str; 2] = ["letting in", "letting in and falling in"];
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

/// One plan's run between signals: vehicle-seconds by turn, stood and moving; giving way by turn;
/// turns made; vehicles entered.
#[derive(Clone, Copy, Default)]
struct Run {
    time: [[f64; 2]; 3],
    giving: [f64; 3],
    made: [f64; 3],
    entered: f64,
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(8), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    city.demand.starts_at = busiest_hour(&city, &macro_d) as f64;
    let p = PedestrianDefaults::load(&root)?;
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [Run::default(); 2];
        for (plan, run) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_fall_in(plan == 1);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            let gr = g.lens().micro().graph().clone();
            // A gate lies at the city's edge, beyond every junction of the grid.
            let edge = |j| {
                let q = gr.junction(j).position;
                q[0].min(q[1]) < city.grid.edge - 1e-6
                    || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
            };
            let between: Vec<bool> = (0..gr.link_count())
                .map(|l| {
                    let link = gr.link(LinkId(l));
                    !edge(link.from) && !edge(link.to)
                })
                .collect();
            // Each vehicle on a link between signals: that link and its turn there.
            let mut on: HashMap<u64, (LinkId, usize)> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mut now: HashMap<u64, (LinkId, usize)> = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if !between[l.0] {
                        continue;
                    }
                    let Some(t) = next_link(&gr, v).map(|to| turn(&gr, l, to)) else { continue };
                    run.time[t][usize::from(v.v >= 0.1)] += MICRO_STEP;
                    now.insert(v.id, (l, t));
                }
                for &(id, _) in m.giving_way() {
                    if let Some(&(_, t)) = now.get(&id) {
                        run.giving[t] += MICRO_STEP;
                    }
                }
                for (id, &(l, _)) in &on {
                    if let Some(k) = m.vehicle(*id).map(|v| gr.lane(v.lane).link).filter(|&k| k != l) {
                        run.made[turn(&gr, l, k)] += 1.0;
                    }
                }
                on = now;
            }
            run.entered = g.lens().entered();
        }
        runs.push(by_plan);
    }
    let show = |c: &[Run; 2]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let x = &c[pi];
            let by: Vec<String> = TURNS
                .iter()
                .enumerate()
                .map(|(k, n)| {
                    format!(
                        "{n} stood {:.3}, moving {:.3}, giving way {:.3}, made {:.1}",
                        x.time[k][0] / x.entered,
                        x.time[k][1] / x.entered,
                        x.giving[k] / x.entered,
                        x.made[k]
                    )
                })
                .collect();
            println!("   {pn}: s a vehicle entered between signals, {}", by.join("; "));
        }
    };
    println!("{minutes} min; micro's time between signals with walkers by the turn next made, by plan:");
    let r = runs.len() as f64;
    let mut mean = [Run::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            for t in 0..3 {
                for b in 0..2 {
                    mean[k].time[t][b] += run[k].time[t][b] / r;
                }
                mean[k].giving[t] += run[k].giving[t] / r;
                mean[k].made[t] += run[k].made[t] / r;
            }
            mean[k].entered += run[k].entered / r;
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
