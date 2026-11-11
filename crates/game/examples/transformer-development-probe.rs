//! What rounds of development do to the starter city's distribution transformers. Each is rated,
//! as the city is founded, to carry the gameplay default's load for the weekday trip ends on its
//! block of street, and carries the trip ends there now on that rating
//! (`Game::transformers`); each round grows the blocks where new floor pays, as the viewer's `B`
//! does, and the game works its trips out again. The probe prints, round by round, over the
//! units serving trip ends, those loaded above and below their founding load, the least and most
//! loaded, the hottest spot, and the units the city loses a year, each replaced new as it
//! consumes one normal life, beside civic-infrastructure's sign that peak-load aging raises
//! SAIDI. The pack holds no outage duration and no customers a unit serves, so the probe stops
//! at units lost.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example transformer-development-probe -- [rounds]

use game::{DevelopmentDefaults, FleetDefaults, Game, MacroDefaults, MicroDefaults, PowerDefaults, StarterCity, Transformer};

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(12), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let d = DevelopmentDefaults::load(&root)?;
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let p = PowerDefaults::load(&root)?;
    let mut game = Game::load(&root)?;
    let ci = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
    let e = ci.effects.iter().find(|e| e.id == "peak-load-aging-raises-saidi").ok_or("no peak-load-aging-raises-saidi")?;
    println!("civic-infrastructure's peak load aging effect on SAIDI: {:?}, tier {:?}", e.sign, e.tier);
    let founded = game.transformers(&p);
    let served = founded.iter().filter(|t| t.load > 0.0).count();
    println!("{} transformers, {served} serving trip ends, each rated for {} of rating as founded", founded.len(), p.load);
    println!("round  dwellings  work floor m²  above  below  least loaded  most loaded  hottest °C  units a year");
    let sizes = |c: &StarterCity| {
        let homes: f64 = c.demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        let work: f64 = c.demand.blocks.iter().map(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0)).sum();
        (homes, work)
    };
    for round in 0..=rounds {
        if round > 0 {
            let (demand, grown) = d.develop(game.city())?;
            if grown.is_empty() {
                println!("round {round}: new floor pays nowhere; nothing grew");
                break;
            }
            game.set_demand(demand, &macro_, Some(&fleet))?;
        }
        let (homes, work) = sizes(game.city());
        let ts: Vec<Transformer> = game.transformers(&p).into_iter().filter(|t| t.load > 0.0).collect();
        let above = ts.iter().filter(|t| t.load > p.load * (1.0 + 1e-9)).count();
        let below = ts.iter().filter(|t| t.load < p.load * (1.0 - 1e-9)).count();
        let least = ts.iter().map(|t| t.load).fold(f64::INFINITY, f64::min);
        let most = ts.iter().map(|t| t.load).fold(0.0, f64::max);
        let hottest = ts.iter().map(Transformer::hot_spot).fold(f64::NEG_INFINITY, f64::max);
        let lost: f64 = ts.iter().map(|t| 1.0 / t.life_years()).sum();
        println!(
            "{round:>5}  {homes:>9.0}  {work:>13.0}  {above:>5}  {below:>5}  {least:>12.6}  {most:>11.4}  {hottest:>10.1}  {lost:>12.4}"
        );
    }
    Ok(())
}
