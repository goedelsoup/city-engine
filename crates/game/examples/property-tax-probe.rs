//! What the starter city's property tax levies on its dwellings, beside what its water utility
//! bills them. Each dwelling is taxed at civic-infrastructure's ad-valorem rate on the value of
//! urban-land-markets' line that `property-tax-base` names (`Game::property_tax`), and billed as
//! `water-revenue-probe` bills it. The tax is in the value's year's dollars and the charges in
//! the rates', and the two are printed apart and never summed: the engine holds no price index.
//! Floor for work is untaxed, no bound pack giving its value. A probe; output is evidence about
//! the engine, never about cities.
//!
//!     cargo run --release -p game --example property-tax-probe

use game::{DevelopmentDefaults, Game, PropertyTaxDefaults, WaterChargeDefaults};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let t = PropertyTaxDefaults::load(&root)?;
    let c = WaterChargeDefaults::load(&root)?;
    let dwellings: f64 = game.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum();
    println!("property tax in {} dollars ({}, {}):", t.year, t.nodes[0], t.nodes[1]);
    println!("  {:.4} per 100 of a dwelling's {:.0} taxable: {:.2} a dwelling a year", t.rate * 100.0, t.value, t.dwelling_year());
    let d = DevelopmentDefaults::load(&root)?;
    let tax = game.property_tax(&t, &d.values(game.city())?, &d.founded);
    println!("  {dwellings:.0} dwellings: {:.1} thousand {} dollars a year", tax / 1e3, t.year);
    let charges = game.water_charges(&c);
    println!(
        "water charges: {:.2} a dwelling, {:.1} thousand {} dollars a year; not summed with the tax, being another year's dollars",
        c.accounts * c.account_year(),
        charges / 1e3,
        c.year
    );
    Ok(())
}
