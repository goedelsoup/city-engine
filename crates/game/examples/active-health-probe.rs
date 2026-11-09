//! What the viewer's `N` readout gives for walking and cycling (`Game::active_health`), beside
//! the road noise risk (`Game::noise_health`), under the levers a player has: the starter city
//! as founded, signed with each of the limits the viewer's `S` steps through
//! (`Game::load_under`), with only the streets beside homes signed 30 km/h
//! (`Game::set_street_limit`), with the cordon charge on the office blocks at the most the
//! viewer's `C` steps to (`Game::set_cordon`), and after `rounds` rounds of development
//! (`DevelopmentDefaults::develop`, its trips split again by `Game::set_demand`). For each it
//! prints the person trips a day, the minutes a week a worker making the gameplay default's
//! commutes at the day's mean trip walks and cycles, WHO HEAT's reduction in all-cause mortality
//! risk for each, given apart, and the relative risk of ischaemic heart disease over the
//! dwellings. A weekday stands for every day.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example active-health-probe -- [rounds]

use game::{Cordon, DevelopmentDefaults, Game, HeatDefaults, MacroDefaults, NoiseExposureDefaults, SpeedLimitDefaults};

const WEEK_MIN: f64 = 7.0 * 24.0 * 60.0;

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(5), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let (heat, noise) = (HeatDefaults::load(&root)?, NoiseExposureDefaults::load(&root)?);
    println!("HEAT set {}; {} commutes a week", heat.set, heat.commutes);
    let mut cases: Vec<(String, Game)> = vec![("as founded".to_string(), Game::load(&root)?)];
    for km_h in [50.0, 40.0, 30.0] {
        cases.push((format!("every street {km_h:.0} km/h"), Game::load_under(&root, Some(km_h))?));
    }
    let mut homes = Game::load(&root)?;
    let beside = homes.streets_beside_homes();
    homes.set_street_limit(&beside, SpeedLimitDefaults::load(&root, Some(30.0))?.limit)?;
    cases.push(("streets beside homes 30 km/h".to_string(), homes));
    let mut charged = Game::load(&root)?;
    let offices = charged.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
    charged.set_cordon(Cordon { blocks: offices, charge: 4.0 })?;
    cases.push(("cordon 4 1990 dollars".to_string(), charged));
    let (d, macro_) = (DevelopmentDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let mut grown = Game::load(&root)?;
    for _ in 0..rounds {
        let (demand, _) = d.develop(grown.city())?;
        grown.set_demand(demand, &macro_, None)?;
    }
    cases.push((format!("after {rounds} rounds of development"), grown));
    println!("case                           person trips  min walked  min cycled  walking   cycling   noise IHD");
    println!("                                      a day      a week      a week  risk off  risk off  relative risk");
    for (name, game) in cases {
        let a = game.active_health(&heat).ok_or("the trips are not split by mode")?;
        let n = game.noise_health(&noise).ok_or("the city has no dwellings")?;
        println!(
            "{name:<30} {:>12.0}  {:>10.2}  {:>10.2}  {:>8.5}  {:>8.5}  {:>13.5}",
            a.persons,
            a.walking * WEEK_MIN,
            a.cycling * WEEK_MIN,
            a.walking_off,
            a.cycling_off,
            n.relative_risk
        );
    }
    Ok(())
}
