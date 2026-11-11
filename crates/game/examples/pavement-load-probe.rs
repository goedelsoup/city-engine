//! What heavier axle loading does to the starter city's pavements, set beside civic-
//! infrastructure's pack, whose effect says axle loading lowers the pavement condition index.
//! Every link's pavement is designed once, for the weekday ESALs it carries as the city loads
//! ([`game::Game::pavements`]), and then carries more: the industrial parks' heavy share times
//! 1.5 and 2, trials the level does not set, and the city as rounds of development leave it, as
//! the viewer's `B` runs them. For each, the probe prints the city's weekday ESALs, how many
//! links carry more of them than their pavement was designed for and how many fewer, the mean
//! serviceability of the links that carry any after the design period's years at the day's
//! rate, 365 days a year and no growth, and how many of them wear out to terminal
//! serviceability before then. The engine measures serviceability, not the index the pack names,
//! and the pack exports a sign and no magnitude, so nothing is fitted to it. Output is evidence
//! about the engine, never about cities.
//!
//!     cargo run --release -p game --example pavement-load-probe

use game::{DevelopmentDefaults, FleetDefaults, Game, HeavyEnds, MacroDefaults, MicroDefaults, PavementDefaults};
use sim_core::pavement::Pavement;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let p = PavementDefaults::load(&root)?;
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let d = DevelopmentDefaults::load(&root)?;
    let mut game = Game::load(&root)?;
    let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
    let e = ci.effects.iter().find(|e| e.id == "axle-loading-lowers-pci").ok_or("no axle-loading-lowers-pci")?;
    println!("civic-infrastructure's axle loading effect on PCI: {:?}, tier {:?}", e.sign, e.tier);
    game.set_demand(game.city().demand.clone(), &macro_, Some(&fleet))?;
    let pavements: Vec<Pavement> = game.pavements(&p);
    let designed = game.esals_a_day(&p);
    let years = p.design.1.years;
    println!("pavements designed as the city loads, for {years} years, terminal serviceability {}", p.design.1.terminal);
    println!("loading                         weekday ESALs  more  less  mean serviceability at {years} yr  links worn out before");
    let report = |label: &str, game: &Game| {
        let a_day = game.esals_a_day(&p);
        let carried: Vec<(f64, &Pavement)> = a_day.iter().zip(&pavements).filter(|(&a, _)| a > 0.0).map(|(&a, pv)| (a, pv)).collect();
        let psi: f64 = carried.iter().map(|(a, pv)| pv.serviceability(a * 365.0 * years)).sum::<f64>() / carried.len() as f64;
        let worn = carried.iter().filter(|(a, pv)| pv.life_esals() < a * 365.0 * years * (1.0 - 1e-9)).count();
        let more = a_day.iter().zip(&designed).filter(|(a, d)| **a > **d * (1.0 + 1e-9)).count();
        let less = a_day.iter().zip(&designed).filter(|(a, d)| **a < **d * (1.0 - 1e-9)).count();
        println!("{label:<30}  {:>13.1}  {more:>4}  {less:>4}  {psi:>31.4}  {worn:>7} of {}", a_day.iter().sum::<f64>(), carried.len());
    };
    report("as designed", &game);
    for k in [1.5, 2.0] {
        let ends = HeavyEnds { share_130: fleet.ends.share_130 * k, per_dwelling: fleet.ends.per_dwelling * k };
        let heavier = FleetDefaults { ends, ..fleet };
        game.set_demand(game.city().demand.clone(), &macro_, Some(&heavier))?;
        report(&format!("heavy share times {k}"), &game);
    }
    game.set_demand(game.city().demand.clone(), &macro_, Some(&fleet))?;
    let mut rounds = 0;
    loop {
        let (demand, grown) = d.develop(game.city())?;
        if grown.is_empty() {
            break;
        }
        game.set_demand(demand, &macro_, Some(&fleet))?;
        rounds += 1;
    }
    report(&format!("after {rounds} rounds of development"), &game);
    Ok(())
}
