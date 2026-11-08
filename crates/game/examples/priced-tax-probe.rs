//! What the property tax levies as development grows the starter city, each dwelling's taxable
//! value moving with its block's price of a dwelling's floor (`Game::property_tax`), beside what
//! it would levy with every dwelling on the same value, as it did before. Round by round, as the
//! viewer's `B` runs development with the city's workers grown from outside, the probe prints the
//! city's workers against its founding, its dwellings, both levies and the tax a dwelling, and
//! at the end each block's dwellings and the tax a dwelling there. The city's streets stay as
//! they are.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example priced-tax-probe -- [rounds]

use game::{DevelopmentDefaults, Game, MacroDefaults, PropertyTaxDefaults};

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(40), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let (t, d) = (PropertyTaxDefaults::load(&root)?, DevelopmentDefaults::load(&root)?);
    let (mut game, macro_) = (Game::load(&root)?, MacroDefaults::load(&root)?);
    println!(
        "the average dwelling as founded is priced at {:.4} of the mean over blocks; one dwelling's tax {:.2} {} dollars a year",
        d.founded.dwelling_price,
        t.dwelling_year(),
        t.year
    );
    println!("round  workers  dwellings  one value, thousands  priced, thousands  priced over one value  tax a dwelling");
    let mut values = d.values(game.city())?;
    for round in 0..=rounds {
        if round > 0 {
            let (demand, _) = d.develop(game.city())?;
            game.set_demand(demand, &macro_, None)?;
            values = d.values(game.city())?;
        }
        let city = game.city();
        let dwellings: f64 = city.demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        let (flat, priced) = (dwellings * t.dwelling_year(), game.property_tax(&t, &values, &d.founded));
        println!(
            "{round:>5}  {:>7.4}  {dwellings:>9.0}  {:>20.1}  {:>17.1}  {:>21.4}  {:>14.2}",
            city.demand.workers,
            flat / 1e3,
            priced / 1e3,
            priced / flat,
            priced / dwellings
        );
    }
    println!("block   dwellings  floor price  tax a dwelling");
    for v in values.iter().filter(|v| v.floor_price.is_some()) {
        let on: f64 = game.city().demand.blocks.iter().filter(|b| (b.column, b.row) == (v.column, v.row)).filter_map(|b| b.dwellings).sum();
        let price = v.floor_price.unwrap_or(0.0);
        println!("({}, {})  {on:>9.0}  {price:>11.4}  {:>14.2}", v.column, v.row, t.dwelling_year() * price / d.founded.dwelling_price);
    }
    Ok(())
}
