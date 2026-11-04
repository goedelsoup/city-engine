//! What letting in does to micro's late hour with walkers, in the starter city from empty at the
//! busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds
//! from 1 (default 8) and each plan, the lens with walkers, as the level has it, and the whole
//! city in view. The plans are letting in off, a trial, and on, the game's default. At each
//! `mark` minutes (default 20) it reads the lens's vehicle-seconds in the city, the vehicles
//! entered, gone out and in the city, and those due at the edge not yet entered. It prints, for
//! each seed and on the mean over them, by plan, at each mark: the vehicle-seconds over the
//! vehicles entered so far, the vehicle-seconds added since the last mark over the vehicles
//! entered since it, and the counts.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example late-hour-probe -- [minutes] [seeds] [mark]

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};

const PLANS: [&str; 2] = ["letting in off", "letting in"];

/// One mark's reading: vehicle-seconds, entered, gone out, in the city, waiting at the edge.
#[derive(Clone, Copy, Default)]
struct Mark {
    vs: f64,
    entered: f64,
    out: f64,
    in_city: f64,
    waiting: f64,
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(8), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let mark: f64 = args.next().map_or(Ok(20.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    city.demand.starts_at = busiest_hour(&city, &macro_d) as f64;
    let p = PedestrianDefaults::load(&root)?;
    let marks = (minutes / mark).round() as usize;
    let mut runs: Vec<[Vec<Mark>; 2]> = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan: [Vec<Mark>; 2] = Default::default();
        for (plan, run) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_let_in(plan == 1);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            for k in 1..=marks {
                let end = k as f64 * mark * 60.0 - 1e-9;
                while g.lens().time() < end {
                    g.frame(MICRO_STEP / LENS_MAX_SPEED);
                }
                let l = g.lens();
                run.push(Mark {
                    vs: l.vehicle_seconds(),
                    entered: l.entered(),
                    out: l.exited(),
                    in_city: l.in_city(),
                    waiting: l.waiting(),
                });
            }
        }
        runs.push(by_plan);
    }
    let show = |c: &[Vec<Mark>; 2]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let mut last = Mark::default();
            for (k, m) in c[pi].iter().enumerate() {
                println!(
                    "   {pn}, {} min: {:.3} s a vehicle entered, {:.3} s since the last mark; entered {:.1}, gone out {:.1}, in the city {:.1}, waiting at the edge {:.1}",
                    (k + 1) as f64 * mark,
                    m.vs / m.entered,
                    (m.vs - last.vs) / (m.entered - last.entered),
                    m.entered,
                    m.out,
                    m.in_city,
                    m.waiting
                );
                last = *m;
            }
        }
    };
    println!("{minutes} min; micro's time in the city with walkers, by plan and mark:");
    let r = runs.len() as f64;
    let mut mean: [Vec<Mark>; 2] = [vec![Mark::default(); marks], vec![Mark::default(); marks]];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for (pi, plan) in run.iter().enumerate() {
            for (k, m) in plan.iter().enumerate() {
                let x = &mut mean[pi][k];
                x.vs += m.vs / r;
                x.entered += m.entered / r;
                x.out += m.out / r;
                x.in_city += m.in_city / r;
                x.waiting += m.waiting / r;
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
