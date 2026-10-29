//! The starter city's walkers over its first `minutes` of game time (default 60), on the game's
//! pedestrian defaults, at the lens's top speed: how many came in and left, how many crossings
//! they finished, how long they stood waiting at a kerb, how long a crossing took, and how many
//! stepped off, or reached the far kerb, against their crossing's signal. A crossing is late
//! when it ends after its green's amber and all-red, when the conflicting traffic is released;
//! walkers and vehicles do not see each other, so a late walker meets no one. A probe; output is
//! evidence about the engine, never about cities or crowds.
//!
//!     cargo run --release -p game --example walk-probe -- [minutes]

use game::{Game, PedestrianDefaults, LENS_MAX_SPEED, MICRO_STEP};

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let mut g = Game::load(&root)?;
    g.set_speed(LENS_MAX_SPEED);
    let s = g.city().signals.clone();
    let (mut most, mut waiting_s) = (0usize, 0.0);
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let (w, _) = g.walkers().ok_or("the game has no walkers")?;
        most = most.max(w.crowd().len());
        let n = (0..w.crowd().len()).filter(|&i| w.is_waiting(i)).count();
        waiting_s += n as f64 * MICRO_STEP;
    }
    let (w, crossings) = g.walkers().unwrap();
    println!(
        "{minutes} min: {} walkers came in, {} left, {} on the walkway at the end, {most} at most",
        w.entered(),
        w.left(),
        w.crowd().len()
    );
    println!("{} crossings finished, {:.0} walker-seconds waiting at a kerb", w.log().len(), waiting_s);
    let walk = PedestrianDefaults::load(&root)?.walk;
    let (mut early, mut late, mut longest) = (0, 0, 0.0f64);
    for c in w.log() {
        let p = crossings[c.crossing].phase;
        let (start, end) = s.green(p);
        let at = c.start.rem_euclid(s.cycle);
        if !(at >= start - 1e-6 && at < start + walk + 1e-6) {
            early += 1;
        }
        let cycle_start = c.start - at;
        if c.end > cycle_start + end + s.amber + s.all_red {
            late += 1;
        }
        longest = longest.max(c.end - c.start);
    }
    let mut d: Vec<f64> = w.log().iter().map(|c| c.end - c.start).collect();
    d.sort_by(f64::total_cmp);
    let q = |q: f64| d[((d.len() - 1) as f64 * q) as usize];
    println!("a crossing takes {:.1} s at the median, {:.1} at the 90th percentile, {:.1} at the 99th", q(0.5), q(0.9), q(0.99));
    println!("crossings over a minute: {}", d.iter().filter(|&&t| t > 60.0).count());
    println!(
        "stepped off outside WALK: {early}; finished after the conflicting traffic's release: {late}; longest crossing {longest:.1} s"
    );
    Ok(())
}
