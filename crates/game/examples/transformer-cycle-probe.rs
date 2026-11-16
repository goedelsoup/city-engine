//! The starter city's distribution transformers through a day: what driving each unit's load by
//! its block's trip ends hour by hour (`transformer-load-cycle` trip-ends-by-hour) changes
//! against the steady load the game runs (steady), and what drawing each unit's founding peak
//! from DOE's triangle (`transformer-peak-load-draw` doe-triangle) changes against DOE's
//! median. It prints the shape the city's trip ends give a day, its root-mean-square and mean
//! against the peak beside DOE's per-unit loads read around civic-infrastructure's pack; each
//! cycle's hottest spots, aging and units lost a year at the default peak, at the measured peak
//! mode and at both ends of the oil time constant's range; and the steady load that ages a unit
//! as the cycle does.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example transformer-cycle-probe

use game::{Game, LoadCycle, PeakDraw, PowerDefaults, Transformer};

fn served(ts: Vec<Transformer>) -> Vec<Transformer> {
    ts.into_iter().filter(|t| t.load > 0.0).collect()
}

fn span(ts: &[Transformer], f: impl Fn(&Transformer) -> f64) -> (f64, f64, f64) {
    let v: Vec<f64> = ts.iter().map(f).collect();
    let (lo, hi) = (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    (lo, v.iter().sum::<f64>() / v.len() as f64, hi)
}

/// The steady load whose F_AA is `t`'s aging factor, at `t`'s loss ratio, by bisection.
fn steady_equivalent(t: &Transformer) -> f64 {
    let target = t.aging_factor();
    let (mut lo, mut hi) = (0.0, 2.0);
    for _ in 0..60 {
        let k = 0.5 * (lo + hi);
        let f = Transformer { load: k, shape: None, ..t.clone() }.aging_factor();
        if f < target {
            lo = k;
        } else {
            hi = k;
        }
    }
    0.5 * (lo + hi)
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let p = PowerDefaults::load(&root)?;
    println!(
        "{} and {}: cycle {:?}, peak draw {:?}; peak {} of rating; R {} to {}; tau_TO {:.0} to {:.0} min, tau_W {:.0} min; \
         {} °C ambient, normal life {:.2} yr at {} °C",
        p.sets[0],
        p.sets[1],
        p.cycle,
        p.peak_draw,
        p.load,
        p.r.0,
        p.r.1,
        p.tau_oil.0 / 60.0,
        p.tau_oil.1 / 60.0,
        p.tau_winding / 60.0,
        p.thermal.ambient,
        p.aging.life / (365.25 * 86_400.0),
        p.aging.reference
    );
    println!(
        "read around the pack from {} at {:?}: DOE's triangle {} / {} / {} of rating, per-unit loads {} to {}, measured peak mode {}",
        p.node, p.tier, p.triangle[0], p.triangle[1], p.triangle[2], p.per_unit_load.0, p.per_unit_load.1, p.measured_peak_mode
    );
    let steady = served(game.transformers(&p));
    let cycled = served(game.transformers(&PowerDefaults { cycle: LoadCycle::TripEndsByHour, ..p.clone() }));
    let n = cycled.len();

    // The day's shape: the city's trip ends by hour over the served blocks, and each unit's own.
    let mut city = [0.0; 24];
    for t in &cycled {
        for (c, h) in city.iter_mut().zip(t.hours()) {
            *c += h;
        }
    }
    let busiest = city.iter().copied().fold(0.0, f64::max);
    println!("\nthe city's day over {n} served blocks, each hour's trip ends as a share of the busiest hour's:");
    for (h, c) in city.iter().enumerate() {
        println!("  {h:02}:00  {:5.3}  {}", c / busiest, "#".repeat((40.0 * c / busiest).round() as usize));
    }
    let rms = |h: &[f64; 24]| (h.iter().map(|x| x * x).sum::<f64>() / 24.0).sqrt();
    let mean = |h: &[f64; 24]| h.iter().sum::<f64>() / 24.0;
    let peak = |h: &[f64; 24]| h.iter().copied().fold(0.0, f64::max);
    println!("  city: RMS/peak {:.3}, mean/peak {:.3}", rms(&city) / busiest, mean(&city) / busiest);
    let unit_rms = span(&cycled, |t| rms(&t.hours()) / peak(&t.hours()));
    let unit_mean = span(&cycled, |t| mean(&t.hours()) / peak(&t.hours()));
    println!(
        "  units: RMS/peak {:.3} to {:.3} (mean {:.3}), mean/peak {:.3} to {:.3} (mean {:.3})",
        unit_rms.0, unit_rms.2, unit_rms.1, unit_mean.0, unit_mean.2, unit_mean.1
    );
    println!(
        "  at a {} peak the units' mean load runs {:.3} to {:.3} of rating; DOE's annual per-unit loads run {} to {}",
        p.load,
        p.load * unit_mean.0,
        p.load * unit_mean.2,
        p.per_unit_load.0,
        p.per_unit_load.1
    );

    // Each cycle at each peak draw and at the measured mode.
    let report = |label: &str, ts: &[Transformer]| {
        let lost: f64 = ts.iter().map(|t| 1.0 / t.life_years()).sum();
        let (k, h, f, y) =
            (span(ts, |t| t.load), span(ts, Transformer::hot_spot), span(ts, Transformer::aging_factor), span(ts, Transformer::life_years));
        println!(
            "{label:<44} {:5.3} {:5.3} {:5.3}  {:6.1} {:6.1}  {:6.3} {:6.3}  {:7.0} {:7.0}  {:8.4}",
            k.0, k.1, k.2, h.0, h.2, f.0, f.2, y.0, y.2, lost
        );
    };
    println!(
        "\n{:<44} {:^17}  {:^13}  {:^13}  {:^15}  {:>8}",
        "trial", "peak lo mean hi", "hottest °C", "F lo hi", "life yr lo hi", "lost/yr"
    );
    report("steady, median", &steady);
    report("trip-ends-by-hour, median", &cycled);
    let tri = PowerDefaults { peak_draw: PeakDraw::DoeTriangle, ..p.clone() };
    report("steady, doe-triangle", &served(game.transformers(&tri)));
    report("trip-ends-by-hour, doe-triangle", &served(game.transformers(&PowerDefaults { cycle: LoadCycle::TripEndsByHour, ..tri })));
    let mode = PowerDefaults { load: p.measured_peak_mode, ..p.clone() };
    report(&format!("steady at the measured mode {}", p.measured_peak_mode), &served(game.transformers(&mode)));
    report(
        &format!("trip-ends-by-hour at the measured mode {}", p.measured_peak_mode),
        &served(game.transformers(&PowerDefaults { cycle: LoadCycle::TripEndsByHour, ..mode })),
    );
    for tau in [p.tau_oil.0, p.tau_oil.1] {
        let ts: Vec<Transformer> = cycled.iter().map(|t| Transformer { tau_oil: tau, ..t.clone() }).collect();
        report(&format!("trip-ends-by-hour, every tau_TO {:.0} min", tau / 60.0), &ts);
    }
    for k in [0.5, 0.7, 1.0, 1.3] {
        let ts: Vec<Transformer> = cycled.iter().map(|t| Transformer { load: k, ..t.clone() }).collect();
        report(&format!("trip-ends-by-hour, every unit peaking at {k}"), &ts);
    }

    // The steady load that ages as the cycle does.
    let eq = span(&cycled, steady_equivalent);
    println!("\nthe steady load aging a unit as its {} peak day does: {:.3} to {:.3} of rating, mean {:.3}", p.load, eq.0, eq.2, eq.1);
    let t = &cycled[0];
    let day = t.day().expect("a day");
    let (lo, hi) = (day.iter().copied().fold(f64::INFINITY, f64::min), day.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    let at = |m: usize| day[m];
    println!(
        "the first served unit (R {:.2}, tau_TO {:.0} min): hottest spot {lo:.1} to {hi:.1} °C over the day; at 06:00 {:.1}, 09:00 {:.1}, 12:00 {:.1}, 17:00 {:.1}, 21:00 {:.1}, 00:00 {:.1} °C",
        t.r,
        t.tau_oil / 60.0,
        at(6 * 60),
        at(9 * 60),
        at(12 * 60),
        at(17 * 60),
        at(21 * 60),
        at(0)
    );
    Ok(())
}
