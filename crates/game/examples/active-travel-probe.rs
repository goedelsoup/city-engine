//! What a cordon charge does to the walking and cycling the starter city's trips make in play,
//! and what WHO HEAT would make of it. A charge on the office blocks (ITE 710), in 1990 dollars,
//! is swept from none to 4; at each the game splits its trips again, and the probe sums over the
//! day the person trips its light vehicles carry, the hours they walk and cycle, and the
//! vehicles crossing into the blocks. A trip walked or cycled takes its whole length, beyond
//! the gates as well. HEAT is stated per time a person walks or cycles a week, and the game holds
//! trips, not people, so the probe gives it a worker whose every one of the gameplay default's
//! commutes a week walks and cycles the day's mean per person trip: a reading of the engine's
//! mean trip, not of anyone in the city. Walking and cycling are printed apart and not added,
//! as the pack gives no rule for combining them. Output is evidence about the engine, never
//! about cities.
//!
//!     cargo run --release -p game --example active-travel-probe

use game::{Cordon, Game, HeatDefaults};

const WEEK: f64 = 7.0 * 86_400.0;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let mut game = Game::load(&root)?;
    let heat = HeatDefaults::load(&root)?;
    let blocks: Vec<(usize, usize)> = game.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
    println!("HEAT set {}; {} commutes a week; the office blocks {blocks:?}", heat.set, heat.commutes);
    println!("charge  person trips  walked h  cycled h  cross in  min walked  min cycled  walking   cycling");
    println!("                   a day      a day     a day     a day     a week     a week  risk off  risk off");
    for charge in [0.0, 0.5, 1.0, 2.0, 4.0] {
        game.set_cordon(Cordon { blocks: blocks.clone(), charge })?;
        let (mut persons, mut walked, mut cycled, mut crossing) = (0.0, 0.0, 0.0, 0.0);
        for h in 0..24 {
            let a = game.active_travel(h);
            persons += a.persons * 3600.0;
            walked += a.walking * 3600.0;
            cycled += a.cycling * 3600.0;
            crossing += game.crossing_in(h) * 3600.0;
        }
        let (walk_week, bike_week) = (walked / persons * heat.commutes, cycled / persons * heat.commutes);
        println!(
            "{charge:>6.1}  {persons:>12.0}  {:>8.1}  {:>8.1}  {crossing:>8.0}  {:>10.2}  {:>10.2}  {:>8.5}  {:>8.5}",
            walked / 3600.0,
            cycled / 3600.0,
            walk_week / 60.0,
            bike_week / 60.0,
            heat.walking.risk_reduction(walk_week / WEEK),
            heat.cycling.risk_reduction(bike_week / WEEK),
        );
    }
    Ok(())
}
