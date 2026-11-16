//! The shape of the water bill the game charges its dwellings, beside what civic-infrastructure's
//! nodes hold around the pack. The game bills every account `water-use-per-account` a month in
//! every month, Fort Worth's billed residential average. First the game's bill at that use and
//! its service charge's share beside the utility's fixed-to-variable target
//! (`water-fixed-revenue-share`); then the bill at the billed winter volume, which the report
//! reads as indoor use (`water-indoor-use-per-account`), the part of a year's use and of its
//! charge that is water used outside, and a year of three winter months at the indoor volume with
//! the rest raised to keep the average, which bills as the flat year does while every month lies
//! in one block; then a block of the starter city's dwellings billed as one account each beside the
//! same dwellings' use pooled on one master meter of each size the pack prints, and the whole
//! city's dwellings so pooled. Which dwellings are master-metered, and on what meter, is `[open]`
//! in the node, so the pack's sizes are swept and none is chosen; and the residential blocks are
//! run over the pooled use because they are the rate the pack holds, where Fort Worth bills a
//! master-metered building on a class whose rate is no node, so the pooled figures are what the
//! game's own rate would charge such a building, not what the city would. Dollars of the rates'
//! year.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example water-bill-probe

use game::{Game, WaterChargeDefaults, WaterUseShapeDefaults};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let c = WaterChargeDefaults::load(&root)?;
    let s = WaterUseShapeDefaults::load(&root)?.shape;
    let ccf = pack::Unit::HundredCubicFeet.to_si(1.0);
    let pct = |v: f64| 100.0 * v;
    println!("water bills in {} dollars ({}, {}); the shape read around the pack at {:?}:", c.year, c.nodes[0], c.nodes[1], s.tier);
    let meter = s.meters.iter().find(|(_, f)| *f == c.tariff.fixed).map_or("?", |(m, _)| m.as_str());
    println!("  service charge {:.2} a month on a {meter} meter; blocks a CCF:", c.tariff.fixed);
    for b in &c.tariff.blocks {
        let to = b.to.map_or("     –".into(), |t| format!("{:>6.1}", t / ccf));
        println!("    {:>5.1} to {to}: {:.2}", b.from / ccf, b.rate * ccf);
    }
    let flat = c.tariff.monthly_bill(c.used);
    println!(
        "the game's bill, every month at the billed average {:.2} CCF: {flat:.2} a month, {:.2} a year; the service charge is {:.1}% of it, beside the utility's target of {:.0}% of water revenue fixed",
        c.used / ccf,
        c.account_year(),
        pct(c.fixed_share_at(c.used)),
        pct(s.fixed_share)
    );
    let indoor = c.tariff.monthly_bill(s.indoor);
    println!(
        "at the billed winter volume, {:.2} CCF a month, read as indoor use: {indoor:.2} a month, {:.2} a year; the service charge is {:.1}% of it",
        s.indoor / ccf,
        c.account_year_at(s.indoor),
        pct(c.fixed_share_at(s.indoor))
    );
    let outdoor = c.used - s.indoor;
    println!(
        "  so of a year's {:.2} CCF, {:.2} CCF or {:.1}% is water used outside, and of the year's bill {:.2} or {:.1}% is charged for it, the rising blocks pricing the outdoor water above the indoor",
        12.0 * c.used / ccf,
        12.0 * outdoor / ccf,
        pct(outdoor / c.used),
        c.account_year() - c.account_year_at(s.indoor),
        pct(1.0 - c.account_year_at(s.indoor) / c.account_year())
    );
    let rest = (12.0 * c.used - 3.0 * s.indoor) / 9.0;
    let mut months = [rest; 12];
    months[..3].copy_from_slice(&[s.indoor; 3]);
    let two = c.year_of(&months);
    println!(
        "a year of three winter months at {:.2} CCF and nine at {:.2} CCF, the same {:.2} CCF average: {two:.2} a year, {:+.2} against the flat year; both volumes lie in the second block, and the bill is linear within a block, so spreading the use costs nothing until a month crosses {:.0} CCF",
        s.indoor / ccf,
        rest / ccf,
        c.used / ccf,
        two - c.account_year(),
        c.tariff.blocks[1].to.map_or(f64::NAN, |t| t / ccf)
    );
    let mut peaked = [c.used; 12];
    let peak = 20.0 * ccf;
    peaked[6] = peak;
    peaked[0] = 12.0 * c.used - 10.0 * c.used - peak;
    println!(
        "  one month at {:.0} CCF and another at {:.2} CCF, the rest at the average: {:.2} a year, {:+.2} against the flat year",
        peak / ccf,
        peaked[0] / ccf,
        c.year_of(&peaked),
        c.year_of(&peaked) - c.account_year()
    );
    let blocks: Vec<(&str, f64)> = game.city().demand.blocks.iter().filter_map(|b| b.dwellings.map(|d| (b.land_use.as_str(), d))).collect();
    let dwellings: f64 = blocks.iter().map(|(_, d)| d).sum();
    let largest = blocks.iter().map(|(_, d)| *d).fold(0.0, f64::max);
    let use_ = blocks.iter().map(|(u, _)| *u).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ");
    println!(
        "a block of {largest:.0} dwellings (ITE land use {use_}), billed as {largest:.0} accounts at {} each: {:.1} thousand a year",
        c.accounts,
        largest * c.accounts * c.account_year() / 1e3
    );
    println!(
        "  the same dwellings' use pooled on one master meter, {:.1} CCF a month through the blocks, by the meter's service charge:",
        largest * c.used / ccf
    );
    for (meter, fixed) in &s.meters {
        let pooled = c.pooled_year(largest, c.used, *fixed);
        let indoor_pooled = c.pooled_year(largest, s.indoor, *fixed);
        println!(
            "    {meter:>12} at {fixed:>8.2} a month: {:.1} thousand a year, {:+.1}% against the accounts; service charge {:.1}% of it; {:.1} thousand at the indoor volume",
            pooled / 1e3,
            pct(pooled / (largest * c.accounts * c.account_year()) - 1.0),
            pct(12.0 * fixed / pooled),
            indoor_pooled / 1e3
        );
    }
    let city = game.water_charges(&c);
    println!(
        "the city's {dwellings:.0} dwellings in {} blocks, billed as the game bills them: {:.1} thousand a year; each block pooled on one master meter:",
        blocks.len(),
        city / 1e3
    );
    for (meter, fixed) in &s.meters {
        let pooled: f64 = blocks.iter().map(|(_, d)| c.pooled_year(*d, c.used, *fixed)).sum();
        println!("    {meter:>12}: {:.1} thousand a year, {:+.1}% against the game's charges", pooled / 1e3, pct(pooled / city - 1.0));
    }
    Ok(())
}
