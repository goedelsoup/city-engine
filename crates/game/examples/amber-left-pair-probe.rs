//! When the two left-turners in micro's close conflicts with yield on amber
//! (`Game::set_yield_on_amber`) crossed their lines, in the starter city from empty at the busiest
//! hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1
//! (default 6), the lens with walkers. A close conflict is an arrival at a conflict point by the
//! other stream with a post-encroachment time under 1 s, from micro's log, and turns are noted as
//! the amber-conflict probe notes them. For each close conflict between two left-turners, from
//! micro's log of crossings, each one's last crossing of its line by then, it takes the state of
//! each one's line as it crossed it, green, amber or red, the first to use the point against the
//! second. Where one crossed on green and the other not, it takes whether the one off green was
//! first on the point; how long after its line's green ended it crossed, under 5 s, 5 to 5.5 s, 5.5
//! to 6 s, 6 to 7 s or 7 s or more; how long after its line's green began the one on green crossed,
//! under 1 s, 1 to 2 s, 2 to 4 s or 4 s or more; the speed of each as it crossed; the seconds from
//! the one off green crossing to the one on green; and the post-encroachment time, 0 (the first
//! still on the point), under 0.5 s, or 0.5 to 1 s. It prints, for each seed and on the mean over
//! them, the close conflicts, those between two left-turners, those by the line states, and of
//! those with one on green and one off it, the one off green first, by when each crossed, by
//! post-encroachment time, and the mean speeds and seconds between the crossings.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example amber-left-pair-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const LIGHTS: [&str; 3] = ["green", "amber", "red"];
const AFTER_END: [&str; 5] = ["under 5 s", "5 to 5.5 s", "5.5 to 6 s", "6 to 7 s", "7 s or more"];
const AFTER_START: [&str; 4] = ["under 1 s", "1 to 2 s", "2 to 4 s", "4 s or more"];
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

/// The bin `x` falls in, by the upper bounds `edges`, or the last past them.
fn bin(x: f64, edges: &[f64]) -> usize {
    edges.iter().position(|&e| x < e).unwrap_or(edges.len())
}

/// One run: close conflicts, those between two left-turners, and those by the line states, by
/// when each crossed in its line's cycle, by post-encroachment time, with speeds and the
/// seconds between the crossings summed.
#[derive(Default, Clone, Copy)]
struct Run {
    close: f64,
    pairs: f64,
    lights: [[f64; 3]; 3],
    split: f64,
    off_first: f64,
    after_end: [f64; 5],
    after_start: [f64; 4],
    pets: [f64; 3],
    v_off: f64,
    v_on: f64,
    between: f64,
}

fn add(a: &mut Run, b: &Run, f: f64) {
    a.close += b.close * f;
    a.pairs += b.pairs * f;
    for i in 0..3 {
        a.pets[i] += b.pets[i] * f;
        for j in 0..3 {
            a.lights[i][j] += b.lights[i][j] * f;
        }
    }
    a.split += b.split * f;
    a.off_first += b.off_first * f;
    for i in 0..5 {
        a.after_end[i] += b.after_end[i] * f;
    }
    for i in 0..4 {
        a.after_start[i] += b.after_start[i] * f;
    }
    a.v_off += b.v_off * f;
    a.v_on += b.v_on * f;
    a.between += b.between * f;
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
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut run = Run::default();
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        g.set_yield_on_amber(true);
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
        let m = g.lens().micro();
        let log = m.log();
        let left = |id: u64, l: LaneId| turned.get(&(id, l)) == Some(&0);
        // Each vehicle's crossings of each lane's line, in order: when, its light, 0 green, 1
        // amber, 2 red, and its speed.
        let mut crossed: HashMap<_, Vec<_>> = HashMap::new();
        for c in &log.crossings {
            crossed.entry((c.vehicle, c.lane)).or_default().push((c.t, if c.on_red { 2 } else { usize::from(c.on_amber) }, c.v));
        }
        // A vehicle's last crossing of a lane's line by `t`.
        let before = |id: u64, l: LaneId, t: f64| crossed.get(&(id, l)).and_then(|v| v.iter().rev().find(|x| x.0 <= t + 1e-9).copied());
        for c in log.conflicts.iter().filter(|c| c.pet < 1.0) {
            run.close += 1.0;
            let ((f, fl), (s, sl)) = ((c.first, c.lanes.0), (c.second, c.lanes.1));
            if !(left(f, fl) && left(s, sl)) {
                continue;
            }
            let (Some((ft, fs, fv)), Some((st, ss, sv)), Some(fline), Some(sline)) =
                (before(f, fl, c.t), before(s, sl, c.t), m.stop_line(fl), m.stop_line(sl))
            else {
                continue;
            };
            run.pairs += 1.0;
            run.lights[fs][ss] += 1.0;
            if (fs == 0) == (ss == 0) {
                continue;
            }
            // The one that crossed off green and the one on green: when, its line and speed.
            let ((ot, ol, ov), (nt, nl, nv)) =
                if fs != 0 { ((ft, fline, fv), (st, sline, sv)) } else { ((st, sline, sv), (ft, fline, fv)) };
            run.split += 1.0;
            run.off_first += f64::from(u8::from(fs != 0));
            run.after_end[bin(ol.since_green_end(ot), &[5.0, 5.5, 6.0, 7.0])] += 1.0;
            let u = (nt - nl.offset).rem_euclid(nl.cycle);
            let (start, _) = nl.green_before(u);
            run.after_start[bin((u - start).rem_euclid(nl.cycle), &[1.0, 2.0, 4.0])] += 1.0;
            run.pets[if c.pet <= 0.0 { 0 } else { bin(c.pet, &[0.5]) + 1 }] += 1.0;
            run.v_off += ov;
            run.v_on += nv;
            run.between += nt - ot;
        }
        runs.push(run);
    }
    let show = |x: &Run| {
        let n = x.split.max(1e-9);
        println!("    close conflicts {:.1}; between two left-turners {:.1}", x.close, x.pairs);
        for (i, ln) in LIGHTS.iter().enumerate() {
            println!("      the first on {ln}: the second on {}", list(&LIGHTS, &x.lights[i]));
        }
        println!("      one on green and one off it {:.1}: the one off green first {:.1}", x.split, x.off_first);
        println!("        the one off green after its green ended: {}", list(&AFTER_END, &x.after_end));
        println!("        the one on green after its green began: {}", list(&AFTER_START, &x.after_start));
        println!("        by post-encroachment time: {}", list(&PETS, &x.pets));
        println!(
            "        mean speed crossing, off green {:.1} m/s, on green {:.1} m/s; mean seconds from the one off green crossing to the other {:.2}",
            x.v_off / n,
            x.v_on / n,
            x.between / n
        );
    };
    println!("{minutes} min, yield on amber; micro's close conflicts between two left-turners, by when each crossed:");
    let r = runs.len() as f64;
    let mut mean = Run::default();
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        add(&mut mean, run, 1.0 / r);
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
