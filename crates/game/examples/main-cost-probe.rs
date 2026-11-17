//! What the starter city's water main renewal would cost under every water main cost line
//! civic-infrastructure's pack exports, beside the one the game prices it at. It renews the mains
//! as the game does (`Game::main_replacement_costs`, a century at the gameplay defaults
//! `water-main-replacement-break-rate`, `water-main-replacement-cost` and its key), takes the
//! length relaid, and prices that length at each exported line a foot or a mile, every band of a
//! line given by band, each in its own year's dollars and with the scope the pack quotes. Then,
//! as the engine's arithmetic and not the corpus's, it carries each into 2023, the game's cost's
//! year, by CPI-U and by the NHCCI, and into 2022, ENR's last year, by ENR's CCI, where the
//! series prints both years (`carry_by`); nothing is carried from a year no series prints, and
//! no year is filled in. The lines are estimates, charge schedules and news figures with the
//! scopes the pack quotes, not bids or outturns, and none is named for a city's use. A probe;
//! output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example main-cost-probe

use game::{carry_by, index_year, index_year_rule, Game, MainRenewalDefaults, WaterDefaults};

const FOOT: f64 = 0.3048;
const MILE: f64 = 1609.344;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let w = WaterDefaults::load(&root)?;
    let r = MainRenewalDefaults::load(&root, &w)?;
    let rule = index_year_rule(&root)?;
    let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
    let years = 100.0;

    let mains = game.mains(&w);
    let km: f64 = mains.iter().map(|m| m.km).sum();
    let costs = game.main_replacement_costs(&w, &r, years);
    let replacements: usize = costs.iter().map(Vec::len).sum();
    let relaid: f64 = mains.iter().zip(&costs).map(|(m, c)| c.len() as f64 * m.km * 1000.0).sum();
    let game_dollars: f64 = costs.iter().flatten().map(|&(_, d)| d).sum();
    println!(
        "the game prices a replaced main at {:.0} {} dollars a foot: {} at {:?} (water-main-replacement-cost, water-main-replacement-cost-key)",
        r.cost.1 * FOOT,
        r.year,
        r.cost.0,
        r.key
    );
    println!(
        "the starter city's renewal over {years:.0} years: {} mains, {km:.2} km, laid at {} and replaced at {} breaks/km/yr; {replacements} replacements relay {:.2} km ({:.0} ft, {:.2} mi), {:.0} thousand {} dollars as the game prices it, {:.2} thousand a km of network a year",
        mains.len(),
        w.initial,
        r.replace_at,
        relaid / 1000.0,
        relaid / FOOT,
        relaid / MILE,
        game_dollars / 1e3,
        r.year,
        game_dollars / 1e3 / years / km
    );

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
    println!("the pack's price index series, each as printed, a quarterly year the mean of the quarters printed ({rule:?}):");
    for s in &ci.price_indices {
        println!("  {}: {} to {}, {} values, {:?}", short(s), s.values[0].year, s.values[s.values.len() - 1].year, s.values.len(), s.tier);
    }
    // (series, year carried into): 2023 is the game's cost's year; ENR prints nothing after 2022.
    let carries: Vec<(&pack::PriceIndex, u16)> =
        ci.price_indices.iter().map(|s| (s, if index_year(s, 2023, rule).is_some() { 2023 } else { 2022 })).collect();

    let lines: Vec<&pack::Cost> = ci.costs.iter().filter(|c| c.node.contains("water-main")).collect();
    println!(
        "{} water main cost lines exported; each below in its own year's dollars a foot, the renewal's {:.2} km priced at it, and carried as the engine's arithmetic where a series prints both years:",
        lines.len(),
        relaid / 1000.0
    );
    let is_foot = |c: &pack::Cost| c.unit.to_string().ends_with("/ft");
    let is_mile = |c: &pack::Cost| c.unit.to_string().ends_with("/mi");
    for c in &lines {
        if !is_foot(c) && !is_mile(c) {
            println!("  {}: in {}, not a length of main; not priced", c.node, c.unit);
            continue;
        }
        println!("  {} ({:?}, {}): {}", c.node.trim_start_matches("lifecycle-cost/").trim_end_matches(".yml"), c.tier, c.unit, c.label);
        println!("    scope: {}", c.scope.span);
        if let Some(n) = &c.scope.note {
            println!("    note: {n}");
        }
        if let Some(n) = &c.source.note {
            println!("    source note: {n}");
        }
        let values: Vec<(String, f64)> = match (&c.by_key, c.value) {
            (Some(keys), _) => keys.iter().map(|k| (k.key.clone(), k.value)).collect(),
            (None, Some(v)) => vec![(String::new(), v)],
            (None, None) => vec![],
        };
        for (key, v) in values {
            let per_m = c.unit.to_si(v);
            let year = c.unit.year;
            let dollars = per_m * relaid;
            let mut line = format!(
                "    {}{v} {}: {:.1} dollars a foot, {:.0} a mile; renewal {:.0} thousand {year} dollars, {:.2} thousand a km a year",
                if key.is_empty() { String::new() } else { format!("{key}: ") },
                c.unit,
                per_m * FOOT,
                per_m * MILE,
                dollars / 1e3,
                dollars / 1e3 / years / km
            );
            if year == r.year {
                line.push_str(&format!(", {:.3} of the game's", per_m / r.cost.1));
            }
            println!("{line}");
            let mut carried = Vec::new();
            for &(s, to) in &carries {
                if to == year {
                    continue;
                }
                match carry_by(s, rule, per_m * FOOT, year, to) {
                    Some((a_foot, of_from, of_to)) => {
                        let beside =
                            if to == r.year { format!(", {:.3} of the game's", a_foot / (r.cost.1 * FOOT)) } else { String::new() };
                        let parts = if of_from + of_to > 2 { format!(" ({of_from} and {of_to} quarters)") } else { String::new() };
                        carried.push(format!(
                            "{:.1} a foot in {to} by {}{parts}, renewal {:.0} thousand{beside}",
                            a_foot,
                            short(s),
                            a_foot / FOOT * relaid / 1e3
                        ));
                    }
                    None => carried.push(format!("nothing by {} into {to}: it prints no {year}", short(s))),
                }
            }
            if !carried.is_empty() {
                println!("      carried: {}", carried.join("; "));
            }
        }
    }
    Ok(())
}
