//! Times the micro tier's walkers against the multi-rate clocks decision's sizing target of a
//! lens holding up to about 5k pedestrians in real time.
//!
//!     cargo run --release -p game --example crowd -- [layout [walkers [density [seconds]]]]
//!
//! Walkers run the social force model on the game's pedestrian defaults, at the game's micro
//! step. `layout` is `plaza` (default), a square whose side gives `density` walkers a square
//! metre (default 0.5), each walking to a goal drawn anywhere in it and drawing another on
//! arriving; or `corridor`, 4 m wide and as long as `density` needs (default 1), each walker
//! going to a point at one end and turning back for the other. Walkers start at rest, at least
//! 0.5 m apart, with desired speeds drawn from the pack's distribution. After 30 game seconds
//! to settle it times `seconds` game seconds (default 60) of steps, by their mean, 99th
//! percentile and worst. It gives the walkers' mean speed, how many of their steps were
//! stopped at a wall, and how many walkers ended outside the walls (none, while walls hold).
//! With `THREADS` set a step uses that many threads. The layouts, the goals and the start are a
//! probe's, not level content. At speed 1 a frame of 1/60 s owes a third of a 0.05 s step, so a
//! frame carries at most one; a step's time is then what walkers add to the frame that carries
//! it. Times vary by machine. Output is evidence about the engine, never about cities or crowds.

use std::time::Instant;

use game::{PedestrianDefaults, MICRO_STEP};
use sim_core::rng::SplitMix64;
use sim_core::social_force::Crowd;

const CORRIDOR_WIDTH: f64 = 4.0;
/// A walker within this of its goal has arrived.
const ARRIVED: f64 = 0.5;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let layout = args.first().map_or("plaza", String::as_str).to_owned();
    let num = |i: usize, default: f64| args.get(i).map_or(Ok(default), |a| a.parse::<f64>().map_err(|e| format!("{a}: {e}")));
    let walkers = num(1, 5000.0)? as usize;
    let density = num(2, if layout == "corridor" { 1.0 } else { 0.5 })?;
    let seconds = num(3, 60.0)?;
    let d = PedestrianDefaults::load(&pack::repo_root()?)?;
    let (set, p) = d.social_force;
    let mut crowd = Crowd::new(p, MICRO_STEP);
    if let Some(t) = std::env::var_os("THREADS") {
        crowd.set_threads(t.to_str().and_then(|t| t.parse().ok()).ok_or("THREADS must be a number")?);
    }
    let area = walkers as f64 / density;
    let (w, h) = match layout.as_str() {
        "plaza" => (area.sqrt(), area.sqrt()),
        "corridor" => (area / CORRIDOR_WIDTH, CORRIDOR_WIDTH),
        other => return Err(format!("layout {other}: plaza or corridor")),
    };
    for (a, b) in [([0.0, 0.0], [w, 0.0]), ([w, 0.0], [w, h]), ([w, h], [0.0, h]), ([0.0, h], [0.0, 0.0])] {
        crowd.add_wall(a, b);
    }
    let mut rng = SplitMix64::new(1);
    let inside = |rng: &mut SplitMix64| [rng.uniform(0.3, w - 0.3), rng.uniform(0.3, h - 0.3)];
    let corridor = layout == "corridor";
    let goal = |rng: &mut SplitMix64, x: [f64; 2]| {
        if corridor {
            [if x[0] < w / 2.0 { w - 1.0 } else { 1.0 }, rng.uniform(0.3, h - 0.3)]
        } else {
            inside(rng)
        }
    };
    // Rejection on a coarse grid of 0.5 m cells, one walker a cell at most.
    let (gx, gy) = ((w / 0.5) as usize + 1, (h / 0.5) as usize + 1);
    let mut taken = vec![false; gx * gy];
    let mut tries = 0;
    while crowd.len() < walkers {
        tries += 1;
        if tries > 100 * walkers {
            return Err(format!("could not place {walkers} walkers 0.5 m apart at {density} a square metre"));
        }
        let x = inside(&mut rng);
        let c = (x[1] / 0.5) as usize * gx + (x[0] / 0.5) as usize;
        if taken[c] {
            continue;
        }
        taken[c] = true;
        let g = goal(&mut rng, x);
        crowd.add_walker(x, d.desired_speed.draw(&mut rng), g);
    }
    println!("{} walkers on set {set}, a {layout} {w:.0} m by {h:.0} m ({density} a square metre), step {MICRO_STEP} s", crowd.len());
    let arrive = |crowd: &mut Crowd, rng: &mut SplitMix64| {
        for i in 0..crowd.len() {
            let (x, g) = (crowd.position(i), crowd.goal(i));
            if (x[0] - g[0]).hypot(x[1] - g[1]) < ARRIVED {
                let next = goal(rng, x);
                crowd.set_goal(i, next);
            }
        }
    };
    for _ in 0..(30.0 / MICRO_STEP) as usize {
        crowd.step();
        arrive(&mut crowd, &mut rng);
    }
    let held = crowd.held();
    let mut times = Vec::new();
    let mut speed = 0.0;
    for _ in 0..(seconds / MICRO_STEP) as usize {
        let t = Instant::now();
        crowd.step();
        times.push(t.elapsed().as_secs_f64() * 1e3);
        speed += (0..crowd.len()).map(|i| crowd.velocity(i)).map(|v| v[0].hypot(v[1])).sum::<f64>() / crowd.len() as f64;
        arrive(&mut crowd, &mut rng);
    }
    let outside = (0..crowd.len()).map(|i| crowd.position(i)).filter(|x| x[0] < 0.0 || x[0] > w || x[1] < 0.0 || x[1] > h).count();
    let held = crowd.held() - held;
    let n = times.len();
    let mean = times.iter().sum::<f64>() / n as f64;
    let mut sorted = times.clone();
    sorted.sort_by(f64::total_cmp);
    println!(
        "{n} steps over {seconds} game s: {mean:.2} ms on average, 99th percentile {:.2} ms, worst {:.2} ms; walkers' mean speed {:.2} m/s; {held} steps stopped at a wall, {outside} walkers outside the walls at the end",
        sorted[(n * 99 / 100).min(n - 1)],
        sorted[n - 1],
        speed / n as f64
    );
    Ok(())
}
