//! What a cordon charge on the office blocks (`Game::set_cordon`) and a limit on the streets
//! beside homes (`Game::set_street_limit` on `Game::streets_beside_homes`), by default 30 km/h,
//! do apart and together. Signing the homes' streets moves traffic onto the streets past the
//! office blocks (the loudest block probe); the charge falls on the vehicles driving into those
//! blocks. For each charge given, by default 0, 1, 2 and 4 1990 dollars a vehicle, with the
//! homes' streets unsigned and signed, it prints the vehicles a day crossing into the cordon,
//! the vehicle-km a day beside homes, past the office blocks and elsewhere, the day's vehicle
//! trips, the hours walked and cycled, the level the average dwelling hears, the loudest block
//! with dwellings', the loudest block's, and the relative risk of ischaemic heart disease over
//! the dwellings. A weekday stands for every day, and the city is as founded.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example cordon-and-limit-probe -- [km/h [charges...]]

use game::{Cordon, Game, NoiseExposureDefaults, SpeedLimitDefaults};
use sim_core::network::LinkId;

fn main() -> Result<(), String> {
    let args: Vec<f64> = std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    let km_h = args.first().copied().unwrap_or(30.0);
    let charges = if args.len() > 1 { args[1..].to_vec() } else { vec![0.0, 1.0, 2.0, 4.0] };
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let (_, ihd) = &n.ihd;
    let limit = SpeedLimitDefaults::load(&root, Some(km_h))?.limit;
    let city = Game::load(&root)?;
    let homes = city.streets_beside_homes();
    let blocks: Vec<(usize, usize)> = city.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
    let g = city.lens().meso().graph();
    let mut core: Vec<LinkId> = blocks
        .iter()
        .flat_map(|&(c, r)| city.city().kerbs(c, r))
        .flat_map(|k| {
            let (a, b) = (g.link(k).from, g.link(k).to);
            std::iter::once(k).chain((0..g.link_count()).map(LinkId).filter(move |&l| g.link(l).from == b && g.link(l).to == a))
        })
        .filter(|l| !homes.contains(l))
        .collect();
    core.sort_by_key(|l| l.0);
    core.dedup();
    println!("limit {km_h} km/h on {} links beside homes; cordon on blocks {blocks:?}, {} links past them", homes.len(), core.len());
    println!(
        "charge  homes' streets  crossing in a day  vehicle-km beside homes  past the offices  elsewhere  vehicle trips  walked and cycled, h  average dwelling's Lden  loudest home  loudest block  relative risk"
    );
    for &charge in &charges {
        for signed in [false, true] {
            let mut game = Game::load(&root)?;
            game.set_cordon(Cordon { blocks: blocks.clone(), charge })?;
            if signed {
                game.set_street_limit(&homes, limit)?;
            }
            let g = game.lens().meso().graph();
            let (mut beside, mut past, mut rest) = (0.0, 0.0, 0.0);
            for hour in game.vehicles_by_hour() {
                for (l, (cars, heavy)) in hour.into_iter().enumerate() {
                    let km = (cars + heavy) * 3600.0 * g.link(LinkId(l)).length / 1e3;
                    if homes.contains(&LinkId(l)) {
                        beside += km;
                    } else if core.contains(&LinkId(l)) {
                        past += km;
                    } else {
                        rest += km;
                    }
                }
            }
            let (mut crossing, mut vehicles, mut active) = (0.0, 0.0, 0.0);
            for h in 0..24 {
                crossing += game.crossing_in(h) * 3600.0;
                vehicles += game.trips_in(h).0.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
                let t = game.travel(h);
                active += t.walking + t.cycling;
            }
            let (mut heard, mut risk, mut all, mut home) = (0.0, 0.0, 0.0, f64::NEG_INFINITY);
            let levels = game.block_lden(&n);
            for l in &levels {
                let on = game
                    .city()
                    .demand
                    .blocks
                    .iter()
                    .filter(|b| (b.column, b.row) == (l.column, l.row))
                    .filter_map(|b| b.dwellings)
                    .fold(0.0, |a, b| a + b);
                let db = l.db.unwrap_or(0.0);
                heard += on * db;
                risk += on * l.db.map_or(0.0, |d| ihd.relative_risk(d));
                all += on;
                if on > 0.0 {
                    home = home.max(db);
                }
            }
            let loudest = levels.iter().filter_map(|l| l.db).fold(f64::NEG_INFINITY, f64::max);
            println!(
                "{charge:>6.1}  {:>14}  {crossing:>17.0}  {beside:>23.0}  {past:>16.0}  {rest:>9.0}  {vehicles:>13.0}  {active:>20.1}  {:>23.2}  {home:>12.2}  {loudest:>13.2}  {:>13.5}",
                if signed { "signed" } else { "unsigned" },
                heard / all,
                risk / all,
            );
        }
    }
    Ok(())
}
