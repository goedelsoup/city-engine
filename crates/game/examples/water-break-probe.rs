//! The starter city's water mains breaking as they age, as the game lays them: one main under
//! each block (`Game::mains`), each with its own a drawn over the pack's range, its rate grown by
//! Shamir and Howard's model. It prints the mains' kilometres and the spread of a, then, a decade
//! at a time over `years` if given, else 60, the city's breaks a year at the decade's start and
//! the breaks expected over it, with the main that breaks most.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example water-break-probe -- [years]

use game::{Game, WaterDefaults};

fn main() {
    let root = pack::repo_root().expect("repo root");
    let game = Game::load(&root).expect("starter city");
    let w = WaterDefaults::load(&root).expect("water defaults");
    let years: f64 = std::env::args().nth(1).map_or(60.0, |y| y.parse().expect("years"));
    let mains = game.mains(&w);
    let km: f64 = mains.iter().map(|m| m.km).sum();
    let a = |f: fn(f64, f64) -> f64| mains.iter().map(|m| m.rate.a).reduce(f).unwrap();
    println!(
        "{}: {} mains, {km:.2} km, laid at {} breaks/km/yr and {} yr old; a from {:.4} to {:.4} /yr (range {} to {})",
        w.set,
        mains.len(),
        w.initial,
        w.age,
        a(f64::min),
        a(f64::max),
        w.a.0,
        w.a.1
    );
    let mut from = 0.0;
    while from < years {
        let to = (from + 10.0).min(years);
        let rate: f64 = mains.iter().map(|m| m.rate_in(from)).sum();
        let breaks: Vec<f64> = mains.iter().map(|m| m.breaks(from, to)).collect();
        let (worst, most) = breaks.iter().enumerate().max_by(|x, y| x.1.total_cmp(y.1)).unwrap();
        println!(
            "years {from:>2} to {to:>2}: {rate:8.3} breaks/yr at the start, {:9.2} over the span; most in main {worst} (a {:.4}): {most:.2}",
            breaks.iter().sum::<f64>(),
            mains[worst].rate.a
        );
        from = to;
    }
}
