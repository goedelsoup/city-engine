//! The city's budget and ledger carried into one year's dollars by the price index gameplay
//! default `ledger-price-index` names (`PriceCarry`), as the M readout carries them. It prints
//! the factor carrying each price year the budget uses, the budget a year by price year and
//! carried, and, for the city as founded and with the ring round the grid
//! (`StarterCity::ring`) built at once, what is charged, each account and the carried balance
//! after 1 and after `years` budget years, and the first whole budget year, up to 200, at which
//! the carried balance is not below zero. Spending is averaged over 100 years, as the viewer's
//! is. Last it carries the ring's charge from its price year to 2022, ENR's last, by CPI-U and by
//! ENR's Construction Cost Index, both as civic-infrastructure's pack prints them, to show how far
//! the series part over a street's cost; the game carries by CPI-U alone. A weekday stands for every day.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example carried-ledger-probe -- [years]

use game::{by_price_year, carried, BudgetDefaults, Game, Ledger, LedgerDefaults, PriceCarry, StreetBuildingDefaults};

fn main() -> Result<(), String> {
    let years: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|_| format!("not a number: {a}")))?;
    let root = pack::repo_root()?;
    let budget = BudgetDefaults::load(&root)?;
    let b = StreetBuildingDefaults::load(&root)?;
    let l = LedgerDefaults::load(&root)?;
    let c = PriceCarry::load(&root)?;
    let to = c.to;
    println!("carried into {to} dollars by {} ({}); thousands of dollars", c.series.label, c.series.node);
    if let Some(n) = c.note() {
        println!("  its {to}: {n}");
    }
    let lines = Game::load(&root)?.budget(&budget, 100.0)?;
    for (y, spends, takes) in by_price_year(&lines) {
        let f = c.carry(1.0, y).ok_or(format!("{y} not printed"))?;
        println!("  {y}: factor {f:.4}; spends {:>8.1}, takes {:>8.1} a year", spends / 1e3, takes / 1e3);
    }
    let (spends, takes) = carried(&lines, &c).ok_or("a price year not printed")?;
    println!("  all carried: spends {:>8.1}, takes {:>8.1}, net {:+.1} a year", spends / 1e3, takes / 1e3, (takes - spends) / 1e3);
    let mut ring_charge = None;
    for (name, ring) in [("as founded", false), ("ring", true)] {
        let mut game = Game::load(&root)?;
        game.open_ledger(Ledger::new(game.budget(&budget, 100.0)?, &b, &l));
        if ring {
            let segments = game.city().ring();
            game.build(&segments, &StreetBuildingDefaults { construction: 0.0, ..b })?;
            game.set_speed(1.0);
            while !game.works().is_empty() {
                game.frame(0.01);
            }
            game.set_ledger_lines(game.budget(&budget, 100.0)?);
        }
        let ledger = game.ledger().ok_or("no ledger")?;
        let charged: Vec<String> = ledger
            .entries()
            .iter()
            .map(|e| {
                ring_charge = Some((e.amount, e.year));
                format!(
                    "{} {:+.1} in {} dollars, {:+.1} carried",
                    e.label,
                    e.amount / 1e3,
                    e.year,
                    c.carry(e.amount, e.year).unwrap_or(f64::NAN) / 1e3
                )
            })
            .collect();
        println!("{name}: {}", if charged.is_empty() { "nothing charged".to_string() } else { charged.join(", ") });
        let after = |span: f64| {
            let mut a = ledger.clone();
            a.accrue(span * 86400.0 / l.years_per_day);
            a
        };
        for span in [1.0, years] {
            let a = after(span);
            let cells: Vec<String> = a.accounts().iter().map(|(y, v)| format!("{y} {:+.1}", v / 1e3 + 0.0)).collect();
            println!("  after {span} budget years: {}; carried {:+.1}", cells.join(", "), a.carried(&c).unwrap_or(f64::NAN) / 1e3 + 0.0);
        }
        let even = (0..=200).find(|&y| after(y as f64).carried(&c).is_some_and(|v| v >= 0.0));
        println!(
            "  carried balance first not below zero: {}",
            even.map_or("not within 200 budget years".to_string(), |y| format!("after {y} budget years"))
        );
    }
    let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
    let enr = ci.price_indices.iter().find(|s| s.node.contains("enr-")).ok_or("no ENR series")?;
    let cpi = &c.series;
    if let Some((amount, year)) = ring_charge {
        let from = year.to_string();
        let by = |s: &pack::PriceIndex| Some(amount * s.get("2022")? / s.get(&from)?);
        if let (Some(a), Some(e)) = (by(cpi), by(enr)) {
            println!(
                "the ring's charge {:+.1} in {year} dollars, in 2022 dollars: by CPI-U {:+.1}, by ENR's CCI {:+.1}; ENR's {:+.1}% against CPI-U's",
                amount / 1e3,
                a / 1e3,
                e / 1e3,
                100.0 * (e / a - 1.0)
            );
        }
    }
    Ok(())
}
