//! What the viewer's `N` readout gives (`Game::noise_health`) under the levers a player has: the
//! starter city as founded, signed with each of the limits the viewer's `S` steps through
//! (`Game::load_under`), with only the streets beside homes signed 30 km/h
//! (`Game::set_street_limit`), and after `rounds` rounds of development
//! (`DevelopmentDefaults::develop`). For each it prints the dwellings, the level the average
//! dwelling hears at its most exposed façade, the loudest home's and the loudest block's, the
//! dwellings above the effect's threshold and the relative risk of ischaemic heart disease over
//! the dwellings. A weekday stands for every day.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example noise-health-probe -- [rounds]

use game::{DevelopmentDefaults, Game, MacroDefaults, NoiseExposureDefaults, SpeedLimitDefaults};

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(5), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let (effect, ihd) = &n.ihd;
    println!("{effect}: {:.2} more risk per 10 dB above {} dB", ihd.per_10_db, ihd.threshold);
    let mut cases: Vec<(String, Game)> = vec![("as founded".to_string(), Game::load(&root)?)];
    for km_h in [50.0, 40.0, 30.0] {
        cases.push((format!("every street {km_h:.0} km/h"), Game::load_under(&root, Some(km_h))?));
    }
    let mut homes = Game::load(&root)?;
    let beside = homes.streets_beside_homes();
    homes.set_street_limit(&beside, SpeedLimitDefaults::load(&root, Some(30.0))?.limit)?;
    cases.push(("streets beside homes 30 km/h".to_string(), homes));
    let (d, macro_) = (DevelopmentDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let mut grown = Game::load(&root)?;
    for _ in 0..rounds {
        let (demand, _) = d.develop(grown.city())?;
        grown.set_demand(demand, &macro_, None)?;
    }
    cases.push((format!("after {rounds} rounds of development"), grown));
    println!("case                               dwellings  average Lden  loudest home  loudest block  above threshold  relative risk");
    for (name, game) in cases {
        let h = game.noise_health(&n).ok_or("the city has no dwellings")?;
        println!(
            "{name:<34} {:>9.0}  {:>12.2}  {:>12.2}  {:>13.2}  {:>15.0}  {:>13.5}",
            h.dwellings, h.average, h.loudest_home, h.loudest_block, h.above, h.relative_risk
        );
    }
    Ok(())
}
