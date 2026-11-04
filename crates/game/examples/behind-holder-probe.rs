//! What stands behind the vehicles that hold back to let one in, in the starter city from empty at
//! the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds
//! from 1 (default 8), the lens with walkers, as the level has it, letting in as the game has it,
//! and the whole city in view. Each step it reads the vehicles micro held back, and sorts each by
//! whether it stands, below 0.1 m/s, and if so whether the vehicle ahead of it in its lane moves,
//! stands, or there is none; it adds the step to the holder, and to each vehicle behind it in its
//! lane, nearest first, standing without a break, counting a vehicle once a step behind the
//! nearest holder ahead of it. It prints, for each seed and on the mean over them, the holders'
//! vehicle-seconds and those standing behind them by kind.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example behind-holder-probe -- [minutes] [seeds]

use std::collections::{HashMap, HashSet};

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};

const KINDS: [&str; 4] = ["standing, the one ahead moving", "standing, the one ahead standing", "standing, none ahead", "moving"];

/// One seed's run: by kind of holder, the holders' vehicle-seconds and those standing behind them.
#[derive(Clone, Copy, Default)]
struct Run {
    holders: [f64; 4],
    behind: [f64; 4],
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
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            if m.letting_in().is_empty() {
                continue;
            }
            // Each lane's vehicles, front first, as (id, s, v).
            let mut lanes: HashMap<_, Vec<(u64, f64, f64)>> = HashMap::new();
            for v in m.vehicles() {
                lanes.entry(v.lane).or_default().push((v.id, v.s, v.v));
            }
            for l in lanes.values_mut() {
                l.sort_by(|a, b| b.1.total_cmp(&a.1));
            }
            // Holders rear first in their lane, so a vehicle behind two counts to the nearer, and
            // no holder counts as standing behind another.
            let mut held: Vec<(sim_core::network::LaneId, usize)> = m
                .letting_in()
                .iter()
                .filter_map(|&(h, _)| {
                    let lane = m.vehicle(h)?.lane;
                    Some((lane, lanes[&lane].iter().position(|x| x.0 == h)?))
                })
                .collect();
            held.sort_by_key(|&(l, k)| (l.0, std::cmp::Reverse(k)));
            held.dedup();
            let mut counted: HashSet<u64> = m.letting_in().iter().map(|&(h, _)| h).collect();
            for (lane, k) in held {
                let q = &lanes[&lane];
                let (_, _, v) = q[k];
                let kind = if v >= 0.1 {
                    3
                } else {
                    match k.checked_sub(1).map(|j| q[j].2) {
                        Some(a) if a >= 0.1 => 0,
                        Some(_) => 1,
                        None => 2,
                    }
                };
                run.holders[kind] += MICRO_STEP;
                for &(id, _, v) in &q[k + 1..] {
                    if v >= 0.1 || !counted.insert(id) {
                        break;
                    }
                    run.behind[kind] += MICRO_STEP;
                }
            }
        }
        runs.push(run);
    }
    let show = |x: &Run| {
        for (k, n) in KINDS.iter().enumerate() {
            println!("   holder {n}: holders {:.1}, standing behind {:.1}", x.holders[k], x.behind[k]);
        }
    };
    println!("{minutes} min; vehicle-seconds of holders and those standing behind them, with walkers and letting in, by kind of holder:");
    let r = runs.len() as f64;
    let mut mean = Run::default();
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..4 {
            mean.holders[k] += run.holders[k] / r;
            mean.behind[k] += run.behind[k] / r;
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
