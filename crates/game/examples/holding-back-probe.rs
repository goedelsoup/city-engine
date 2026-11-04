//! Who holds back to let a vehicle in, and whether it gets in, in the starter city from empty at
//! the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds
//! from 1 (default 8), the lens with walkers, as the level has it, letting in as the game has it,
//! and the whole city in view. Each step it reads the vehicles micro held back and the one each
//! let in, and adds the step to the holder, by whether it stands, below 0.1 m/s, by whether the one
//! let in stands, and by how far that one's front is short of its lane's end, under 20 m, 20 to
//! 60 m or farther. It follows each vehicle let in from the first step one holds back for it: it
//! gets in if it changes lane on its link, and goes on if it leaves that link in the lane it had,
//! and the holding for it, in vehicle-seconds, is counted to that outcome. It prints, for each
//! seed and on the mean over them, the holders' vehicle-seconds by kind, the vehicles let in by
//! outcome, and the holding each outcome took.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example holding-back-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};

const FAR: [&str; 3] = ["under 20 m", "20 to 60 m", "farther"];
const STATE: [&str; 2] = ["standing", "moving"];
const OUTCOME: [&str; 3] = ["got in", "went on", "still beside at the end"];

/// One seed's run: holders' vehicle-seconds by the holder's state, the one let in's state and its
/// distance; vehicles let in and their holding by outcome.
#[derive(Clone, Copy, Default)]
struct Run {
    held: [[[f64; 3]; 2]; 2],
    count: [f64; 3],
    holding: [f64; 3],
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
        let mut run = Run::default();
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let gr = g.lens().micro().graph().clone();
        // Each vehicle let in and not yet settled: the lane it had and the holding so far.
        let mut open: HashMap<u64, (sim_core::network::LaneId, f64)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            open.retain(|id, (lane, holding)| {
                let outcome = match m.vehicle(*id) {
                    Some(v) if v.lane == *lane => return true,
                    Some(v) if gr.lane(v.lane).link == gr.lane(*lane).link => 0,
                    _ => 1,
                };
                run.count[outcome] += 1.0;
                run.holding[outcome] += *holding;
                false
            });
            for &(holder, c) in m.letting_in() {
                let (Some(h), Some(v)) = (m.vehicle(holder), m.vehicle(c)) else { continue };
                let short = gr.lane_length(v.lane) - v.s;
                let far = if short < 20.0 {
                    0
                } else if short < 60.0 {
                    1
                } else {
                    2
                };
                run.held[usize::from(h.v >= 0.1)][usize::from(v.v >= 0.1)][far] += MICRO_STEP;
                open.entry(c).or_insert((v.lane, 0.0)).1 += MICRO_STEP;
            }
        }
        for (_, holding) in open.into_values() {
            run.count[2] += 1.0;
            run.holding[2] += holding;
        }
        runs.push(run);
    }
    let show = |x: &Run| {
        for (hs, hn) in STATE.iter().enumerate() {
            for (cs, cn) in STATE.iter().enumerate() {
                let by: Vec<String> = FAR.iter().enumerate().map(|(k, n)| format!("{n} {:.1}", x.held[hs][cs][k])).collect();
                println!("   holder {hn}, the one let in {cn}: {}", by.join(", "));
            }
        }
        let by: Vec<String> =
            OUTCOME.iter().enumerate().map(|(k, n)| format!("{n} {:.1} with holding {:.1}", x.count[k], x.holding[k])).collect();
        println!("   let in: {}", by.join("; "));
    };
    println!("{minutes} min; holders' vehicle-seconds with walkers and letting in, by the holder's state, the one let in's and its distance to its lane's end:");
    let r = runs.len() as f64;
    let mut mean = Run::default();
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for a in 0..2 {
            for b in 0..2 {
                for c in 0..3 {
                    mean.held[a][b][c] += run.held[a][b][c] / r;
                }
            }
        }
        for k in 0..3 {
            mean.count[k] += run.count[k] / r;
            mean.holding[k] += run.holding[k] / r;
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
