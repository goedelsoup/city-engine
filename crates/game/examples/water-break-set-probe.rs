//! The starter city's water mains under every Shamir and Howard fit civic-infrastructure holds:
//! the mains as the game lays them (`Game::mains`: every main at the gameplay default
//! `water-main-initial-break-rate`, a drawn over the pack's restated range), then the same mains
//! laid under the pack's other set (Kleiner and Rajani 2002's network fit, at the game's initial
//! rate and at the fit's own N(t0), which is a network's rate in 1973 and not new pipe's), under
//! the two fits by material the corpus holds and the pack leaves out (Kleiner, McDonald and
//! Rajani 2003's cast iron of 1961–71 and ductile iron of 1972–77, `MainBreakFitDefaults`) and
//! under the range from the 0.1 breaks a kilometre a year Kleiner and Rajani 2004 assume at age
//! zero. For each, twenty years at a time over `years` if given, else 100: the network's rate at
//! the span's start a kilometre a year and per hundred miles, the breaks expected over the span
//! never renewed and renewed at `water-main-replacement-break-rate`, the renewed network's mean
//! rate, and the mains replaced; then a main's life to replacement and the renewal's cost a
//! kilometre a year. After them, a main's life to the replacement level over a grid of starting
//! rates and coefficients, and the game's mains renewed at lower levels. Per hundred miles is the
//! engine's arithmetic (one a kilometre a year is 160.9344 per hundred miles a year), printed so
//! the rates read beside utility surveys that count that way; nothing here reads one. A probe;
//! output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example water-break-set-probe -- [years]

use game::{Game, MainBreakFitDefaults, MainRenewalDefaults, WaterDefaults};
use sim_core::water::BreakRate;

const PER_100_MI: f64 = 160.9344;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let w = WaterDefaults::load(&root)?;
    let r = MainRenewalDefaults::load(&root, &w)?;
    let f = MainBreakFitDefaults::load(&root)?.fits;
    let years: f64 = std::env::args().nth(1).map_or(Ok(100.0), |y| y.parse().map_err(|_| format!("not a number: {y}")))?;
    let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
    let model = ci.models.iter().find(|m| m.node == binding::SHAMIR_HOWARD_NODE).ok_or("no break model")?;
    let other = model.parameter_sets.iter().find(|s| s.id != w.set).ok_or("the pack has one set")?;
    let value = |name: &str| other.get(name).and_then(|p| p.value).ok_or(format!("the set {} has no {name}", other.id));
    let (kr_a, kr_n) = (value("a")?, value("n_t0")?);
    let km: f64 = game.mains(&w).iter().map(|m| m.km).sum();
    println!(
        "{} mains, {km:.2} km; the game lays each at {} breaks/km/yr with a over {} to {} /yr ({}), replaces at {} breaks/km/yr ({:.1} per 100 mi·yr) at {:.0} {} dollars a foot; fits read around the pack at {:?}",
        game.mains(&w).len(),
        w.initial,
        w.a.0,
        w.a.1,
        w.set,
        r.replace_at,
        r.replace_at * PER_100_MI,
        r.cost.1 * 0.3048,
        r.year,
        f.tier
    );
    let lay = |label: &str, initial: f64, a: (f64, f64)| WaterDefaults { set: label.to_string(), initial, a, age: w.age };
    let configurations = [
        lay("A: the game as laid", w.initial, w.a),
        lay(&format!("B: {}'s a {kr_a}, laid at the game's {}", other.id, w.initial), w.initial, (kr_a, kr_a)),
        lay(&format!("C: {}'s a {kr_a} at its N(t0) {kr_n}, a network's rate in 1973, not new pipe's", other.id), kr_n, (kr_a, kr_a)),
        lay(&format!("D: cast iron 1961–71, N0 {} a {}", f.cast_iron.0, f.cast_iron.1), f.cast_iron.0, (f.cast_iron.1, f.cast_iron.1)),
        lay(
            &format!("E: ductile iron 1972–77, N0 {} a {}", f.ductile_iron.0, f.ductile_iron.1),
            f.ductile_iron.0,
            (f.ductile_iron.1, f.ductile_iron.1),
        ),
        lay(&format!("F: the range from {} at age zero", f.age_zero), f.age_zero, w.a),
    ];
    for c in &configurations {
        println!("\n{}", c.set);
        let mains = game.mains(c);
        let costs = game.main_replacement_costs(c, &r, years);
        let mut from = 0.0;
        while from < years {
            let to = (from + 20.0).min(years);
            let rate: f64 = mains.iter().map(|m| m.rate_in(from)).sum::<f64>() / km;
            let never: f64 = mains.iter().map(|m| m.breaks(from, to)).sum();
            let renewed: f64 = mains.iter().map(|m| m.breaks_replaced(&r, from, to)).sum();
            let replaced = costs.iter().flatten().filter(|&&(y, _)| from <= y && y < to).count();
            println!(
                "  years {from:>3} to {to:>3}: {rate:7.4} breaks/km/yr at the start ({:6.1} per 100 mi·yr); breaks {never:9.2} never renewed, {renewed:8.2} renewed ({:.4} /km/yr); {replaced:>2} mains replaced",
                rate * PER_100_MI,
                renewed / km / (to - from)
            );
            from = to;
        }
        let mut lives: Vec<f64> = mains.iter().filter_map(|m| m.rate.age_at(r.replace_at)).collect();
        lives.sort_by(f64::total_cmp);
        let dollars: f64 = costs.iter().flatten().map(|&(_, d)| d).sum::<f64>().max(0.0);
        println!(
            "  a main's life {:.1} to {:.1} yr; renewal {:.2} thousand {} dollars a km a year over {years:.0} yr",
            lives.first().copied().unwrap_or(f64::NAN),
            lives.last().copied().unwrap_or(f64::NAN),
            dollars / 1e3 / years / km,
            r.year
        );
    }
    let (initials, coefficients) = (
        [w.initial, kr_n, f.ductile_iron.0, f.cast_iron.0, f.age_zero],
        [kr_a, f.ductile_iron.1, f.cast_iron.1, w.a.0, 0.5 * (w.a.0 + w.a.1), w.a.1],
    );
    println!("\nyears for a main to reach {} breaks/km/yr, by its rate when laid (rows) and a (columns)", r.replace_at);
    print!("  laid at  ");
    coefficients.iter().for_each(|a| print!(" a {a:<6}"));
    println!();
    for n0 in initials {
        print!("  {n0:<9}");
        for a in coefficients {
            print!(" {:7.1} ", BreakRate { initial: n0, a }.age_at(r.replace_at).unwrap_or(f64::NAN));
        }
        println!();
    }
    println!("\nthe game's mains renewed at lower levels, over {years:.0} yr");
    for level in [r.replace_at, r.replace_at / 2.0, r.replace_at / 4.0, r.replace_at / 8.0] {
        let r = MainRenewalDefaults { replace_at: level, ..r.clone() };
        let mains = game.mains(&w);
        let costs = game.main_replacement_costs(&w, &r, years);
        let renewed: f64 = mains.iter().map(|m| m.breaks_replaced(&r, 0.0, years)).sum();
        let replaced = costs.iter().flatten().count();
        let dollars: f64 = costs.iter().flatten().map(|&(_, d)| d).sum();
        let mut lives: Vec<f64> = mains.iter().filter_map(|m| m.rate.age_at(level)).collect();
        lives.sort_by(f64::total_cmp);
        println!(
            "  replaced at {level:5.3} breaks/km/yr ({:5.1} per 100 mi·yr): life {:5.1} to {:5.1} yr, {replaced:>3} replacements, breaks {renewed:8.2} ({:.4} /km/yr, {:5.1} per 100 mi·yr), {:.2} thousand {} dollars a km a year",
            level * PER_100_MI,
            lives.first().copied().unwrap_or(f64::NAN),
            lives.last().copied().unwrap_or(f64::NAN),
            renewed / km / years,
            renewed / km / years * PER_100_MI,
            dollars / 1e3 / years / km,
            r.year
        );
    }
    Ok(())
}
