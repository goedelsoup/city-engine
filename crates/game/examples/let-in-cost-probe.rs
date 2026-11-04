//! Where letting in's time goes, in the starter city from empty at the busiest hour over
//! `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8)
//! and each plan, the lens with walkers, as the level has it, and the whole city in view. The
//! plans are letting in off, a trial, and on, the game's default. Each step it adds each micro
//! vehicle's step to its link's kind, from a gate to a signal, between signals or from a signal
//! to a gate, as stood, below 0.1 m/s, or moving; and each vehicle refused a lane of its own link
//! last step for a reason other than its incentive, so one letting in would let it in, by how far
//! its front is short of its lane's end, under 20 m, 20 to 60 m or farther, and whether it
//! stands. It prints, for each seed and on the mean over them, by plan, the vehicle-seconds a
//! vehicle entered on each kind, stood and moving, and the refused vehicle-seconds by distance,
//! standing and moving.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example let-in-cost-probe -- [minutes] [seeds]

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::Kept;
use sim_core::network::LinkId;

const PLANS: [&str; 2] = ["letting in off", "letting in"];
const KINDS: [&str; 3] = ["from a gate to a signal", "between signals", "from a signal to a gate"];
const FAR: [&str; 3] = ["under 20 m", "20 to 60 m", "farther"];

/// One plan's run: vehicle-seconds by kind, stood and moving; refused vehicle-seconds by
/// distance, standing and moving; vehicles entered.
#[derive(Clone, Copy, Default)]
struct Run {
    time: [[f64; 2]; 3],
    refused: [[f64; 2]; 3],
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
            g.set_let_in(plan == 1);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            let gr = g.lens().micro().graph().clone();
            // A gate lies at the city's edge, beyond every junction of the grid.
            let edge = |j| {
                let q = gr.junction(j).position;
                q[0].min(q[1]) < city.grid.edge - 1e-6
                    || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
            };
            let kind: Vec<usize> = (0..gr.link_count())
                .map(|l| {
                    let link = gr.link(LinkId(l));
                    if edge(link.from) {
                        0
                    } else if edge(link.to) {
                        2
                    } else {
                        1
                    }
                })
                .collect();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                for v in m.vehicles() {
                    run.time[kind[gr.lane(v.lane).link.0]][usize::from(v.v >= 0.1)] += MICRO_STEP;
                }
                for &(id, target, why) in m.kept_lanes() {
                    let Some(v) = m.vehicle(id).filter(|_| !matches!(why, Kept::Incentive(_))) else { continue };
                    if gr.lane(target).link != gr.lane(v.lane).link {
                        continue;
                    }
                    let short = gr.lane_length(v.lane) - v.s;
                    let far = if short < 20.0 {
                        0
                    } else if short < 60.0 {
                        1
                    } else {
                        2
                    };
                    run.refused[far][usize::from(v.v >= 0.1)] += MICRO_STEP;
                }
            }
            run.entered = g.lens().entered();
        }
        runs.push(by_plan);
    }
    let show = |c: &[Run; 2]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let x = &c[pi];
            let kinds: Vec<String> = KINDS
                .iter()
                .enumerate()
                .map(|(k, n)| format!("{n} stood {:.3}, moving {:.3}", x.time[k][0] / x.entered, x.time[k][1] / x.entered))
                .collect();
            let refused: Vec<String> = FAR
                .iter()
                .enumerate()
                .map(|(k, n)| format!("{n} standing {:.1}, moving {:.1}", x.refused[k][0], x.refused[k][1]))
                .collect();
            println!("   {pn}: s a vehicle entered, {}", kinds.join("; "));
            println!("   {pn}: refused vehicle-seconds, {}", refused.join("; "));
        }
    };
    println!("{minutes} min; micro's time by kind of link and its refused vehicles with walkers, by plan:");
    let r = runs.len() as f64;
    let mut mean = [Run::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            for a in 0..3 {
                for b in 0..2 {
                    mean[k].time[a][b] += run[k].time[a][b] / r;
                    mean[k].refused[a][b] += run[k].refused[a][b] / r;
                }
            }
            mean[k].entered += run[k].entered / r;
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
