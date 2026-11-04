//! What the off-by-default trials do together with letting in, in the starter city from empty at
//! the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds
//! from 1 (default 8) and each plan, the lens with walkers, as the level has it, and the whole
//! city in view. The plans are letting in, the game's default; letting in with falling in, an
//! off-by-default trial in which a vehicle off course refused a lane nearer its course slows to
//! fall in behind that lane's rearmost vehicle ahead of its rear; letting in with any-lane turns,
//! an off-by-default trial in which a turn may enter any through lane of the street it turns
//! onto, and keeping clear, an off-by-default trial in which a vehicle does not enter a junction
//! it has no room beyond; and all three. Micro's log gives its missed turns, its conflicts under
//! 1 s of post-encroachment time, its crossings of a line on red and its smallest gap; a vehicle's
//! braking in a step is its loss of speed over the step, and a vehicle stands on a junction while
//! below 1 m/s within its own length of the start of a link not from a gate. It prints, for each
//! seed and on the mean over them, by plan: the vehicle-seconds in the city over the vehicles
//! entered, the vehicles entered and gone out, those counts, the hardest braking, and the
//! vehicle-seconds standing on a junction.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example trials-together-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};

const PLANS: [&str; 4] = ["letting in", "letting in and falling in", "letting in, any-lane turns and keeping clear", "all three"];

/// One plan's run: vehicle-seconds, entered, gone out, micro's misses, conflicts under 1 s,
/// crossings on red, smallest gap, hardest braking, and vehicle-seconds standing on a junction.
#[derive(Default, Clone, Copy)]
struct Row {
    vs: f64,
    entered: f64,
    out: f64,
    missed: f64,
    conflicts: f64,
    on_red: f64,
    min_gap: f64,
    hardest: f64,
    on_junction: f64,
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
    let gr = meso_city(&city, &meso_d, &macro_d, peak).graph().clone();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let mut runs: Vec<[Row; 4]> = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [Row::default(); 4];
        for (plan, r) in by_plan.iter_mut().enumerate() {
            let mut city = city.clone();
            city.grid.any_lane_turns = plan >= 2;
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_fall_in(plan % 2 == 1);
            g.set_keep_clear(plan >= 2);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            let mut speed: HashMap<u64, f64> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mut now = HashMap::new();
                for v in m.vehicles() {
                    if let Some(&before) = speed.get(&v.id) {
                        r.hardest = r.hardest.max((before - v.v) / m.dt());
                    }
                    now.insert(v.id, v.v);
                    let l = gr.lane(v.lane).link;
                    if v.s < v.driver().length && v.v < 1.0 && !edge(gr.link(l).from) {
                        r.on_junction += MICRO_STEP;
                    }
                }
                speed = now;
            }
            let l = g.lens();
            r.vs = l.vehicle_seconds();
            r.entered = l.entered();
            r.out = l.exited();
            let log = l.micro().log();
            r.missed = log.missed as f64;
            r.conflicts = log.conflicts.iter().filter(|c| c.pet < 1.0).count() as f64;
            r.on_red = log.crossings.iter().filter(|c| c.on_red).count() as f64;
            r.min_gap = log.min_gap;
        }
        runs.push(by_plan);
    }
    let show = |c: &[Row; 4]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let x = c[pi];
            println!(
                "   {pn}: {:.3} s a vehicle entered; entered {:.1}, gone out {:.1}; missed {:.2}, conflicts under 1 s {:.2}, crossings on red {:.2}, smallest gap {:.2} m, hardest braking {:.2} m/s², standing on a junction {:.1} vehicle-s",
                x.vs / x.entered,
                x.entered,
                x.out,
                x.missed,
                x.conflicts,
                x.on_red,
                x.min_gap,
                x.hardest,
                x.on_junction
            );
        }
    };
    println!("{minutes} min; micro with walkers, by plan:");
    let n = runs.len() as f64;
    let mut mean = [Row::default(); 4];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for (pi, x) in run.iter().enumerate() {
            let y = &mut mean[pi];
            y.vs += x.vs / n;
            y.entered += x.entered / n;
            y.out += x.out / n;
            y.missed += x.missed / n;
            y.conflicts += x.conflicts / n;
            y.on_red += x.on_red / n;
            y.min_gap += x.min_gap / n;
            y.hardest += x.hardest / n;
            y.on_junction += x.on_junction / n;
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
