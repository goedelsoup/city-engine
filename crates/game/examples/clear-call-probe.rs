//! Where micro's close conflicts come from once a junction is kept clear, beside the trials off
//! and any-lane turns alone, in the starter city from empty at the busiest hour over `minutes` of
//! game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan,
//! the lens with walkers, as the level has it. The plans are the trials off; any-lane turns, an
//! off-by-default trial in which a left turn may enter any through lane of the street to its left
//! and a right turn any of the street to its right; and any-lane turns with keeping clear, an
//! off-by-default trial in which a vehicle that can still stop comfortably holds at its line while
//! the lane past it has no room at its start. For each conflict micro logs under 1 s of
//! post-encroachment time, the probe names, for each of its two vehicles, the lane across its
//! approach it came from (the kerb lane, the inner lane or the pocket), its turn as the link probe
//! numbers them and the lane across the link it entered, and, for the turn it made, how long
//! before it crossed its line it last could still stop by the run's stop decision, and how far
//! short of the line and how fast it was then; and, as the conflict is logged, where the first stands: the
//! lane across its link it is on, how far along it, and its speed. Each step, each vehicle micro
//! finds less than 2 m behind the vehicle ahead of it is counted by what had happened: the one
//! ahead came onto the link by a turn in the last 3 s; or the vehicle did; or either changed lane
//! in the last 2 s; or the one ahead is on another lane, across a junction; or none of these.
//! It prints, for each seed and on the mean over them, by plan, the conflicts under 1 s and the
//! vehicle-steps less than 2 m behind by what had happened, with the smallest gap seen by each;
//! and each conflict, by seed.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example clear-call-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::network::{LaneGraph, LinkId};

const PLANS: [&str; 3] = ["trials off", "any-lane turns", "any-lane turns, keeping clear"];
const LANES: [&str; 3] = ["kerb lane", "inner lane", "pocket"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const HAD: [&str; 5] = ["behind one just turned in", "just turned in", "lane change", "across a junction", "none of these"];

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

/// A vehicle's move from link to link: the time, the link it left, its turn, the lane across the
/// link it entered, and its last step stoppable before: the time, how far short and its speed.
type Moved = (f64, LinkId, usize, usize, (f64, f64, f64));

/// One plan's run: conflicts under 1 s, and by what had happened the vehicle-steps less than
/// 2 m behind and the smallest gap seen.
#[derive(Clone, Copy)]
struct Run {
    conflicts: f64,
    close: [f64; 5],
    least: [f64; 5],
}

impl Default for Run {
    fn default() -> Self {
        Run { conflicts: 0.0, close: [0.0; 5], least: [f64::INFINITY; 5] }
    }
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
    let stop = micro_d.stop.1;
    let mut runs = Vec::new();
    let mut lines = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [Run::default(); 3];
        for (plan, run) in by_plan.iter_mut().enumerate() {
            let mut city = city.clone();
            city.grid.any_lane_turns = plan >= 1;
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_keep_clear(plan == 2);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            let gr = g.lens().micro().graph().clone();
            let mut was: HashMap<u64, LinkId> = HashMap::new();
            // Each vehicle's moves from link to link: the time, the link it left, its turn and the
            // lane across the link it entered.
            let mut moved: HashMap<u64, Vec<Moved>> = HashMap::new();
            let mut changed: HashMap<u64, f64> = HashMap::new();
            // Each vehicle's last step on its lane that it could still stop at its end: the time,
            // how far short and its speed.
            let mut stoppable: HashMap<u64, (f64, f64, f64)> = HashMap::new();
            let (mut logged, mut stood) = (0, Vec::new());
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let t = m.time();
                for &(id, ..) in m.changed_lanes() {
                    changed.insert(id, t);
                }
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&from) = was.get(&v.id) {
                        if from != l {
                            let last = stoppable.remove(&v.id).unwrap_or((f64::NAN, f64::NAN, f64::NAN));
                            moved.entry(v.id).or_default().push((t, from, turn(&gr, from, l), gr.lane(v.lane).index, last));
                        }
                    }
                    now_on.insert(v.id, l);
                    let d = gr.lane_length(v.lane) - v.s;
                    if stop.stopping_distance(v.v) <= d {
                        stoppable.insert(v.id, (t, d, v.v));
                    }
                }
                was = now_on;
                // Turned onto its link in the last 3 s.
                let turned_in = |id: u64| moved.get(&id).and_then(|x| x.last()).is_some_and(|&(at, _, tn, _, _)| tn != 1 && t - at <= 3.0);
                let lane_change = |id: u64| changed.get(&id).is_some_and(|&c| t - c <= 2.0);
                let lane_of: HashMap<u64, usize> = m.vehicles().iter().map(|v| (v.id, v.lane.0)).collect();
                for &(id, lead, gap) in m.close_gaps().iter().filter(|c| c.2 < 2.0) {
                    let h = if turned_in(lead) {
                        0
                    } else if turned_in(id) {
                        1
                    } else if lane_change(id) || lane_change(lead) {
                        2
                    } else if lane_of.get(&id) != lane_of.get(&lead) {
                        3
                    } else {
                        4
                    };
                    run.close[h] += 1.0;
                    run.least[h] = run.least[h].min(gap);
                }
                // Where the first of each new conflict under 1 s stands as it is logged.
                for c in &m.log().conflicts[logged..] {
                    if c.pet < 1.0 {
                        let at = m.vehicles().iter().find(|v| v.id == c.first).map_or("gone".to_string(), |v| {
                            format!("lane {} of its link, {:.1} m along, {:.1} m/s", gr.lane(v.lane).index, v.s, v.v)
                        });
                        stood.push(at);
                    }
                }
                logged = m.log().conflicts.len();
            }
            let log = g.lens().micro().log();
            for (c, at) in log.conflicts.iter().filter(|c| c.pet < 1.0).zip(&stood) {
                run.conflicts += 1.0;
                let name = |id: u64, lane| {
                    let from = gr.lane(lane).link;
                    let mv = moved.get(&id).and_then(|x| x.iter().filter(|m| m.1 == from && m.0 <= c.t + 1.0).next_back());
                    let a = LANES[gr.lane(lane).index.min(2)];
                    match mv {
                        Some(&(at, _, tn, into, (st, d, v))) => format!(
                            "{} from the {a} into lane {into}, last stoppable {:.2} s before, {d:.1} m short at {v:.1} m/s",
                            TURNS[tn],
                            at - st
                        ),
                        None => format!("from the {a}, not seen onto another link"),
                    }
                };
                lines.push(format!(
                    "  seed {seed}, {}: at {:.1} s, pet {:.2} s; first {}, standing on {at}; second {}",
                    PLANS[plan],
                    c.t,
                    c.pet,
                    name(c.first, c.lanes.0),
                    name(c.second, c.lanes.1)
                ));
            }
        }
        runs.push(by_plan);
    }
    let show = |c: &[Run; 3]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let x = &c[pi];
            let close: Vec<String> = HAD
                .iter()
                .enumerate()
                .map(|(h, hn)| {
                    if x.least[h].is_finite() {
                        format!("{hn} {:.1} (least {:.2} m)", x.close[h], x.least[h])
                    } else {
                        format!("{hn} {:.1}", x.close[h])
                    }
                })
                .collect();
            println!("   {pn}: conflicts under 1 s {:.1}; vehicle-steps less than 2 m behind: {}", x.conflicts, close.join(", "));
        }
    };
    println!("{minutes} min; micro's close conflicts and gaps, by plan:");
    let r = runs.len() as f64;
    let mut mean = [Run::default(); 3];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..3 {
            mean[k].conflicts += run[k].conflicts / r;
            for h in 0..5 {
                mean[k].close[h] += run[k].close[h] / r;
                mean[k].least[h] = mean[k].least[h].min(run[k].least[h]);
            }
        }
    }
    println!("  mean (smallest gaps over every seed):");
    show(&mean);
    println!("  each conflict under 1 s:");
    for l in &lines {
        println!("{l}");
    }
    Ok(())
}
