//! Which vehicles meet in micro's close conflicts, as the level has it and with yield on amber
//! (`Game::set_yield_on_amber`), in the starter city from empty at the busiest hour over
//! `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6),
//! the lens with walkers. A close conflict is an arrival at a conflict point by the other stream
//! with a post-encroachment time under 1 s, from micro's log. Each vehicle's turn at the junction,
//! left, straight on or right as the link probe numbers them, is noted as it goes from one link
//! on to the next. Each close conflict is sorted by the turns of the first vehicle to use the
//! point and the second; and those with one left-turner, by whether it was first or second, and,
//! by micro's log of crossings, by the state of the left-turner's line and of the other's as each
//! crossed it, green, amber or red, with their speeds then, and by post-encroachment time, 0 (the
//! first still on the point), under 0.5 s, or 0.5 to 1 s. It also counts left-turners that
//! crossed their line on amber. It prints, for each seed and on the mean over them, by plan, the
//! close conflicts, those by the two turns, those with one left-turner by its place and the line
//! states of it and the other, by post-encroachment time, the mean speed of each as it crossed,
//! and the left-turners crossing on amber.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example amber-conflict-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const PLANS: [&str; 2] = ["as the level has it", "yield on amber"];
const TURNS: [&str; 4] = ["left", "straight on", "right", "unknown"];
const LIGHTS: [&str; 3] = ["green", "amber", "red"];
const PETS: [&str; 3] = ["0 s", "under 0.5 s", "0.5 to 1 s"];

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

/// One plan's run: close conflicts, by the turns of the first and the second; with one
/// left-turner, by whether it was first, by its light and the other's, and by
/// post-encroachment time, with their speeds summed; and left-turners crossing on amber.
#[derive(Default, Clone, Copy)]
struct Run {
    close: f64,
    turns: [[f64; 4]; 4],
    left_first: f64,
    lights: [[f64; 3]; 3],
    pets: [f64; 3],
    v_left: f64,
    v_other: f64,
    amber_lefts: f64,
}

fn add(a: &mut Run, b: &Run, f: f64) {
    a.close += b.close * f;
    a.left_first += b.left_first * f;
    for i in 0..4 {
        for j in 0..4 {
            a.turns[i][j] += b.turns[i][j] * f;
        }
    }
    for i in 0..3 {
        a.pets[i] += b.pets[i] * f;
        for j in 0..3 {
            a.lights[i][j] += b.lights[i][j] * f;
        }
    }
    a.v_left += b.v_left * f;
    a.v_other += b.v_other * f;
    a.amber_lefts += b.amber_lefts * f;
}

fn list(names: &[&str], values: &[f64]) -> String {
    names.iter().zip(values).map(|(n, v)| format!("{n} {v:.1}")).collect::<Vec<_>>().join(", ")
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
    let mut runs: Vec<[Run; 2]> = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [Run::default(); 2];
        for (plan, run) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            g.set_yield_on_amber(plan == 1);
            // Each vehicle's lane on the last step, and the turn it made from each lane it left.
            let mut lane_was: HashMap<u64, LaneId> = HashMap::new();
            let mut turned: HashMap<(u64, LaneId), usize> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let gr = m.graph();
                for v in m.vehicles() {
                    if let Some(&was) = lane_was.get(&v.id) {
                        let (a, b) = (gr.lane(was).link, gr.lane(v.lane).link);
                        if a != b {
                            turned.insert((v.id, was), turn(gr, a, b));
                        }
                    }
                    lane_was.insert(v.id, v.lane);
                }
            }
            let log = g.lens().micro().log();
            let turn_of = |id: u64, l: LaneId| turned.get(&(id, l)).copied().unwrap_or(3);
            // Each vehicle's crossing of each lane's line: its light, 0 green, 1 amber, 2 red,
            // and its speed.
            let crossed: HashMap<_, _> =
                log.crossings.iter().map(|c| ((c.vehicle, c.lane), (if c.on_red { 2 } else { usize::from(c.on_amber) }, c.v))).collect();
            run.amber_lefts = log.crossings.iter().filter(|c| c.on_amber && !c.on_red && turn_of(c.vehicle, c.lane) == 0).count() as f64;
            for c in log.conflicts.iter().filter(|c| c.pet < 1.0) {
                run.close += 1.0;
                let (a, b) = (turn_of(c.first, c.lanes.0), turn_of(c.second, c.lanes.1));
                run.turns[a][b] += 1.0;
                if (a == 0) == (b == 0) {
                    continue;
                }
                let ((lv, ll), (ov, ol)) =
                    if a == 0 { ((c.first, c.lanes.0), (c.second, c.lanes.1)) } else { ((c.second, c.lanes.1), (c.first, c.lanes.0)) };
                let (Some(&(ls, lspeed)), Some(&(os, ospeed))) = (crossed.get(&(lv, ll)), crossed.get(&(ov, ol))) else { continue };
                run.left_first += f64::from(u8::from(a == 0));
                run.lights[ls][os] += 1.0;
                run.v_left += lspeed;
                run.v_other += ospeed;
                let pb = if c.pet <= 0.0 {
                    0
                } else if c.pet < 0.5 {
                    1
                } else {
                    2
                };
                run.pets[pb] += 1.0;
            }
        }
        runs.push(by_plan);
    }
    let show = |c: &[Run; 2]| {
        for (plan, pn) in PLANS.iter().enumerate() {
            let x = &c[plan];
            println!("    {pn}: close conflicts {:.1}; left-turners crossing on amber {:.1}", x.close, x.amber_lefts);
            for (i, tn) in TURNS.iter().enumerate() {
                println!("      first {tn}: second {}", list(&TURNS, &x.turns[i]));
            }
            let sorted: f64 = x.pets.iter().sum();
            println!("      with one left-turner, {sorted:.1}: it first {:.1}", x.left_first);
            println!(
                "        by post-encroachment time: {}; mean speed crossing, the left-turner {:.1} m/s, the other {:.1} m/s",
                list(&PETS, &x.pets),
                x.v_left / sorted.max(1e-9),
                x.v_other / sorted.max(1e-9)
            );
            for (i, ln) in LIGHTS.iter().enumerate() {
                println!("        the left-turner on {ln}: the other on {}", list(&LIGHTS, &x.lights[i]));
            }
        }
    };
    println!("{minutes} min; micro's conflicts under 1 s of post-encroachment time, by turn and light:");
    let r = runs.len() as f64;
    let mut mean = [Run::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for plan in 0..2 {
            add(&mut mean[plan], &run[plan], 1.0 / r);
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
