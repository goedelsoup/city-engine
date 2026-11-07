//! Rounds of development (`game::DevelopmentDefaults::develop`) on the starter city with the
//! quantitative city open (`DevelopmentDefaults::open`): workers move freely between the city and
//! the wider economy at the expected utility the city has as founded, the paper's own closure,
//! and new floor is priced against the founded city's means rather than the city's own. The probe
//! prints how utility and prices move in the city's workers at the defaults, then, round by round,
//! the workers the city draws against those it was founded with, its dwellings and commercial
//! floor, the mixed block's prices and the blocks that grew, and how fast the mixed block's price
//! of a dwelling's floor rose in its dwellings over the last rounds, beside the rise in what
//! floor costs to build on fixed land under the quantitative city's capital share. It then runs
//! development to its end with the city holding its workers, as the game does, and open under a
//! permit (`game::Permit`) letting no block hold more than the most any block holds at the start.
//! The city's streets stay as they are.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example open-city-probe -- [rounds]

use game::{DevelopmentDefaults, Permit, StarterCity};

/// The rounds that grew, the city as they left it, and the mixed block's dwellings and price of a
/// dwelling's floor after each.
type Run = (usize, StarterCity, Vec<(f64, f64)>);

/// Runs `d`'s development on `city` for at most `rounds`, printing each round when `show`.
fn run(d: &DevelopmentDefaults, mut city: StarterCity, rounds: usize, show: bool) -> Result<Run, String> {
    let mut mixed = Vec::new();
    for round in 0..=rounds {
        let mut grew = String::new();
        if round > 0 {
            let (demand, grown) = d.develop(&city)?;
            if grown.is_empty() {
                return Ok((round - 1, city, mixed));
            }
            city.demand = demand;
            for g in grown {
                grew += &format!(" ({}, {} {}{})", g.column, g.row, if g.living { "L" } else { "" }, if g.work { "W" } else { "" });
            }
        }
        let (values, workers) = d.priced(&city)?;
        let m = values.iter().find(|b| (b.column, b.row) == (2, 3)).ok_or("no mixed block")?;
        let homes: f64 = city.demand.blocks.iter().filter(|b| (b.column, b.row) == (2, 3)).filter_map(|b| b.dwellings).sum();
        let floor = m.floor_price.ok_or("the mixed block has no dwellings")?;
        mixed.push((homes, floor));
        if show {
            let dwellings: f64 = city.demand.blocks.iter().filter_map(|b| b.dwellings).sum();
            let commercial: f64 = city.demand.blocks.iter().map(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0)).sum();
            println!(
                "{round:>5}  {workers:>10.4}  {dwellings:>11.0}  {commercial:>13.0}  {floor:>13.4}  {:>16.4} {grew}",
                m.commercial_price.unwrap_or(0.0)
            );
        }
    }
    Ok((rounds, city, mixed))
}

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(40), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let city = StarterCity::parse(&text)?;
    let closed = DevelopmentDefaults::load(&root)?;
    let open = closed.clone().open(&city)?;
    let m = &closed.arsw;
    println!(
        "utility moves {:.4} and every price {:.4} in the log of the city's workers on fixed floor; break-even at {:.4} times the founded mean",
        m.utility_in_workers(),
        m.price_in_workers(),
        closed.pro_forma.break_even()
    );
    println!("round  workers drawn  dwellings  commercial m²  mixed floor price  mixed commercial price  grew");
    let (grew, _, mixed) = run(&open, city.clone(), rounds, true)?;
    let last = mixed.len().saturating_sub(11);
    let ((h0, p0), (h1, p1)) = (mixed[last], mixed[mixed.len() - 1]);
    if h1 > h0 {
        println!(
            "over rounds {last} to {grew} the mixed block's floor price rose as its dwellings to the {:.3}; floor's cost on fixed land rises to the (1 − µ)/µ = {:.3}",
            (p1 / p0).ln() / (h1 / h0).ln(),
            (1.0 - m.mu) / m.mu
        );
    }
    let report = |label: &str, (grew, city, mixed): Run, still: bool| {
        let dwellings: f64 = city.demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        let commercial: f64 = city.demand.blocks.iter().map(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0)).sum();
        let (homes, price) = mixed[mixed.len() - 1];
        let end = if still { format!("{grew}, still growing") } else { format!("{grew}") };
        println!("{label:<36} {end:>18}  {dwellings:>9.0}  {commercial:>13.0}  {homes:>12.0}  {price:>11.4}");
    };
    println!(
        "{:<36} {:>18}  {:>9}  {:>13}  {:>12}  {:>11}",
        "to its end", "rounds", "dwellings", "commercial m²", "mixed homes", "mixed price"
    );
    let held = run(&closed, city.clone(), 100, false)?;
    let still = held.0 == 100;
    report("holding its workers", held, still);
    let most = |f: fn(&game::city::Block) -> f64| {
        let mut on = std::collections::BTreeMap::new();
        for b in &city.demand.blocks {
            *on.entry((b.column, b.row)).or_insert(0.0) += f(b);
        }
        on.into_values().fold(0.0, f64::max)
    };
    let mut permitted = city.clone();
    permitted.demand.permit = Some(Permit {
        dwellings: Some(most(|b| b.dwellings.unwrap_or(0.0))),
        floor_area: Some(most(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0))),
    });
    let capped = run(&open, permitted, 100, false)?;
    let still = capped.0 == 100;
    report("open, a permit of the most a block holds", capped, still);
    Ok(())
}
