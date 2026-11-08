//! What road noise the starter city's dwellings hear at their façades, and what it does to their
//! risk of ischaemic heart disease, as development grows the city (`Game::block_lden`). It
//! prints the façades' distances from each way's traffic, then each block's dwellings, the
//! day–evening–night level at the façade on each side and at its most exposed, and the relative
//! risk there by urban-environment-health's effect; then, round by round as the viewer's `B` runs
//! development with the city's workers grown from outside, the city's dwellings, the level its
//! average dwelling hears, the loudest block's, and the risk over its dwellings. Every vehicle is
//! a light one rolling at the micro set's v0, a weekday stands for every day, and the city's
//! streets stay as they are.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example noise-exposure-probe -- [rounds]

use game::{BlockLden, DevelopmentDefaults, Game, MacroDefaults, NoiseExposureDefaults, StarterCity};

/// Each block's dwellings, in the order of `levels`.
fn dwellings(city: &StarterCity, levels: &[BlockLden]) -> Vec<f64> {
    levels
        .iter()
        .map(|l| {
            city.demand.blocks.iter().filter(|b| (b.column, b.row) == (l.column, l.row)).filter_map(|b| b.dwellings).fold(0.0, |a, b| a + b)
        })
        .collect()
}

/// The level the average dwelling hears, the loudest block's, and the relative risk over the
/// dwellings, with the dwellings at levels above the threshold.
fn over(n: &NoiseExposureDefaults, levels: &[BlockLden], homes: &[f64]) -> (f64, f64, f64, f64) {
    let (_, ihd) = &n.ihd;
    let all: f64 = homes.iter().sum();
    let at = |f: &dyn Fn(f64) -> f64| levels.iter().zip(homes).map(|(l, h)| h * l.db.map_or(0.0, f)).sum::<f64>() / all;
    let loudest = levels.iter().filter_map(|l| l.db).fold(f64::NEG_INFINITY, f64::max);
    let above: f64 = levels.iter().zip(homes).filter(|(l, _)| l.db.is_some_and(|db| db > ihd.threshold)).map(|(_, h)| h).sum();
    (at(&|db| db), loudest, at(&|db| ihd.relative_risk(db)), above)
}

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(40), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let (n, d, macro_) = (NoiseExposureDefaults::load(&root)?, DevelopmentDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let mut game = Game::load(&root)?;
    let ((near, far), (effect, ihd), p) = (game.city().grid.facade_distances(), &n.ihd, n.lden);
    println!("a façade is {near:.1} m from its own way's traffic and {far:.1} m from the other way's");
    println!(
        "Lden: day from {:02}:00, evening from {:02}:00 at +{} dB, night from {:02}:00 at +{} dB",
        p.day_from, p.evening_from, p.evening_penalty, p.night_from, p.night_penalty
    );
    println!("{effect}: {:.2} more risk per 10 dB above {} dB", ihd.per_10_db, ihd.threshold);
    let levels = game.block_lden(&n);
    let homes = dwellings(game.city(), &levels);
    println!("block   dwellings  south Lden  east Lden  north Lden  west Lden  most exposed  relative risk");
    let side = |s: Option<f64>| s.map_or("-".to_owned(), |db| format!("{db:.1}"));
    for (l, h) in levels.iter().zip(&homes) {
        println!(
            "({}, {})  {h:>9.0}  {:>10}  {:>9}  {:>10}  {:>9}  {:>12}  {:>13}",
            l.column,
            l.row,
            side(l.sides[0]),
            side(l.sides[1]),
            side(l.sides[2]),
            side(l.sides[3]),
            side(l.db),
            l.db.map_or("-".to_owned(), |db| format!("{:.4}", ihd.relative_risk(db)))
        );
    }
    println!(
        "round  workers  dwellings  average dwelling's Lden  loudest block's  dwellings above threshold  relative risk over dwellings"
    );
    for round in 0..=rounds {
        if round > 0 {
            let (demand, _) = d.develop(game.city())?;
            game.set_demand(demand, &macro_, None)?;
        }
        if round % 5 == 0 || round == rounds {
            let levels = game.block_lden(&n);
            let homes = dwellings(game.city(), &levels);
            let (average, loudest, risk, above) = over(&n, &levels, &homes);
            println!(
                "{round:>5}  {:>7.4}  {:>9.0}  {average:>23.2}  {loudest:>15.2}  {above:>25.0}  {risk:>28.5}",
                game.city().demand.workers,
                homes.iter().sum::<f64>()
            );
        }
    }
    Ok(())
}
