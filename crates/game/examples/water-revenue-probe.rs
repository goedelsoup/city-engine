//! What the starter city's water utility bills its dwellings, beside what renewing its mains
//! costs. Each dwelling has `water-accounts-per-dwelling` accounts on a `water-meter-size` meter,
//! each using the volume rate's `billed_water_usage` a month, billed at civic-infrastructure's fixed charge and
//! volumetric blocks (`Game::water_charges`); the mains are renewed as `water-renewal-probe`
//! renews them, over `years` if given, else 100. The charges are in the rates' year's dollars
//! and the renewal in the cost's, and the two are printed apart and never netted: the engine
//! holds no price index. The charges pay for the whole utility, not its mains alone, and no
//! node says what share of them renewal may draw. A probe; output is evidence about the engine,
//! never about cities.
//!
//!     cargo run --release -p game --example water-revenue-probe -- [years]

use game::{Game, MainRenewalDefaults, WaterChargeDefaults, WaterDefaults};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let c = WaterChargeDefaults::load(&root)?;
    let w = WaterDefaults::load(&root)?;
    let r = MainRenewalDefaults::load(&root, &w)?;
    let years: f64 = std::env::args().nth(1).map_or(Ok(100.0), |y| y.parse().map_err(|_| format!("not a number: {y}")))?;
    let ccf = pack::Unit::HundredCubicFeet.to_si(1.0);
    println!("water charges in {} dollars ({}, {}):", c.year, c.nodes[0], c.nodes[1]);
    println!("  service charge {:.2} a month; blocks a CCF:", c.tariff.fixed);
    for b in &c.tariff.blocks {
        let to = b.to.map_or("     –".into(), |t| format!("{:>6.1}", t / ccf));
        println!("    {:>5.1} to {to}: {:.2}", b.from / ccf, b.rate * ccf);
    }
    let month = c.tariff.monthly_bill(c.used);
    println!("  an account using {:.2} CCF ({:.2} m³) a month: {month:.2} a month, {:.2} a year", c.used / ccf, c.used, c.account_year());
    let dwellings: f64 = game.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum();
    let charges = game.water_charges(&c);
    println!(
        "  {dwellings:.0} dwellings at {} accounts each: {:.1} thousand {} dollars a year, {:.2} million over {years} years",
        c.accounts,
        charges / 1e3,
        c.year,
        charges * years / 1e6
    );
    let renewal: f64 = game.main_replacement_costs(&w, &r, years).iter().flatten().map(|&(_, d)| d).sum();
    println!(
        "mains renewed over {years} years: {:.1} thousand {} dollars a year, {:.2} million in all; not netted against the charges, being another year's dollars",
        renewal / years / 1e3,
        r.year,
        renewal / 1e6
    );
    Ok(())
}
