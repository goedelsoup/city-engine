//! What peak load does to the starter city's distribution transformers as a whole, beside
//! civic-infrastructure's effect that peak-load aging raises SAIDI. Each transformer serving
//! trip ends (`Game::transformers`; one serving none carries nothing) consumes one normal life
//! of insulation in `life_years`; replaced new each time it does, the city loses the sum of
//! 1/`life_years` units a year. The probe sweeps
//! every transformer's steady load as trials, then holds the city's mean load at the gameplay
//! default and spreads the loads evenly about it, each trial a load plan and not a fit. The
//! pack holds no restoration time and no customers served by a unit, so the engine cannot form
//! SAIDI from units lost; the probe stops at units lost.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example transformer-load-probe

use game::{Game, PowerDefaults, Transformer};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let p = PowerDefaults::load(&root)?;
    let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
    let e = ci.effects.iter().find(|e| e.id == "peak-load-aging-raises-saidi").ok_or("no peak-load-aging-raises-saidi")?;
    println!("civic-infrastructure's peak load aging effect on SAIDI: {:?}, tier {:?}", e.sign, e.tier);
    let base: Vec<Transformer> = game.transformers(&p).into_iter().filter(|t| t.load > 0.0).collect();
    let n = base.len();
    let report = |label: String, ts: &[Transformer]| {
        let lost: f64 = ts.iter().map(|t| 1.0 / t.life_years()).sum();
        let hottest = ts.iter().map(Transformer::hot_spot).fold(f64::NEG_INFINITY, f64::max);
        let worn = ts.iter().filter(|t| t.life_used(20.0) >= 1.0).count();
        println!("{label:<34} {lost:12.4} {hottest:10.1} {worn:6} of {n}");
    };
    println!("{n} transformers serving trip ends, default load {} of rating", p.load);
    println!("{:<34} {:>12} {:>10} {:>12}", "trial", "units a year", "hottest °C", "worn by 20 yr");
    for k in [0.6, 0.7, 0.8, p.load, 0.9, 1.0, 1.1, 1.2] {
        let ts: Vec<Transformer> = base.iter().map(|t| Transformer { load: k, ..t.clone() }).collect();
        report(format!("every unit at {k}"), &ts);
    }
    for d in [0.1, 0.2, 0.3] {
        let ts: Vec<Transformer> = base
            .iter()
            .enumerate()
            .map(|(i, t)| Transformer { load: p.load + d * (2.0 * (i as f64 + 0.5) / n as f64 - 1.0), ..t.clone() })
            .collect();
        report(format!("mean {}, spread evenly ±{d}", p.load), &ts);
    }
    Ok(())
}
