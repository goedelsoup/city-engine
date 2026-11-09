//! What a levy on building homes does to development and what the city takes: for each levy
//! the viewer's `V` steps through, a share of construction cost (`DevelopmentDefaults::levy`),
//! the price against the mean at which new floor for living breaks even, then `rounds` rounds of
//! development of the starter city (`Game::develop`) on a ledger opened as the game loads, each
//! with the dwellings added, the blocks whose homes grew, what the levy took on them and the
//! property tax a year the city then levies (`Game::property_tax`), both in dollars of the levy's
//! value's year (gameplay default `levy-dwelling-value`), the property tax's too. No trips are
//! split by mode and no heavy trips are worked out.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example levy-probe -- [rounds]

use game::{BudgetDefaults, DevelopmentDefaults, Game, Ledger, LedgerDefaults, LevyDefaults, MacroDefaults, StreetBuildingDefaults};
use sim_core::proforma::ProForma;

const LEVIES: [f64; 4] = [0.0, 0.05, 0.1, 0.2];

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(5), |a| a.parse().map_err(|_| format!("not a number: {a}")))?;
    let root = pack::repo_root()?;
    let budget = BudgetDefaults::load(&root)?;
    let (b, l) = (StreetBuildingDefaults::load(&root)?, LedgerDefaults::load(&root)?);
    let levy = LevyDefaults::load(&root)?;
    let macro_ = MacroDefaults::load(&root)?;
    let free = DevelopmentDefaults::load(&root)?;
    println!(
        "a dwelling worth {:.0} {} dollars at the mean ({}) costs {:.0} to build; thousands of {} dollars",
        levy.value,
        levy.year,
        levy.node,
        free.pro_forma.cost(levy.value),
        levy.year
    );
    for share in LEVIES {
        let d = DevelopmentDefaults { levy: share, ..free.clone() };
        let mut game = Game::load(&root)?;
        game.open_ledger(Ledger::new(game.budget(&budget, 100.0)?, &budget.streets, &b, &l));
        let tax = |g: &Game| -> Result<f64, String> { Ok(g.property_tax(&budget.tax, &d.values(g.city())?, &d.founded)) };
        let dwellings = |g: &Game| g.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum::<f64>();
        println!(
            "levy {:.0}%: {:.1} a dwelling; homes break even at {:.4} times the mean; {:.0} dwellings, tax {:.1} a year",
            100.0 * share,
            d.levy_a_dwelling(&levy) / 1e3,
            ProForma { levy: share, ..d.pro_forma }.break_even(),
            dwellings(&game),
            tax(&game)? / 1e3
        );
        for round in 1..=rounds {
            let before = dwellings(&game);
            let grown = game.develop(&d, &levy, None, &macro_, None)?;
            let homes: Vec<String> = grown.iter().filter(|g| g.living).map(|g| format!("({}, {})", g.column, g.row)).collect();
            let taken: f64 =
                game.ledger().ok_or("no ledger")?.entries().iter().filter(|e| e.label == "development levy").map(|e| e.amount).sum();
            println!(
                "  round {round}: +{:.0} dwellings on {}; levy taken so far {:.1}; tax {:.1} a year",
                dwellings(&game) - before,
                if homes.is_empty() { "no block".to_string() } else { homes.join(" ") },
                taken / 1e3 + 0.0,
                tax(&game)? / 1e3
            );
        }
    }
    Ok(())
}
