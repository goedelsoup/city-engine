//! The three price index series civic-infrastructure's pack exports, and how far apart they carry
//! the city's dollars. It prints each series as the pack holds it; the value each takes for every
//! price year the ledger uses, read by the game (`index_year`), a quarterly series' year being
//! the mean of the quarters it prints (gameplay default `quarterly-index-year`), the game's step
//! and not the corpus's, with how many printed values it rests on; the factor each carries a
//! dollar of each price year into 2022, ENR's last year, and into 2025, CPI-U's last, beside
//! CPI-U's; the charge for building the ring round the grid (`StarterCity::ring`), in the dollars
//! of its build year, carried into both by each series that prints both years; and the budget's
//! lines by price year carried into 2025 by CPI-U, as the game carries them (`ledger-price-index`),
//! and by the NHCCI where it prints the year. A series that prints nothing for a year carries
//! nothing from it; no year is filled in. A probe; output is evidence about the engine, never
//! about cities.
//!
//!     cargo run --release -p game --example price-index-probe

use game::{
    by_price_year, carry_by, index_year, index_year_rule, BudgetDefaults, Game, Ledger, LedgerDefaults, PriceCarry, StreetBuildingDefaults,
};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let rule = index_year_rule(&root)?;
    let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
    let series: Vec<&pack::PriceIndex> = ci.price_indices.iter().collect();
    let short = |s: &pack::PriceIndex| -> &'static str {
        if s.node.contains("bls-cpi-u") {
            "CPI-U"
        } else if s.node.contains("enr-") {
            "ENR's CCI"
        } else if s.node.contains("fhwa-") {
            "NHCCI"
        } else {
            "another"
        }
    };
    println!("civic-infrastructure's pack exports {} price index series, each as printed; a quarterly series' year is read as the mean of the quarters it prints (quarterly-index-year = {rule:?}), the game's step, not the corpus's", series.len());
    for s in &series {
        let (first, last) = (&s.values[0].year, &s.values[s.values.len() - 1].year);
        let base = s.base.as_deref().map_or_else(|| "no base printed".to_string(), |b| format!("base {b}"));
        println!(
            "  {}: {} ({}), {:?}, {first} to {last}, {} values, {base}, {:?}",
            short(s),
            s.label,
            s.node,
            s.period,
            s.values.len(),
            s.tier
        );
    }
    let c = PriceCarry::load(&root)?;
    let game_by = short(&c.series);
    println!("the game carries its ledger by {game_by} into {} dollars (ledger-price-index)", c.to);

    let budget = BudgetDefaults::load(&root)?;
    let lines = Game::load(&root)?.budget(&budget, 100.0)?;
    let mut years: Vec<u16> = by_price_year(&lines).iter().map(|&(y, _, _)| y).collect();
    for y in [2021, 2022] {
        if !years.contains(&y) {
            years.push(y);
        }
    }
    years.sort_unstable();
    // A quarterly series' year that rests on fewer than four quarters is a part of the year.
    let of = |n: usize, y: u16, s: &pack::PriceIndex| match (s.period, n) {
        (pack::IndexPeriod::Quarterly, n) if n < 4 => {
            format!(" ({y} from {n} quarter{}, a part of the year)", if n == 1 { "" } else { "s" })
        }
        _ => String::new(),
    };
    // Both ends of a carry, the one once where the years are the same.
    let ends = |a: usize, y: u16, b: usize, to: u16, s: &pack::PriceIndex| if y == to { of(a, y, s) } else { of(a, y, s) + &of(b, to, s) };
    println!("each series' value for the price years the ledger uses");
    for &y in &years {
        let cells: Vec<String> = series
            .iter()
            .map(|s| match index_year(s, y, rule) {
                Some((v, n)) => format!("{} {v:.4}{}", short(s), of(n, y, s)),
                None => format!("{} not printed", short(s)),
            })
            .collect();
        println!("  {y}: {}", cells.join("; "));
    }
    let cpi = series.iter().find(|s| short(s) == "CPI-U").ok_or("no CPI-U")?;
    for to in [2022u16, 2025] {
        println!("factors into {to} dollars from each price year, each series against CPI-U's");
        for &y in &years {
            let Some((base, _, _)) = carry_by(cpi, rule, 1.0, y, to) else { continue };
            let cells: Vec<String> = series
                .iter()
                .map(|s| match carry_by(s, rule, 1.0, y, to) {
                    Some((f, a, b)) if short(s) == "CPI-U" => format!("{} {f:.4}{}", short(s), ends(a, y, b, to, s)),
                    Some((f, a, b)) => format!("{} {f:.4} ({:+.1}%){}", short(s), 100.0 * (f / base - 1.0), ends(a, y, b, to, s)),
                    None => format!("{} not printed", short(s)),
                })
                .collect();
            println!("  {y}: {}", cells.join("; "));
        }
    }

    let b = StreetBuildingDefaults::load(&root)?;
    let l = LedgerDefaults::load(&root)?;
    let mut game = Game::load(&root)?;
    game.open_ledger(Ledger::new(game.budget(&budget, 100.0)?, &b, &l));
    let ring = game.city().ring();
    game.build(&ring, &StreetBuildingDefaults { construction: 0.0, ..b })?;
    game.run_works();
    let ledger = game.ledger().ok_or("no ledger")?;
    for e in ledger.entries() {
        println!("the ring's charge, {}: {:+.1} thousand {} dollars", e.label, e.amount / 1e3, e.year);
        for to in [2022u16, 2025] {
            let base = carry_by(cpi, rule, e.amount, e.year, to).map(|(v, _, _)| v);
            let cells: Vec<String> = series
                .iter()
                .filter_map(|s| {
                    let (v, a, bb) = carry_by(s, rule, e.amount, e.year, to)?;
                    let against = match base {
                        Some(base) if short(s) != "CPI-U" => format!(" ({:+.1}% against CPI-U's)", 100.0 * (v / base - 1.0)),
                        _ => String::new(),
                    };
                    Some(format!("{} {:+.1}{against}{}", short(s), v / 1e3, ends(a, e.year, bb, to, s)))
                })
                .collect();
            println!("  in {to} dollars: {}", if cells.is_empty() { "no series prints both years".to_string() } else { cells.join("; ") });
        }
    }

    let nhcci = series.iter().find(|s| short(s) == "NHCCI").ok_or("no NHCCI")?;
    println!("the budget's lines a year by price year, thousands, carried into 2025 dollars by {game_by}, the game's, and by the NHCCI where it prints the year");
    for (y, spends, takes) in by_price_year(&lines) {
        let by = |s: &pack::PriceIndex| match carry_by(s, rule, 1.0, y, 2025) {
            Some((f, a, b)) => {
                format!("{} spends {:.1}, takes {:.1}{}", short(s), spends * f / 1e3, takes * f / 1e3, ends(a, y, b, 2025, s))
            }
            None => format!("{} not printed", short(s)),
        };
        println!("  {y}: spends {:.1}, takes {:.1}; {}; {}", spends / 1e3, takes / 1e3, by(cpi), by(nhcci));
    }
    Ok(())
}
