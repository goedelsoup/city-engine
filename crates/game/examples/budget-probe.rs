//! The starter city's budget (`Game::budget`): what improving its streets and renewing its mains
//! cost a year on average over `years` if given, else 100, and what its water charges, property
//! tax and cordon charge take in a year, each line in its own price year's dollars. The cordon
//! is the blocks with offices on them (ITE 710), charged `charge` 1990 dollars a vehicle if
//! given, else none. It then sums what is
//! spent and taken in within each price year and never across them; carrying them into one
//! year's dollars by a price index is the game's choice, which `carried-ledger-probe` shows. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example budget-probe -- [years] [charge]

use game::{by_price_year, BudgetDefaults, Cordon, Game, Side};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let mut game = Game::load(&root)?;
    let b = BudgetDefaults::load(&root)?;
    let number = |n: usize, or: f64| std::env::args().nth(n).map_or(Ok(or), |y| y.parse().map_err(|_| format!("not a number: {y}")));
    let (years, charge): (f64, f64) = (number(1, 100.0)?, number(2, 0.0)?);
    let blocks = game.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
    game.set_cordon(Cordon { blocks, charge })?;
    let crossing: f64 = (0..24).map(|h| game.crossing_in(h) * 3600.0).sum();
    println!(
        "the cordon on the office blocks charges {charge} {} dollars a vehicle; {crossing:.0} vehicles cross in a day, on {} days a year",
        b.cordon.year, b.cordon.days
    );
    let lines = game.budget(&b, years)?;
    println!("the city's budget, thousands of dollars a year, spending averaged over {years} years:");
    for l in &lines {
        let side = match l.side {
            Side::Spends => "spends",
            Side::Takes => "takes ",
        };
        println!("  {side} {:>8.1} in {} dollars  {:<20} ({})", l.a_year / 1e3, l.year, l.label, l.nodes.join(", "));
    }
    println!("by price year, summed only within one:");
    for (y, spends, takes) in by_price_year(&lines) {
        println!("  {y}: spends {:>8.1}, takes {:>8.1}", spends / 1e3, takes / 1e3);
    }
    Ok(())
}
