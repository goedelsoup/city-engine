//! How hard micro's vehicles brake, and for what, with and without letting in, in the starter city
//! from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds`
//! lens route seeds from 1 (default 6) and each plan, the lens with walkers, as the level has it.
//! The plans are the trials off, and letting in, an off-by-default trial in which the nearest
//! vehicle wholly behind one refused a lane nearer its course holds back from its rear while it
//! comfortably can. A vehicle's braking in a step is its loss of speed over the step; one that
//! comes to a stand in it braked at least that. Each step a vehicle brakes harder than 8 m/s² is
//! counted by what it was doing: it changed lane in the last 2 s; or the vehicle ahead of it in
//! its lane changed into that lane in the last 2 s; or it was stopping for a line; or none of
//! these. It prints, for each seed and on the mean over them, by plan, the vehicle-steps braking
//! harder than 4, 8 and 15 m/s², the hardest braking seen and the hardest micro's log holds, and
//! the steps over 8 m/s² by what the vehicle was doing.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example hard-stop-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};

const PLANS: [&str; 2] = ["trials off", "letting in"];
const OVER: [f64; 3] = [4.0, 8.0, 15.0];
const DOING: [&str; 4] = ["changed lane", "cut in on", "stopping for a line", "none of these"];

/// One plan's run: vehicle-steps braking over each of `OVER`, the hardest braking seen and the
/// hardest the log holds, and the steps over 8 m/s² by what the vehicle was doing.
#[derive(Default, Clone, Copy)]
struct Run {
    over: [f64; 3],
    hardest: f64,
    logged: f64,
    doing: [f64; 4],
}

fn add(a: &mut Run, b: &Run, f: f64) {
    for k in 0..3 {
        a.over[k] += b.over[k] * f;
    }
    for k in 0..4 {
        a.doing[k] += b.doing[k] * f;
    }
    a.hardest += b.hardest * f;
    a.logged += b.logged * f;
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
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [Run::default(); 2];
        for (plan, run) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_let_in(plan == 1);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            let mut speed: HashMap<u64, f64> = HashMap::new();
            // When each vehicle last changed lane, s.
            let mut changed: HashMap<u64, f64> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let (t, dt) = (m.time(), m.dt());
                for &(id, ..) in m.changed_lanes() {
                    changed.insert(id, t);
                }
                let mut on_lane: HashMap<usize, Vec<(f64, u64)>> = HashMap::new();
                for v in m.vehicles() {
                    on_lane.entry(v.lane.0).or_default().push((v.s, v.id));
                }
                let recent = |id: u64| changed.get(&id).is_some_and(|&c| t - c <= 2.0);
                let mut now = HashMap::new();
                for v in m.vehicles() {
                    if let Some(&before) = speed.get(&v.id) {
                        let braking = (before - v.v) / dt;
                        for (k, &o) in OVER.iter().enumerate() {
                            if braking > o {
                                run.over[k] += 1.0;
                            }
                        }
                        run.hardest = run.hardest.max(braking);
                        if braking > OVER[1] {
                            let leader =
                                on_lane[&v.lane.0].iter().filter(|&&(s, _)| s > v.s).min_by(|a, b| a.0.total_cmp(&b.0)).map(|&(_, id)| id);
                            let d = if recent(v.id) {
                                0
                            } else if leader.is_some_and(recent) {
                                1
                            } else if v.stopping_for().is_some() {
                                2
                            } else {
                                3
                            };
                            run.doing[d] += 1.0;
                        }
                    }
                    now.insert(v.id, v.v);
                }
                speed = now;
            }
            run.logged = g.lens().micro().log().max_braking;
        }
        runs.push(by_plan);
    }
    let show = |c: &[Run; 2]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let x = &c[pi];
            let over: Vec<String> = OVER.iter().enumerate().map(|(k, o)| format!("over {o} m/s² {:.1}", x.over[k])).collect();
            let doing: Vec<String> = DOING.iter().enumerate().map(|(k, d)| format!("{d} {:.1}", x.doing[k])).collect();
            println!("   {pn}: vehicle-steps braking {}; hardest seen {:.2} m/s², logged {:.2} m/s²", over.join(", "), x.hardest, x.logged);
            println!("    over 8 m/s², by what it was doing: {}", doing.join(", "));
        }
    };
    println!("{minutes} min; how hard micro's vehicles brake, by plan:");
    let r = runs.len() as f64;
    let mut mean = [Run::default(); 2];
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
