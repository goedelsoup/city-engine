//! Times the micro tier's walkers against the multi-rate clocks decision's sizing target of a
//! lens holding up to about 5k pedestrians in real time.
//!
//!     cargo run --release -p game --example crowd -- [layout [walkers [density [seconds]]]]
//!
//! Walkers run the social force model on the game's pedestrian defaults, at the game's micro
//! step, in a probe's crowd (`shared/plaza.rs`). `layout` is `plaza` (default), a square whose side gives `density` walkers a square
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

#[path = "shared/plaza.rs"]
mod plaza;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let layout = args.first().map_or("plaza", String::as_str).to_owned();
    let num = |i: usize, default: f64| args.get(i).map_or(Ok(default), |a| a.parse::<f64>().map_err(|e| format!("{a}: {e}")));
    let walkers = num(1, 5000.0)? as usize;
    let density = num(2, if layout == "corridor" { 1.0 } else { 0.5 })?;
    let seconds = num(3, 60.0)?;
    let d = PedestrianDefaults::load(&pack::repo_root()?)?;
    let mut p = plaza::Plaza::new(&d, &layout, walkers, density)?;
    if let Some(t) = std::env::var_os("THREADS") {
        p.crowd.set_threads(t.to_str().and_then(|t| t.parse().ok()).ok_or("THREADS must be a number")?);
    }
    let (set, w, h) = (&p.set, p.w, p.h);
    println!("{} walkers on set {set}, a {layout} {w:.0} m by {h:.0} m ({density} a square metre), step {MICRO_STEP} s", p.crowd.len());
    for _ in 0..(30.0 / MICRO_STEP) as usize {
        p.crowd.step();
        p.arrive();
    }
    let held = p.crowd.held();
    let mut times = Vec::new();
    let mut speed = 0.0;
    for _ in 0..(seconds / MICRO_STEP) as usize {
        let t = Instant::now();
        p.crowd.step();
        times.push(t.elapsed().as_secs_f64() * 1e3);
        speed += (0..p.crowd.len()).map(|i| p.crowd.velocity(i)).map(|v| v[0].hypot(v[1])).sum::<f64>() / p.crowd.len() as f64;
        p.arrive();
    }
    let outside = p.outside();
    let held = p.crowd.held() - held;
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
