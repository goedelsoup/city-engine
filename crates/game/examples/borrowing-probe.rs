//! How the city's ledger borrows (`BorrowingDefaults`, `Ledger::borrow`): for the starter city
//! as founded, its takings a year carried into 2025 dollars by CPI-U and the debt limit they
//! give, then the ring round the grid (`StarterCity::ring`) built at once on an empty ledger
//! and run until its works open (`Game::run_works`), what it leaves owed, how many crosses of four segments through a block (as in `ledger-probe`)
//! could be built after it before the limit refuses one, and, at borrowing rates of 0, 2, 4 and
//! 8% a budget year, the budget years until nothing is owed and the interest paid by then,
//! booked in steps of a hundredth of a budget year. Last, with a limit of one budget year's
//! takings, the budget years the founded city must save before the ring is not refused. Spending
//! is averaged over 100 years, as the viewer's is, and the lines are held as the ring leaves them.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example borrowing-probe

use game::{carried, BorrowingDefaults, BudgetDefaults, Game, Ledger, LedgerDefaults, Segment, StreetBuildingDefaults};

/// The four segments from the sides of block (`column`, `row`) to its middle.
fn cross(column: usize, row: usize) -> Vec<Segment> {
    let (x, y) = (2 * column, 2 * row);
    let line = |p: [usize; 2], q: [usize; 2]| Segment::new(p, q).expect("neighbours on a line");
    vec![line([x, y - 1], [x, y]), line([x, y], [x, y + 1]), line([x - 1, y], [x, y]), line([x, y], [x + 1, y])]
}

const STEP: f64 = 0.01;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let budget = BudgetDefaults::load(&root)?;
    let b = StreetBuildingDefaults::load(&root)?;
    let d = LedgerDefaults::load(&root)?;
    let borrowing = BorrowingDefaults::load(&root)?;
    let step = STEP * 86400.0 / d.years_per_day;
    let open = |game: &mut Game, rate: f64, limit: f64| -> Result<(), String> {
        let mut l = Ledger::new(game.budget(&budget, 100.0)?, &b, &d);
        l.borrow(BorrowingDefaults { rate, limit, ..borrowing.clone() });
        game.open_ledger(l);
        Ok(())
    };
    let to = borrowing.carry.to;
    println!(
        "borrowing at {}% a budget year, limit {} budget years of takings, in {to} dollars carried by CPI-U; thousands of dollars",
        100.0 * borrowing.rate,
        borrowing.limit
    );
    let mut game = Game::load(&root)?;
    open(&mut game, borrowing.rate, borrowing.limit)?;
    let l = game.ledger().ok_or("no ledger")?;
    let (spends, takes) = carried(l.lines(), &borrowing.carry).ok_or("not carried")?;
    println!(
        "as founded: takes {:.1} and spends {:.1} a year carried; limit {:.1}",
        takes / 1e3,
        spends / 1e3,
        l.debt_limit().unwrap_or(f64::NAN) / 1e3
    );
    let cross_metres = game.city().lane_metres(&cross(1, 1));
    let ring = game.city().ring();
    let instant = StreetBuildingDefaults { construction: 0.0, ..b };
    game.build(&ring, &instant)?;
    game.run_works();
    game.set_ledger_lines(game.budget(&budget, 100.0)?);
    let l = game.ledger().ok_or("no ledger")?.clone();
    let (spends, takes) = carried(l.lines(), &borrowing.carry).ok_or("not carried")?;
    println!(
        "ring built: owed {:.1} of a limit {:.1}; takes {:.1} and spends {:.1} a year carried",
        l.owed().unwrap_or(f64::NAN) / 1e3,
        l.debt_limit().unwrap_or(f64::NAN) / 1e3,
        takes / 1e3,
        spends / 1e3
    );
    let crosses = (0..100).find(|&n| l.build_refusal((n + 1) as f64 * cross_metres).is_some()).unwrap_or(100);
    println!("  crosses of {cross_metres:.0} lane-metres that could follow it at once before one is refused: {crosses}");
    for rate in [0.0, 0.02, 0.04, 0.08] {
        let mut a = l.clone();
        a.borrow(BorrowingDefaults { rate, ..borrowing.clone() });
        let mut years = 0.0;
        while a.owed().is_some_and(|o| o > 0.0) && years < 200.0 {
            a.accrue(step);
            years += STEP;
        }
        println!(
            "  at {:.0}% a year: nothing owed after {years:.2} budget years, interest paid {:.1}",
            100.0 * rate,
            a.interest_paid() / 1e3
        );
    }
    let mut saver = Game::load(&root)?;
    open(&mut saver, borrowing.rate, 1.0)?;
    let ring_metres = saver.city().lane_metres(&ring);
    let mut a = saver.ledger().ok_or("no ledger")?.clone();
    let mut years = 0.0;
    while a.build_refusal(ring_metres).is_some() && years < 200.0 {
        a.accrue(step);
        years += STEP;
    }
    println!(
        "limit 1 budget year of takings: the ring is first not refused after {years:.2} budget years saved, the ledger at {:+.1} carried",
        a.carried(&borrowing.carry).unwrap_or(f64::NAN) / 1e3
    );
    Ok(())
}
