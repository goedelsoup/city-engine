//! What the starter city's property tax levies on its dwellings, beside what its water utility
//! bills them. Each dwelling is taxed at civic-infrastructure's ad-valorem rate on the value of
//! urban-land-markets' line that `property-tax-base` names (`Game::property_tax`), and billed as
//! `water-revenue-probe` bills it. The tax is in the value's year's dollars and the charges in
//! the rates', and the two are printed apart: summed only when the years agree, which is the
//! budget's business (`budget-probe`), not this probe's.
//! Floor for work is taxed apart (`Game::work_floor_tax`), each square metre of an office's or a
//! shop's floor on the roll's appraised value a square metre that `office-floor-value` and
//! `retail-floor-value` name, in those values' year's dollars, and printed as its own line. A
//! probe; output is evidence about the engine, never about cities.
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
    let w = &t.work;
    println!("tax on floor for work in {} dollars ({}, {}):", w.year, w.nodes[0], w.nodes[1]);
    let floor = |use_: fn(&str) -> bool| -> f64 {
        game.city()
            .demand
            .blocks
            .iter()
            .filter(|b| use_(&b.land_use))
            .map(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0))
            .sum()
    };
    let (offices, shops, other) =
        (floor(|u| u.starts_with('7')), floor(|u| u.starts_with('8')), floor(|u| !u.starts_with('7') && !u.starts_with('8')));
    println!(
        "  {:.2} a m² of an office's floor, {:.2} of a shop's; {offices:.0} m² of offices, {shops:.0} of shops, {other:.0} untaxed",
        w.office, w.retail
    );
    let work = game.work_floor_tax(&t, &d.values(game.city())?, &d.founded);
    println!(
        "  {:.1} thousand {} dollars a year, each block's floor at its price against the founded city's average m²",
        work / 1e3,
        w.year
    );
    let charges = game.water_charges(&c);
    let apart = if c.year == t.year {
        "printed apart from the tax, as the budget's lines are"
    } else {
        "not summed with the tax, being another year's dollars"
    };
    println!(
        "water charges: {:.2} a dwelling, {:.1} thousand {} dollars a year; {apart}",
        c.accounts * c.account_year(),
        charges / 1e3,
        c.year
    );
    Ok(())
}
