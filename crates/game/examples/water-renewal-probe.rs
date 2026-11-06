//! What the starter city's water mains cost to renew as the game renews them: one main under
//! each block (`Game::mains`), each replaced when its Shamir and Howard break rate reaches the
//! gameplay default `water-main-replacement-break-rate` by one that wears as it did from new
//! (`Main::replacements`), priced at the lifecycle cost a foot `water-main-replacement-cost`
//! gives for `water-main-replacement-cost-key` (`Game::main_replacement_costs`). A decade at a
//! time over `years` if given, else 100, it prints the mains replaced, their kilometres and
//! cost, and the breaks expected with renewal and without, then the totals, in the cost's own
//! year's dollars: the engine holds no price index. The cost is a planning estimate with the
//! scope the pack quotes, not a bid or an outturn. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example water-renewal-probe -- [years]

use game::{Game, MainRenewalDefaults, WaterDefaults};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let w = WaterDefaults::load(&root)?;
    let r = MainRenewalDefaults::load(&root, &w)?;
    let years: f64 = std::env::args().nth(1).map_or(Ok(100.0), |y| y.parse().map_err(|_| format!("not a number: {y}")))?;
    let mains = game.mains(&w);
    let km: f64 = mains.iter().map(|m| m.km).sum();
    println!(
        "{} mains, {km:.2} km, laid at {} breaks/km/yr; replaced at {} breaks/km/yr, at {:.0} {} dollars a foot ({}, {})",
        mains.len(),
        w.initial,
        r.replace_at,
        r.cost.1 * 0.3048,
        r.year,
        r.cost.0,
        r.key
    );
    let costs = game.main_replacement_costs(&w, &r, years);
    let mut lives: Vec<f64> = mains.iter().filter_map(|m| m.rate.age_at(r.replace_at)).collect();
    lives.sort_by(f64::total_cmp);
    println!("  a main's life {:.1} to {:.1} yr", lives.first().copied().unwrap_or(f64::NAN), lives.last().copied().unwrap_or(f64::NAN));
    let (mut all_dollars, mut all_with, mut all_without) = (0.0, 0.0, 0.0);
    let mut from = 0.0;
    while from < years {
        let to = (from + 10.0).min(years);
        let (mut n, mut replaced_km, mut dollars) = (0, 0.0, 0.0);
        for (m, done) in mains.iter().zip(&costs) {
            for &(_, d) in done.iter().filter(|&&(y, _)| from <= y && y < to) {
                n += 1;
                replaced_km += m.km;
                dollars += d;
            }
        }
        let with: f64 = mains.iter().map(|m| m.breaks_replaced(&r, from, to)).sum();
        let without: f64 = mains.iter().map(|m| m.breaks(from, to)).sum();
        println!(
            "  years {from:>3} to {to:>3}: {n:>2} mains replaced, {replaced_km:.2} km, {:>6.0} thousand {} dollars; breaks {with:>7.2} renewed, {without:>10.2} if never",
            dollars / 1e3,
            r.year
        );
        (all_dollars, all_with, all_without) = (all_dollars + dollars, all_with + with, all_without + without);
        from = to;
    }
    println!(
        "  in all {:.0} thousand {} dollars, {:.1} thousand a year, {:.2} thousand a km a year; breaks {all_with:.1} renewed, {all_without:.1} if never",
        all_dollars / 1e3,
        r.year,
        all_dollars / 1e3 / years,
        all_dollars / 1e3 / years / km
    );
    Ok(())
}
