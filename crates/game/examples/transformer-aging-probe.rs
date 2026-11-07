//! The starter city's distribution transformers aging, as the game places them: one serving
//! each block (`Game::transformers`), each serving trip ends at the steady load of the gameplay
//! default as the city is founded, and one serving none at no load, with its own loss ratio
//! drawn over the pack's range, its hottest-spot temperature from IEEE C57.91's ultimate rises
//! and its insulation aging by F_AA. It prints the spread of hottest-spot temperature, F_AA and
//! years to consume one normal life over those serving trip ends, then sweeps the steady load
//! from 0.5 to 1.3 of rating at both ends of the loss ratio's range, to show what the load
//! default moves.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example transformer-aging-probe

use game::{Game, PowerDefaults, Transformer};

fn main() {
    let root = pack::repo_root().expect("repo root");
    let game = Game::load(&root).expect("starter city");
    let p = PowerDefaults::load(&root).expect("power defaults");
    let ts: Vec<Transformer> = game.transformers(&p).into_iter().filter(|t| t.load > 0.0).collect();
    let normal = p.aging.life / (365.25 * 86_400.0);
    println!(
        "{} and {}: {} transformers serving trip ends at {} of rating, {} °C ambient; R from {} to {}; normal life {normal:.2} yr at {} °C",
        p.sets[0],
        p.sets[1],
        ts.len(),
        p.load,
        p.thermal.ambient,
        p.r.0,
        p.r.1,
        p.aging.reference
    );
    let span = |f: fn(&Transformer) -> f64| {
        let v: Vec<f64> = ts.iter().map(f).collect();
        (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max))
    };
    let (h, f, y) = (span(Transformer::hot_spot), span(Transformer::aging_factor), span(Transformer::life_years));
    println!(
        "the city: hottest spot {:.1} to {:.1} °C, F_AA {:.3} to {:.3}, one normal life in {:.0} to {:.0} yr",
        h.0, h.1, f.0, f.1, y.0, y.1
    );
    println!("load   hottest spot °C (R {} | {})   F_AA        years to one normal life", p.r.0, p.r.1);
    for k in [0.5, 0.6, 0.7, 0.8, 0.85, 0.9, 1.0, 1.1, 1.2, 1.3] {
        let at = |r: f64| {
            let t = Transformer { load: k, r, ..ts[0].clone() };
            (t.hot_spot(), t.aging_factor(), t.life_years())
        };
        let (lo, hi) = (at(p.r.0), at(p.r.1));
        println!("{k:4.2}   {:6.1} | {:6.1}              {:7.3} | {:7.3}   {:8.1} | {:8.1}", lo.0, hi.0, lo.1, hi.1, lo.2, hi.2);
    }
}
