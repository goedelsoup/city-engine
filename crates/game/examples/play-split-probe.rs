//! What the game's mode split does to the starter city's trips in play, and what a cordon
//! charge on its office blocks then does to them. It loads the game as the viewer does, with
//! its trips split by Model 26W on the gameplay defaults' traveller, and prints, for the day
//! and for the busiest hour, the vehicles ITE's rates give and the vehicles the split runs.
//! It then charges the vehicles driving into the blocks with offices on them (ITE 710) from
//! outside them, at the charges given, else 0, 0.5, 1, 2 and 4 1990 dollars, and prints the
//! vehicles crossing inward in the busiest hour and what all the city's trips run. Output is
//! evidence about the engine and its defaults, never about cities.
//!
//!     cargo run --release -p game --example play-split-probe -- [charges...]

use game::{busiest_hour, Cordon, Game, MacroDefaults, Place};
use sim_core::assign::Trips;

fn main() -> Result<(), String> {
    let mut charges: Vec<f64> =
        std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    if charges.is_empty() {
        charges = vec![0.0, 0.5, 1.0, 2.0, 4.0];
    }
    let root = pack::repo_root()?;
    let mut game = Game::load(&root)?;
    let hour = busiest_hour(game.city(), &MacroDefaults::load(&root)?);
    let per_hour = |t: &[Trips]| t.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
    let (mut day_split, mut day_ite) = (0.0, 0.0);
    for h in 0..24 {
        let (split, ite) = game.trips_in(h);
        day_split += per_hour(split);
        day_ite += per_hour(ite);
    }
    let (split, ite) = game.trips_in(hour);
    println!(
        "the day: {day_ite:.0} vehicles by ITE's rates, {day_split:.0} split, {:.3} of ITE; {hour:02}:00: {:.0} and {:.0} veh/h, {:.3}",
        day_split / day_ite,
        per_hour(ite),
        per_hour(split),
        per_hour(split) / per_hour(ite)
    );
    let city = game.city().clone();
    let core: Vec<(usize, usize)> = city.demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
    let ends = city.ends();
    let inside = |link, on: bool| {
        ends.iter()
            .find(|e| if on { e.on.contains(&link) } else { e.off.contains(&link) })
            .is_some_and(|e| matches!(e.place, Place::Block(c, r, _) if core.contains(&(c, r))))
    };
    println!("the cordon: the blocks {core:?}");
    let mut first = None;
    for charge in charges {
        game.set_cordon(Cordon { blocks: core.clone(), charge })?;
        let (split, _) = game.trips_in(hour);
        let inward: f64 = split.iter().filter(|t| !inside(t.origin, true) && inside(t.destination, false)).map(|t| t.rate * 3600.0).sum();
        let base = *first.get_or_insert(inward);
        println!(
            "  charge {charge:.2} 1990 dollars: {inward:.0} veh/h cross inward at {hour:02}:00, {:+.1}% against the first; the city's trips {:.0} veh/h",
            (inward / base - 1.0) * 100.0,
            per_hour(split)
        );
    }
    Ok(())
}
