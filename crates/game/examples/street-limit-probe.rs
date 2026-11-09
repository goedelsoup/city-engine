//! What signing only some of the starter city's streets with a speed limit does
//! (`Game::set_street_limit`), against signing none and signing them all (`Game::load_under`):
//! the streets beside the blocks with dwellings (`Game::streets_beside_homes`) are signed with
//! the limit, by default 30 km/h, in a city with no limit and in one signed 50 km/h. For each it
//! prints the links signed with the limit, the cars' desired speed on the streets beside homes,
//! the vehicle-km driven on those streets and on the city's other links in a day, the day's person trips and the vehicle trips
//! they make, the hours walked and cycled, the level the average dwelling hears, the loudest
//! block's, and the relative risk of ischaemic heart disease over the dwellings. A weekday stands
//! for every day, and the city is as founded.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example street-limit-probe -- [km/h]

use game::{BlockLden, Game, NoiseExposureDefaults, SpeedLimitDefaults, StarterCity};
use sim_core::network::LinkId;

/// Each block's dwellings, in the order of `levels`.
fn dwellings(city: &StarterCity, levels: &[BlockLden]) -> Vec<f64> {
    levels
        .iter()
        .map(|l| {
            city.demand.blocks.iter().filter(|b| (b.column, b.row) == (l.column, l.row)).filter_map(|b| b.dwellings).fold(0.0, |a, b| a + b)
        })
        .collect()
}

fn main() -> Result<(), String> {
    let km_h: f64 = std::env::args().nth(1).map_or(Ok(30.0), |a| a.parse().map_err(|_| format!("not a speed: {a}")))?;
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let (_, ihd) = &n.ihd;
    let limit = SpeedLimitDefaults::load(&root, Some(km_h))?.limit;
    let homes = Game::load(&root)?.streets_beside_homes();
    let streets = |mut g: Game| -> Result<Game, String> {
        g.set_street_limit(&homes, limit)?;
        Ok(g)
    };
    let every = Game::load(&root)?.lens().meso().graph().link_count();
    let cases: [(&str, Game, usize); 4] = [
        ("none", Game::load(&root)?, 0),
        ("every street", Game::load_under(&root, Some(km_h))?, every),
        ("beside homes", streets(Game::load(&root)?)?, homes.len()),
        ("beside homes in 50", streets(Game::load_under(&root, Some(50.0))?)?, homes.len()),
    ];
    println!("limit {km_h} km/h; {} of the city's links lie beside homes", homes.len());
    println!(
        "signed              links  car v0 beside homes km/h  vehicle-km beside homes  on the rest  person trips  vehicle trips  walked and cycled, h  average dwelling's Lden  loudest block's  relative risk"
    );
    for (name, game, signed) in cases {
        let g = game.lens().meso().graph();
        let car = game.lens().micro().link_idm(homes[0]).v0 * 3.6;
        let (mut on, mut rest) = (0.0, 0.0);
        for hour in game.vehicles_by_hour() {
            for (l, (cars, heavy)) in hour.into_iter().enumerate() {
                let km = (cars + heavy) * 3600.0 * g.link(LinkId(l)).length / 1e3;
                if homes.contains(&LinkId(l)) {
                    on += km;
                } else {
                    rest += km;
                }
            }
        }
        let (mut persons, mut vehicles, mut active) = (0.0, 0.0, 0.0);
        for h in 0..24 {
            let t = game.travel(h);
            persons += t.persons * 3600.0;
            vehicles += game.trips_in(h).0.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
            active += t.walking + t.cycling;
        }
        let levels = game.block_lden(&n);
        let dwelt = dwellings(game.city(), &levels);
        let all: f64 = dwelt.iter().sum();
        let average = levels.iter().zip(&dwelt).map(|(l, h)| h * l.db.unwrap_or(0.0)).sum::<f64>() / all;
        let risk = levels.iter().zip(&dwelt).map(|(l, h)| h * l.db.map_or(0.0, |db| ihd.relative_risk(db))).sum::<f64>() / all;
        let loudest = levels.iter().filter_map(|l| l.db).fold(f64::NEG_INFINITY, f64::max);
        println!(
            "{name:<18}  {signed:>5}  {car:>26.1}  {on:>23.0}  {rest:>11.0}  {persons:>12.0}  {vehicles:>13.0}  {active:>20.1}  {average:>23.2}  {loudest:>15.2}  {risk:>13.5}",
        );
    }
    Ok(())
}
