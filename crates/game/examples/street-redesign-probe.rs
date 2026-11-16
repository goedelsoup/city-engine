//! When a street of the starter city is designed again, and whether it is rebuilt thicker as the
//! land beside it grows: civic-infrastructure's outstanding item 3, read against the engine. The
//! game designs each street once, for the weekday ESALs it carries as founded over the design
//! period at growth factor 1 (`pavement-design-growth-factor`), and its improvements restore
//! serviceability and leave the structural number as it was. The corpus holds SUDAS's growth
//! factor 1.692 (2 %/yr over 50 years) beside the 15-year flexible life, and HERS-ST's Eq. 4.1,
//! by which every resurfacing or reconstruction raises the structural number to at least
//! NEWSNC1 + NEWSNC2 · D_f, D_f Table 4-9's thickness for the ESALs forecast over the design
//! life, read here around the pack (`pavement-hers-thickness-*`). The probe prints, over the
//! links that carry any ESALs: the growth the engine's own development produces over `rounds`
//! rounds against the factors it could design to; the structural numbers, first improvements,
//! improvements and street line a year over `years` at each factor; what HERS's floor would raise
//! each street to at its first improvement, how long the raised street lasts and when it would be
//! improved again; and the two schedules at loads 1.5 and 2 times the founding ESALs.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example street-redesign-probe -- [years] [rounds]

use game::{
    DevelopmentDefaults, FleetDefaults, Game, MacroDefaults, MicroDefaults, PavementDefaults, StreetCostDefaults, ThicknessDefaults,
};
use sim_core::pavement::Treatment;

fn spread(name: &str, mut v: Vec<f64>) {
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    println!("  {name}: least {:.4}, quartiles {:.4} / {:.4} / {:.4}, most {:.4}", v[0], at(0.25), at(0.5), at(0.75), v[v.len() - 1]);
}

/// SUDAS's growth factor: the ESALs over `years` at `rate` a year, as a multiple of the first year's times the years.
fn sudas(rate: f64, years: f64) -> f64 {
    if rate.abs() < 1e-12 {
        1.0
    } else {
        ((1.0 + rate).powf(years) - 1.0) / (rate * years)
    }
}

fn main() -> Result<(), String> {
    let number = |n: usize, or: f64| std::env::args().nth(n).map_or(Ok(or), |y| y.parse().map_err(|_| format!("not a number: {y}")));
    let (years, rounds) = (number(1, 60.0)?, number(2, 12.0)? as usize);
    let root = pack::repo_root()?;
    let game = Game::load(&root)?;
    let p = PavementDefaults::load(&root)?;
    let c = StreetCostDefaults::load(&root, &p)?;
    let t = ThicknessDefaults::load(&root)?;
    let d = DevelopmentDefaults::load(&root)?;
    let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
    let model = ci.models.iter().find(|m| m.node == binding::DESIGN_ESAL_NODE).ok_or("pack has no design-ESAL model")?;
    let set = model.parameter_sets.iter().find(|s| s.id == p.design.0).or(model.parameter_sets.first()).ok_or("no design-ESAL set")?;
    let g_pack = binding::si(set, "g_two_percent_fifty_years")?;
    let design = p.design.1;
    let a_day = game.esals_a_day(&p);
    let carrying: Vec<usize> = (0..a_day.len()).filter(|&i| a_day[i] > 0.0).collect();
    let pick = |v: &[f64]| -> Vec<f64> { carrying.iter().map(|&i| v[i]).collect() };
    let arterials = p.arterials(&a_day);

    // 1. Growth: what the city could be designed for, and what its own development does.
    println!("{} of {} links carry ESALs in a day; design period {} years", carrying.len(), a_day.len(), design.years);
    let g_regional = sudas(d.growth, design.years);
    println!(
        "growth factor G: game {} (pavement-design-growth-factor); SUDAS at the game's regional growth {:.2} %/yr over {} years {:.4}; pack's g_two_percent_fifty_years {:.3} (2 %/yr over 50 years); SUDAS 2 %/yr over {} years {:.4}",
        design.growth,
        d.growth * 100.0,
        design.years,
        g_regional,
        g_pack,
        design.years,
        sudas(0.02, design.years)
    );
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let mut grown = Game::load(&root)?;
    grown.set_demand(grown.city().demand.clone(), &macro_, Some(&fleet))?;
    let founded: f64 = a_day.iter().sum();
    let mut done = 0;
    let mut most_up = 0.0f64;
    for _ in 0..rounds {
        let (demand, growths) = d.develop(grown.city())?;
        if growths.is_empty() {
            break;
        }
        grown.set_demand(demand, &macro_, Some(&fleet))?;
        done += 1;
        let now = grown.esals_a_day(&p);
        most_up = now.iter().zip(&a_day).filter(|(_, f)| **f > 0.0).map(|(n, f)| n / f - 1.0).fold(most_up, f64::max);
    }
    let now: f64 = grown.esals_a_day(&p).iter().sum();
    let a_round = if done > 0 { (now / founded).powf(1.0 / done as f64) - 1.0 } else { 0.0 };
    println!(
        "development: {done} rounds grew the weekday ESALs {:.1} -> {:.1}, {:+.3}% in all, {:+.4}% a round; the most any link rose {:+.2}%; SUDAS at that rate a year over {} years {:.4}, over 50 years {:.4}",
        founded,
        now,
        (now / founded - 1.0) * 100.0,
        a_round * 100.0,
        most_up * 100.0,
        design.years,
        sudas(a_round, design.years),
        sudas(a_round, 50.0)
    );

    // 2. Designed to each factor: structure, improvements and the street line over `years`.
    for (label, g) in [("game", design.growth), ("regional", g_regional), ("pack", g_pack)] {
        let mut q = p.clone();
        q.design.1.growth = g;
        println!("designed at G {g:.4} ({label}):");
        spread("structural number", carrying.iter().map(|&i| q.design.1.pavement(a_day[i]).structure.sn).collect());
        let done = game.improvements(&q, years);
        let costs = game.improvement_costs(&q, &c, years);
        for (class, art) in [("arterials", true), ("collectors", false)] {
            let firsts: Vec<f64> =
                carrying.iter().filter(|&&i| arterials[i] == art).filter_map(|&i| done[i].first().map(|f| f.0)).collect();
            let n: Vec<f64> = carrying.iter().filter(|&&i| arterials[i] == art).map(|&i| done[i].len() as f64).collect();
            if firsts.is_empty() {
                println!("  {class}: none improved in {years} years");
            } else {
                spread(&format!("{class}: first improvement, years"), firsts);
                spread(&format!("{class}: improvements a link in {years} years"), n);
            }
        }
        let rebuilt = carrying.iter().flat_map(|&i| &done[i]).filter(|(_, t)| *t == Treatment::Reconstruct).count();
        let line: f64 = carrying.iter().map(|&i| costs[i].iter().map(|(_, _, cost)| cost).sum::<f64>()).sum::<f64>() / years;
        println!(
            "  reconstructions {rebuilt}; street improvements {:.1} thousand {} dollars a year over {years} years",
            line / 1e3,
            c.year
        );
    }

    // 3. HERS's floor at the game's design.
    let floors = game.hers_floors(&p, &t.rule);
    let sn: Vec<f64> = a_day.iter().map(|&a| design.pavement(a).structure.sn).collect();
    println!(
        "HERS Eq. 4.1 at the first improvement, SN := max(SN, {} + {:.4}/m x D_f), D_f Table 4-9's by the design ESALs ({}):",
        t.rule.newsnc1, t.rule.newsnc2_per_m, t.set
    );
    let mut bands: Vec<(f64, usize)> = Vec::new();
    for &i in &carrying {
        let inches = t.rule.thickness(design.esals(a_day[i])) / 0.0254;
        match bands.iter_mut().find(|(d, _)| (*d - inches).abs() < 1e-9) {
            Some(b) => b.1 += 1,
            None => bands.push((inches, 1)),
        }
    }
    bands.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("  D_f: {}", bands.iter().map(|(d, n)| format!("{n} links at {d} in")).collect::<Vec<_>>().join(", "));
    spread("floor SN", pick(&floors));
    spread("floor less designed SN", carrying.iter().map(|&i| floors[i] - sn[i]).collect());
    let life = |floor: f64, a: f64| {
        let mut pv = design.pavement(a);
        pv.structure.sn = floor;
        pv.life_esals() / (a * 365.0)
    };
    spread("years the raised street lasts at a day's ESALs", carrying.iter().map(|&i| life(floors[i], a_day[i])).collect());
    let plain = game.improvements(&p, years);
    let raised = game.improvements_raising(&p, &t.rule, years);
    let same_first = carrying.iter().filter(|&&i| plain[i].first() == raised[i].first()).count();
    let once = carrying.iter().filter(|&&i| raised[i].len() == 1).count();
    println!(
        "  raised: {same_first} of {} links first improved when the game improves them; {once} improved once in {years} years and {} more than once (the game: {} once, {} more than once)",
        carrying.len(),
        carrying.len() - once,
        carrying.iter().filter(|&&i| plain[i].len() == 1).count(),
        carrying.iter().filter(|&&i| plain[i].len() > 1).count()
    );
    let long = 3000.0;
    let again = game.improvements_raising(&p, &t.rule, long);
    let seconds: Vec<f64> = carrying.iter().filter_map(|&i| again[i].get(1).map(|s| s.0)).collect();
    if seconds.is_empty() {
        println!("  no raised street is improved a second time in {long} years");
    } else {
        println!("  {} of {} raised streets are improved a second time within {long} years", seconds.len(), carrying.len());
        spread("second improvement, years", seconds);
    }

    // 4. Heavier loads than designed: the game's schedule and HERS's, the floor by the heavier forecast.
    let design_esals = game.design_esals(&p);
    for k in [1.5, 2.0] {
        println!("at {k} times the founding ESALs a day, designed as founded:");
        let mut n_plain = Vec::new();
        let mut n_raised = Vec::new();
        let mut rebuilt = (0, 0);
        let mut redesigned = Vec::new();
        let mut floor_less = Vec::new();
        for &i in &carrying {
            let a = a_day[i] * k;
            let floor = t.rule.sn_floor(design.esals(a));
            let pl = p.improvements(design_esals[i], a, arterials[i], years);
            let rs = p.improvements_raising(design_esals[i], a, arterials[i], years, floor);
            rebuilt.0 += pl.iter().filter(|(_, t)| *t == Treatment::Reconstruct).count();
            rebuilt.1 += rs.iter().filter(|(_, t)| *t == Treatment::Reconstruct).count();
            n_plain.push(pl.len() as f64);
            n_raised.push(rs.len() as f64);
            let sn_for = design.pavement(a).structure.sn;
            redesigned.push(sn_for);
            floor_less.push(floor - sn_for);
        }
        spread(&format!("the game's improvements a link in {years} years"), n_plain);
        spread(&format!("HERS's improvements a link in {years} years"), n_raised);
        println!("  reconstructions: the game's {}, HERS's {}", rebuilt.0, rebuilt.1);
        spread("SN designed for the heavier load", redesigned);
        spread("HERS floor less that SN", floor_less);
    }
    Ok(())
}
