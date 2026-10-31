//! The starter city's walkers over its first `minutes` of game time (default 60), on the game's
//! pedestrian defaults, at the lens's top speed: how many came in and left, how many crossings
//! they finished, how long they stood waiting at a kerb, how long a crossing took, and how many
//! stepped off, or reached the far kerb, against their crossing's signal. A crossing is late
//! when it ends after its green's amber and all-red, when the conflicting traffic is released.
//! Then the lens's micro vehicles beside the same city's with no walkers, run alongside: how many
//! crossed the end of a lane, how many of them drove over a crossing in use as they could no
//! longer stop, and their legs' mean speed, metres over seconds summed. A walker sees no vehicle.
//! SEED, if set, draws the lens's routes, in both cities, from another seed than the game's; the
//! walkers keep theirs.
//! A probe; output is evidence about the engine, never about cities or crowds.
//!
//!     cargo run --release -p game --example walk-probe -- [minutes]

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let seed = match std::env::var("SEED") {
        Ok(s) => Some(s.parse::<u64>().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => None,
    };
    let build = |city: &StarterCity| -> Result<Game, String> {
        let (micro, meso, macro_) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
        Ok(match seed {
            Some(s) => Game::with_seed(city, micro, &meso, &macro_, s),
            None => Game::new(city, micro, &meso, &macro_),
        })
    };
    let mut g = match seed {
        Some(_) => {
            let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
            let mut g = build(&StarterCity::parse(&text)?)?;
            g.set_walkers(&PedestrianDefaults::load(&root)?)?;
            g
        }
        None => Game::load(&root)?,
    };
    g.set_speed(LENS_MAX_SPEED);
    let mut alone = build(g.city())?;
    alone.set_speed(LENS_MAX_SPEED);
    let s = g.city().signals.clone();
    let (mut most, mut waiting_s) = (0usize, 0.0);
    let mut in_use_s = vec![0.0; g.walkers().ok_or("the game has no walkers")?.1.len()];
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        alone.frame(MICRO_STEP / LENS_MAX_SPEED);
        let (w, _) = g.walkers().ok_or("the game has no walkers")?;
        most = most.max(w.crowd().len());
        let n = (0..w.crowd().len()).filter(|&i| w.is_waiting(i)).count();
        waiting_s += n as f64 * MICRO_STEP;
        let mut on = vec![false; in_use_s.len()];
        for c in (0..w.crowd().len()).filter_map(|i| w.crossing(i)) {
            on[c] = true;
        }
        for (s, _) in in_use_s.iter_mut().zip(&on).filter(|(_, &o)| o) {
            *s += MICRO_STEP;
        }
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
    let mut share: Vec<f64> = in_use_s.iter().map(|s| s / (minutes * 60.0)).collect();
    share.sort_by(f64::total_cmp);
    println!(
        "share of the time a crossing is in use: {:.3} at the median, {:.3} at the most, {:.3} over all",
        share[share.len() / 2],
        share[share.len() - 1],
        share.iter().sum::<f64>() / share.len() as f64
    );
    for (name, g) in [("with walkers", &g), ("with none", &alone)] {
        let log = g.lens().micro().log();
        let (m, t) = log.legs.iter().fold((0.0, 0.0), |(m, t), l| (m + l.metres, t + l.seconds));
        println!(
            "micro {name}: {} lane ends crossed, {} over a crossing in use, {} legs at {:.2} m/s",
            log.crossings.len(),
            log.over_walkers,
            log.legs.len(),
            m / t
        );
        let v = g.lens().micro().vehicles();
        println!("  at the end, {} vehicles on micro, {} of them standing", v.len(), v.iter().filter(|v| v.v < 0.1).count());
    }
    Ok(())
}
