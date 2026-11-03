//! Why micro's vehicles cross their line on red with the reach trial, in the starter city from
//! empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens
//! route seeds from 1 (default 6) and each plan, the lens with walkers, stepped a frame at a
//! time, with yield on amber off or judging to reach. Each crossing of a line on red is counted
//! by whether its lane gives way, the seconds after the amber's end, its speed, and, on a lane
//! that gives way, its reach window as the probe reads it each frame from the vehicle's speed and
//! distance to the line: what it would have left of the amber at the line at the soonest it could
//! arrive. A crossing either never had that window in the amber, or had it close with the line
//! within its stopping distance, or close with the line beyond it. It prints, for each seed and
//! on the mean over them, by plan, the crossings on red on lanes that give way and not, those
//! after the all-red, their mean speed and seconds after the amber, and, on lanes that give way,
//! by how the window closed, the crossings and the mean distance and speed when it closed.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example amber-reach-red-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};

const PLANS: [&str; 2] = ["trials off", "yield on amber, to reach"];
const WINDOWS: [&str; 3] = ["never had a window", "closed within its stopping distance", "closed beyond it"];

/// One plan's run: crossings on red on lanes that give way `[0]` and not `[1]`, those after the
/// all-red, their summed speeds and seconds after the amber, and on lanes that give way, by
/// window, crossings and the summed distance and speed when it closed.
#[derive(Default, Clone, Copy)]
struct Run {
    red: [f64; 2],
    late: [f64; 2],
    speed: [f64; 2],
    after: [f64; 2],
    window: [f64; 3],
    dist: [f64; 3],
    v: [f64; 3],
}

fn add(a: &mut Run, b: &Run, f: f64) {
    for i in 0..2 {
        a.red[i] += b.red[i] * f;
        a.late[i] += b.late[i] * f;
        a.speed[i] += b.speed[i] * f;
        a.after[i] += b.after[i] * f;
    }
    for i in 0..3 {
        a.window[i] += b.window[i] * f;
        a.dist[i] += b.dist[i] * f;
        a.v[i] += b.v[i] * f;
    }
}

/// A vehicle's reach window on a lane that gives way, in the amber: open, or closed at a distance
/// and speed.
#[derive(Clone, Copy)]
enum Window {
    Open,
    Closed(f64, f64),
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
    let stop = meso_d.amber.1;
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut by_plan = [Run::default(); 2];
        for (plan, run) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_yield_on_amber(plan == 1);
            g.set_yield_on_amber_reach(plan == 1);
            g.set_walkers(&p)?;
            g.set_speed(LENS_MAX_SPEED);
            // Each vehicle's reach window on its lane, keyed by vehicle and lane.
            let mut windows: HashMap<(u64, usize), Window> = HashMap::new();
            let mut seen = 0;
            let end = minutes * 60.0 - 1e-9;
            while g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let t = m.time();
                let (a, v0) = (m.idm().a, m.idm().v0);
                let reach = |d: f64, v: f64| {
                    let v0 = v0.max(v);
                    let t1 = (v0 - v) / a;
                    let d1 = v * t1 + 0.5 * a * t1 * t1;
                    if d <= d1 {
                        (-v + (v * v + 2.0 * a * d).sqrt()) / a
                    } else {
                        t1 + (d - d1) / v0
                    }
                };
                for v in m.vehicles() {
                    let (Some(line), Some(_)) = (m.stop_line(v.lane), m.yields_to(v.lane)) else { continue };
                    let since = line.since_green_end(t);
                    if line.is_green(t) || since >= line.amber {
                        continue;
                    }
                    let dist = m.graph().lane_length(v.lane) - v.s;
                    let left = line.amber - since - reach(dist, v.v);
                    let key = (v.id, v.lane.0);
                    match (windows.get(&key), left > 0.0) {
                        (None, true) => {
                            windows.insert(key, Window::Open);
                        }
                        (Some(Window::Open), false) => {
                            windows.insert(key, Window::Closed(dist, v.v));
                        }
                        _ => {}
                    }
                }
                let log = m.log();
                for c in &log.crossings[seen..] {
                    if !c.on_red {
                        continue;
                    }
                    let line = m.stop_line(c.lane).expect("a crossing has a line");
                    let gives = m.yields_to(c.lane).is_some();
                    let i = usize::from(!gives);
                    let after = line.since_green_end(c.t - MICRO_STEP) - line.amber;
                    run.red[i] += 1.0;
                    run.speed[i] += c.v;
                    run.after[i] += after;
                    if after >= 1.0 {
                        run.late[i] += 1.0;
                    }
                    if gives {
                        let (w, d, v) = match windows.get(&(c.vehicle, c.lane.0)) {
                            None => (0, 0.0, 0.0),
                            Some(Window::Open) => (2, 0.0, 0.0),
                            Some(&Window::Closed(d, v)) => (if stop.stopping_distance(v) > d { 1 } else { 2 }, d, v),
                        };
                        run.window[w] += 1.0;
                        run.dist[w] += d;
                        run.v[w] += v;
                    }
                }
                seen = log.crossings.len();
            }
        }
        runs.push(by_plan);
    }
    let show = |c: &[Run; 2]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let x = c[pi];
            println!("    {pn}:");
            for (i, kn) in ["giving way", "not giving way"].iter().enumerate() {
                let n = x.red[i].max(1e-9);
                println!(
                    "      {kn}: crossings on red {:.2}, after the all-red {:.2}, mean speed {:.2} m/s, mean {:.2} s after the amber",
                    x.red[i],
                    x.late[i],
                    x.speed[i] / n,
                    x.after[i] / n
                );
            }
            for (w, wn) in WINDOWS.iter().enumerate() {
                let n = x.window[w].max(1e-9);
                println!("      {wn}: {:.2}, when it closed {:.2} m out at {:.2} m/s", x.window[w], x.dist[w] / n, x.v[w] / n);
            }
        }
    };
    println!("{minutes} min; micro's crossings on red by plan:");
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
