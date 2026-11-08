//! What signing the starter city's streets with a speed limit does (`Game::load_under`): drivers
//! give up the gameplay default `speed-limit-share` of their desired speed's excess over the
//! limit, and every meso curve, the assignment's times, the mode split, rolling noise and the
//! façades' levels follow the cars' new desired speed. For no limit and each limit given (by
//! default 50, 40 and 30 km/h) the probe prints the cars' and heavy vehicles' desired speeds, a
//! lane's capacity on meso's flow–density curve, the day's person trips, the vehicle trips
//! they make, the hours walked and cycled, the vehicle-kilometres driven, the level the average dwelling hears, the loudest
//! block's, and the relative risk of ischaemic heart disease over the dwellings. A weekday stands
//! for every day, and the city is as founded.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example speed-limit-probe -- [km/h...]

use game::{BlockLden, Game, NoiseExposureDefaults, StarterCity};
use sim_core::meso::FlowDensity;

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
    let mut limits: Vec<Option<f64>> = vec![None];
    let given: Vec<String> = std::env::args().skip(1).collect();
    if given.is_empty() {
        limits.extend([Some(50.0), Some(40.0), Some(30.0)]);
    }
    for a in given {
        limits.push(Some(a.parse().map_err(|_| format!("not a speed: {a}"))?));
    }
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let (_, ihd) = &n.ihd;
    println!(
        "limit km/h  car v0 km/h  heavy v0 km/h  lane capacity veh/h  person trips  vehicle trips  walked and cycled, h  vehicle-km  average dwelling's Lden  loudest block's  relative risk"
    );
    for limit in limits {
        let game = Game::load_under(&root, limit)?;
        let car = game.defaults().idm.1;
        let heavy = game.heavy().ok_or("no heavy vehicles")?.v0;
        let capacity = FlowDensity::from_idm(&car).capacity() * 3600.0;
        let (mut persons, mut vehicles, mut active, mut km) = (0.0, 0.0, 0.0, 0.0);
        for h in 0..24 {
            let t = game.travel(h);
            persons += t.persons * 3600.0;
            vehicles += game.trips_in(h).0.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
            active += t.walking + t.cycling;
            km += t.driving * 3600.0 / 1e3;
        }
        let levels = game.block_lden(&n);
        let homes = dwellings(game.city(), &levels);
        let all: f64 = homes.iter().sum();
        let average = levels.iter().zip(&homes).map(|(l, h)| h * l.db.unwrap_or(0.0)).sum::<f64>() / all;
        let risk = levels.iter().zip(&homes).map(|(l, h)| h * l.db.map_or(0.0, |db| ihd.relative_risk(db))).sum::<f64>() / all;
        let loudest = levels.iter().filter_map(|l| l.db).fold(f64::NEG_INFINITY, f64::max);
        println!(
            "{:>10}  {:>11.1}  {:>13.1}  {capacity:>19.0}  {persons:>12.0}  {vehicles:>13.0}  {active:>20.1}  {km:>10.0}  {average:>23.2}  {loudest:>15.2}  {risk:>13.5}",
            limit.map_or("none".to_owned(), |k| format!("{k:.0}")),
            car.v0 * 3.6,
            heavy * 3.6,
        );
    }
    Ok(())
}
