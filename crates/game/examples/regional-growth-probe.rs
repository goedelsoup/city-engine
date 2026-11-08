//! Rounds of development (`game::DevelopmentDefaults::develop`) on the starter city holding its
//! workers, as the game does, with each round first growing them by the gameplay default
//! `regional-growth`, and new floor priced against the founded city's means. Round by round the
//! probe prints the city's workers against those it was founded with, its dwellings and
//! commercial floor, the mean over its blocks of the price of a dwelling's floor and of a m² of
//! commercial floor, the mixed block's price of a dwelling's floor, and the blocks that grew,
//! through rounds where nothing does. It then runs as many rounds with no growth, and with half
//! and twice the default's, and says for each the rounds that grew, the last round anything
//! did, and the city it left. The city's streets stay as they are.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example regional-growth-probe -- [rounds]

use game::{DevelopmentDefaults, StarterCity};

/// The mean of the prices the blocks have, over those that have one.
fn mean(x: impl Iterator<Item = Option<f64>>) -> f64 {
    let had: Vec<f64> = x.flatten().collect();
    had.iter().sum::<f64>() / had.len() as f64
}

/// The city's dwellings and its commercial floor, m².
fn floor(city: &StarterCity) -> (f64, f64) {
    let b = &city.demand.blocks;
    (b.iter().filter_map(|b| b.dwellings).sum(), b.iter().map(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0)).sum())
}

/// `rounds` of `d`'s development on `city`, printing each when `show`: the city it leaves, the
/// rounds that grew, and the last that did.
fn run(d: &DevelopmentDefaults, mut city: StarterCity, rounds: usize, show: bool) -> Result<(StarterCity, usize, usize), String> {
    let (mut grew, mut last) = (0, 0);
    for round in 0..=rounds {
        let mut blocks = String::new();
        if round > 0 {
            let (demand, grown) = d.develop(&city)?;
            city.demand = demand;
            if !grown.is_empty() {
                (grew, last) = (grew + 1, round);
            }
            for g in grown {
                blocks += &format!(" ({}, {} {}{})", g.column, g.row, if g.living { "L" } else { "" }, if g.work { "W" } else { "" });
            }
        }
        if show {
            let (values, workers) = d.priced(&city)?;
            let (dwellings, commercial) = floor(&city);
            let mixed = values.iter().find(|b| (b.column, b.row) == (2, 3)).and_then(|b| b.floor_price).ok_or("no mixed block")?;
            println!(
                "{round:>5}  {workers:>7.4}  {dwellings:>9.0}  {commercial:>13.0}  {:>16.4}  {:>21.4}  {mixed:>17.4} {blocks}",
                mean(values.iter().map(|b| b.floor_price)),
                mean(values.iter().map(|b| b.commercial_price))
            );
        }
    }
    Ok((city, grew, last))
}

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(40), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let city = StarterCity::parse(&text)?;
    let d = DevelopmentDefaults::load(&root)?;
    println!(
        "a round grows the workers by {:.1}%; every price rises as the workers to the {:.4}; new floor pays at {:.4} times the founded mean",
        100.0 * d.growth,
        d.arsw.price_in_workers(),
        d.pro_forma.break_even()
    );
    println!("round  workers  dwellings  commercial m²  mean floor price  mean commercial price  mixed floor price  grew");
    run(&d, city.clone(), rounds, true)?;
    println!(
        "{:<22} {:>11}  {:>10}  {:>7}  {:>9}  {:>13}",
        "regional growth", "rounds grew", "last grew", "workers", "dwellings", "commercial m²"
    );
    for k in [0.0, 0.5, 1.0, 2.0] {
        let v = DevelopmentDefaults { growth: k * d.growth, ..d.clone() };
        let (end, grew, last) = run(&v, city.clone(), rounds, false)?;
        let (dwellings, commercial) = floor(&end);
        println!(
            "{:<22} {grew:>11}  {last:>10}  {:>7.4}  {dwellings:>9.0}  {commercial:>13.0}",
            format!("{:.1}% a round", 100.0 * v.growth),
            end.demand.workers
        );
    }
    Ok(())
}
