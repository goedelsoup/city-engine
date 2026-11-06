//! What the starter city's streets cost to keep up as the game improves them: each link's
//! improvements over `years` if given, else 60 (`Game::improvements`), priced at HERS-ST's
//! national average a lane-mile for its class's cost class and the urban area size of the
//! gameplay default `street-cost-urban-area-size` (`Game::improvement_costs`). It prints the
//! prices, the city's lane-km, what each year's improvements cost and what they all come to,
//! in the costs' own year's dollars: the engine holds no price index, so nothing is in today's.
//! The costs are planning-model averages with the scope the pack quotes, not a bid or an
//! outturn. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example street-budget-probe -- [years]

use game::{Game, PavementDefaults, StreetCostDefaults};
use sim_core::pavement::Treatment;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let p = PavementDefaults::load(&root)?;
    let c = StreetCostDefaults::load(&root, &p)?;
    let years: f64 = std::env::args().nth(1).map_or(Ok(60.0), |y| y.parse().map_err(|_| format!("not a number: {y}")))?;
    let mile = 1609.344;
    println!("HERS-ST costs, {} column, thousands of {} dollars a lane-mile:", c.size, c.year);
    for (arterial, class) in [(false, &p.class), (true, &p.arterial.0)] {
        let costs = if arterial { &c.arterial } else { &c.collector };
        println!(
            "  {class}: resurface {:.0} ({}), reconstruct {:.0} ({})",
            c.per_lane_metre(arterial, Treatment::Resurface) * mile / 1e3,
            costs[0].0,
            c.per_lane_metre(arterial, Treatment::Reconstruct) * mile / 1e3,
            costs[1].0
        );
    }
    let lane_km: f64 = game.lane_metres().iter().sum::<f64>() / 1e3;
    let costs = game.improvement_costs(&p, &c, years);
    let mut by_year: Vec<(f64, usize, f64)> = Vec::new();
    for &(y, _, dollars) in costs.iter().flatten() {
        match by_year.iter_mut().find(|(at, _, _)| *at == y) {
            Some((_, n, d)) => {
                *n += 1;
                *d += dollars;
            }
            None => by_year.push((y, 1, dollars)),
        }
    }
    by_year.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total: f64 = by_year.iter().map(|b| b.2).sum();
    println!("{} links, {lane_km:.2} lane-km, over {years} yr:", costs.len());
    for (y, n, d) in &by_year {
        println!("  year {y:>4}: {n:>2} links improved, {:>8.0} thousand {} dollars", d / 1e3, c.year);
    }
    println!(
        "  in all {:.0} thousand {} dollars, {:.1} thousand a year, {:.2} thousand a lane-km a year",
        total / 1e3,
        c.year,
        total / 1e3 / years,
        total / 1e3 / years / lane_km
    );
    Ok(())
}
