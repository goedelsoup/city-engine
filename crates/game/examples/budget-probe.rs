//! The starter city's budget (`Game::budget`): what improving its streets and renewing its mains
//! cost a year on average over `years` if given, else 100, and what its water charges and
//! property tax take in a year, each line in its own price year's dollars. It then sums what is
//! spent and taken in within each price year and never across them: the engine holds no price
//! index, so the city's balance is not one number. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example budget-probe -- [years]

use game::{by_price_year, BudgetDefaults, Game, Side};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let b = BudgetDefaults::load(&root)?;
    let years: f64 = std::env::args().nth(1).map_or(Ok(100.0), |y| y.parse().map_err(|_| format!("not a number: {y}")))?;
    let lines = game.budget(&b, years);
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
