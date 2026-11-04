//! Where micro's overlapping vehicles come from when keeping a junction clear, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): for each of
//! `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers, as the level
//! has it, and any-lane turns, an off-by-default trial in which a turn may enter any through lane
//! of the street it turns onto. The plans are keeping clear, an off-by-default trial in which a
//! vehicle that can still stop comfortably holds at its line while the lane past it has no room at
//! its start, its rearmost vehicle's rear near the start and that vehicle all but standing; and
//! keeping clear by rest, an off-by-default refinement in which the room is judged by where that
//! rear would come to rest braking at the vehicle's own b. Each step, each vehicle micro finds
//! behind the vehicle ahead of it by a gap under zero is counted; for the first step of each
//! such pair, the probe names, for the vehicle behind, the lane across its link it is on, how far
//! short of its lane's end, its speed, how long it has stood under 1 m/s, how it came onto its
//! link, and its last lane change within 10 s, from which lane across its link and how long
//! before; and for the vehicle ahead, whether it is on the same lane, the lane across its link it is
//! on, where its rear is along that lane, its speed, and how it came onto its link and how long
//! before. It prints, for each seed and on the mean over them, by plan, the vehicle-steps and pairs
//! with a gap under zero and the least gap; and each pair, by seed.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example overlap-probe -- [minutes] [seeds]

use std::collections::{HashMap, HashSet};

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::network::{LaneGraph, LinkId};

const PLANS: [&str; 2] = ["keeping clear", "keeping clear by rest"];
const LANES: [&str; 3] = ["kerb lane", "inner lane", "pocket"];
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

/// One plan's run: vehicle-steps and pairs with a gap under zero, and the least gap.
#[derive(Clone, Copy)]
struct Run {
    steps: f64,
    pairs: f64,
    least: f64,
}

impl Default for Run {
    fn default() -> Self {
        Run { steps: 0.0, pairs: 0.0, least: f64::INFINITY }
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
    city.grid.any_lane_turns = true;
    let p = PedestrianDefaults::load(&root)?;
    let mut runs = Vec::new();
    let mut lines = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [Run::default(); 2];
        for (plan, run) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_keep_clear(true);
            g.set_keep_clear_rest(plan == 1);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            let gr = g.lens().micro().graph().clone();
            let mut was: HashMap<u64, LinkId> = HashMap::new();
            // Each vehicle's last move from link to link: the time, the link it left and its turn.
            let mut moved: HashMap<u64, (f64, LinkId, usize)> = HashMap::new();
            // Since when each vehicle has stood under 1 m/s.
            let mut stood: HashMap<u64, f64> = HashMap::new();
            let mut before: HashSet<(u64, u64)> = HashSet::new();
            // Each vehicle's last lane change: the time and the lane across its link it left.
            let mut changed: HashMap<u64, (f64, usize)> = HashMap::new();
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let t = m.time();
                for &(id, from, ..) in m.changed_lanes() {
                    changed.insert(id, (t, gr.lane(from).index));
                }
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&from) = was.get(&v.id) {
                        if from != l {
                            moved.insert(v.id, (t, from, turn(&gr, from, l)));
                        }
                    }
                    now_on.insert(v.id, l);
                    if v.v < 1.0 {
                        stood.entry(v.id).or_insert(t);
                    } else {
                        stood.remove(&v.id);
                    }
                }
                was = now_on;
                let came = |id: u64| match moved.get(&id) {
                    Some(&(at, from, tn)) => format!("{} from link {} {:.1} s before", TURNS[tn], from.0, t - at),
                    None => "not seen onto its link".to_string(),
                };
                let change = |id: u64| match changed.get(&id) {
                    Some(&(at, from)) if t - at <= 10.0 => format!("changed lane from the {} {:.2} s before", LANES[from.min(2)], t - at),
                    _ => "no lane change in 10 s".to_string(),
                };
                let mut now = HashSet::new();
                for &(id, lead, gap) in m.close_gaps().iter().filter(|c| c.2 < 0.0) {
                    run.steps += 1.0;
                    run.least = run.least.min(gap);
                    now.insert((id, lead));
                    if before.contains(&(id, lead)) {
                        continue;
                    }
                    run.pairs += 1.0;
                    let (Some(f), Some(a)) = (m.vehicle(id), m.vehicle(lead)) else {
                        continue;
                    };
                    let (fl, al) = (gr.lane(f.lane), gr.lane(a.lane));
                    lines.push(format!(
                        "  seed {seed}, {}: at {t:.1} s, gap {gap:.2} m; behind on the {} of link {}, {:.1} m short of its end at {:.1} m/s, \
                         stood {:.1} s, came on {}, {}; ahead {} lane, on the {} of link {}, rear {:.1} m along at {:.1} m/s, came on {}",
                        PLANS[plan],
                        LANES[fl.index.min(2)],
                        fl.link.0,
                        gr.lane_length(f.lane) - f.s,
                        f.v,
                        stood.get(&id).map_or(0.0, |&s| t - s),
                        came(id),
                        change(id),
                        if f.lane == a.lane { "on the same" } else { "on another" },
                        LANES[al.index.min(2)],
                        al.link.0,
                        a.s - a.driver().length,
                        a.v,
                        came(lead)
                    ));
                }
                before = now;
            }
        }
        runs.push(by_plan);
    }
    let show = |c: &[Run; 2]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let x = &c[pi];
            let least = if x.least.is_finite() { format!("{:.2} m", x.least) } else { "none".to_string() };
            println!("   {pn}: vehicle-steps with a gap under zero {:.1}, pairs {:.1}, least gap {least}", x.steps, x.pairs);
        }
    };
    println!("{minutes} min; micro's gaps under zero with any-lane turns, by plan:");
    let r = runs.len() as f64;
    let mut mean = [Run::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            mean[k].steps += run[k].steps / r;
            mean[k].pairs += run[k].pairs / r;
            mean[k].least = mean[k].least.min(run[k].least);
        }
    }
    println!("  mean (least gap over every seed):");
    show(&mean);
    println!("  each pair with a gap under zero:");
    for l in &lines {
        println!("{l}");
    }
    Ok(())
}
