//! What the city's ledger (`Ledger`) books when streets are built: for the city as founded, a
//! cross of two streets built across a home block and across the mixed block (`Game::build` on
//! the four segments from each block's sides to its middle), and the ring round the grid
//! (`StarterCity::ring`), each opened at once on a ledger opened as the game loads. It prints
//! what building them is charged, then each budget line a year with them open and after one
//! round of development (`DevelopmentDefaults::develop`), and each price year's balance after
//! one budget year and after `years` of the lines as they then stand, at the game's
//! budget years a game day (gameplay default `ledger-years-per-game-day`). Spending on streets
//! and mains is averaged over 100 years, as the viewer's is. A balance is summed only within its
//! price year, and no build is set against takings in another year's dollars. A weekday stands
//! for every day.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example ledger-probe -- [years]

use game::{
    BudgetDefaults, DevelopmentDefaults, FleetDefaults, Game, Ledger, LedgerDefaults, MacroDefaults, MicroDefaults, Segment,
    StreetBuildingDefaults,
};

/// The four segments from the sides of block (`column`, `row`) to its middle.
fn cross(column: usize, row: usize) -> Vec<Segment> {
    let (x, y) = (2 * column, 2 * row);
    let line = |p: [usize; 2], q: [usize; 2]| Segment::new(p, q).expect("neighbours on a line");
    vec![line([x, y - 1], [x, y]), line([x, y], [x, y + 1]), line([x - 1, y], [x, y]), line([x, y], [x + 1, y])]
}

fn main() -> Result<(), String> {
    let years: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|_| format!("not a number: {a}")))?;
    let root = pack::repo_root()?;
    let budget = BudgetDefaults::load(&root)?;
    let b = StreetBuildingDefaults::load(&root)?;
    let l = LedgerDefaults::load(&root)?;
    let d = DevelopmentDefaults::load(&root)?;
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let ring = Game::load(&root)?.city().ring();
    println!("{} budget years a game day; spending averaged over 100 years; thousands of dollars", l.years_per_day);
    let cases: [(&str, Vec<Segment>); 4] =
        [("as founded", vec![]), ("cross on home block (1, 1)", cross(1, 1)), ("cross on mixed block (2, 3)", cross(2, 3)), ("ring", ring)];
    for (name, segments) in cases {
        let mut game = Game::load(&root)?;
        game.set_demand(game.city().demand.clone(), &macro_, Some(&fleet))?;
        game.open_ledger(Ledger::new(game.budget(&budget, 100.0)?, &budget.streets, &b, &l));
        if !segments.is_empty() {
            game.build(&segments, &StreetBuildingDefaults { construction: 0.0, ..b })?;
            game.set_speed(1.0);
            while !game.works().is_empty() {
                game.frame(0.01);
            }
        }
        let open = game.budget(&budget, 100.0)?;
        let (demand, _) = d.develop(game.city())?;
        game.set_demand(demand, &macro_, Some(&fleet))?;
        let grown = game.budget(&budget, 100.0)?;
        game.set_ledger_lines(grown.clone());
        let ledger = game.ledger().ok_or("no ledger")?;
        let charged: Vec<String> =
            ledger.entries().iter().map(|e| format!("{} {:+.1} in {} dollars", e.label, e.amount / 1e3, e.year)).collect();
        println!(
            "{name}: {} links; {}",
            game.lens().meso().graph().link_count(),
            if charged.is_empty() { "nothing charged".to_string() } else { charged.join(", ") }
        );
        for (o, g) in open.iter().zip(&grown) {
            println!(
                "  {:<20} {} dollars a year: open {:>8.1}, after a round of development {:>8.1}",
                o.label,
                o.year,
                o.a_year / 1e3 + 0.0,
                g.a_year / 1e3 + 0.0
            );
        }
        let balances = |span: f64| {
            let mut after = ledger.clone();
            after.accrue(span * 86400.0 / l.years_per_day);
            let cells: Vec<String> = after.accounts().iter().map(|(y, v)| format!("{y} {:+.1}", v / 1e3 + 0.0)).collect();
            cells.join(", ")
        };
        println!("  balance after 1 budget year: {}", balances(1.0));
        println!("  balance after {years} budget years: {}", balances(years));
    }
    Ok(())
}
