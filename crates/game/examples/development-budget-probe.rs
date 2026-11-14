//! What rounds of development do to the starter city's budget. Each street's pavement is
//! designed for the weekday ESALs it carries as the city is founded (`Game::design_esals`) and
//! wears by those it carries now, so a street that development loads is resurfaced sooner and
//! the street line pays for it; the water charges and property tax grow with the dwellings, and
//! the mains, laid under the streets, do not change. Each round grows the blocks where new floor
//! pays, as the viewer's `B` does, and the game works its trips out again. The probe prints,
//! round by round, the dwellings, the weekday ESALs, the links carrying more than their pavement
//! was designed for, the most any link's ESALs rose and fell, the links first resurfaced sooner
//! and later than as founded, and each budget line a year over `years`, each in its own price
//! year's dollars and never summed across them.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example development-budget-probe -- [years] [rounds]

use game::{BudgetDefaults, DevelopmentDefaults, FleetDefaults, Game, MacroDefaults, MicroDefaults};

fn main() -> Result<(), String> {
    let number = |n: usize, or: f64| std::env::args().nth(n).map_or(Ok(or), |y| y.parse().map_err(|_| format!("not a number: {y}")));
    let (years, rounds) = (number(1, 100.0)?, number(2, 12.0)? as usize);
    let root = pack::repo_root()?;
    let b = BudgetDefaults::load(&root)?;
    let d = DevelopmentDefaults::load(&root)?;
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let mut game = Game::load(&root)?;
    game.set_demand(game.city().demand.clone(), &macro_, Some(&fleet))?;
    let first = |game: &Game| -> Vec<f64> {
        game.improvements(&b.pavement, years).iter().map(|done| done.first().map_or(f64::INFINITY, |&(y, _)| y)).collect()
    };
    let founded = first(&game);
    let lines = game.budget(&b, years)?;
    println!("budget lines, thousands of dollars a year, spending averaged over {years} years:");
    for l in &lines {
        println!("  {:<21} {} dollars", l.label, l.year);
    }
    let heads: Vec<String> = lines.iter().map(|l| format!("{:>22}", l.label)).collect();
    println!("round  dwellings  weekday ESALs  over design  most up  most down  sooner  later{}", heads.join(""));
    for round in 0..=rounds {
        if round > 0 {
            let (demand, grown) = d.develop(game.city())?;
            if grown.is_empty() {
                println!("round {round}: new floor pays nowhere; nothing grew");
                break;
            }
            game.set_demand(demand, &macro_, Some(&fleet))?;
        }
        let homes: f64 = game.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        let (design, now) = (game.design_esals(&b.pavement), game.esals_a_day(&b.pavement));
        let over = now.iter().zip(&design).filter(|(n, d)| **n > **d * (1.0 + 1e-9)).count();
        let moved: Vec<f64> = now.iter().zip(&design).filter(|(_, d)| **d > 0.0).map(|(n, d)| (n / d - 1.0) * 100.0).collect();
        let (up, down) = (moved.iter().copied().fold(0.0, f64::max), moved.iter().copied().fold(0.0, f64::min));
        let now_first = first(&game);
        let sooner = now_first.iter().zip(&founded).filter(|(n, f)| n < f).count();
        let later = now_first.iter().zip(&founded).filter(|(n, f)| n > f).count();
        let cells: Vec<String> = game.budget(&b, years)?.iter().map(|l| format!("{:>22.1}", l.a_year / 1e3 + 0.0)).collect();
        println!(
            "{round:>5}  {homes:>9.0}  {:>13.1}  {over:>11}  {up:>6.1}%  {down:>8.1}%  {sooner:>6}  {later:>5}{}",
            now.iter().sum::<f64>(),
            cells.join("")
        );
    }
    Ok(())
}
