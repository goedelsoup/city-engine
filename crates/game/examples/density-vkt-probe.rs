//! What rounds of development do to the distance the starter city's trips drive, set beside the
//! sign land-use-activity's pack exports for density on vehicle-miles travelled. Each round
//! grows the blocks where new floor pays, as the viewer's `B` does, and the game works its trips
//! out again and splits them by mode; the probe sums over the day the person trips the light
//! vehicles carry and the vehicle-kilometres every vehicle drives, each trip its whole length,
//! its cheapest route on empty streets and its ends' distances beyond the gates, as
//! [`game::Game::travel`] counts them. The city's land is fixed, so its dwellings and floor for
//! work are its density. The pack exports a sign and no magnitude, so nothing is fitted to it.
//! Output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example density-vkt-probe -- [rounds]

use game::{DevelopmentDefaults, FleetDefaults, Game, MacroDefaults, MicroDefaults, StarterCity};

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(8), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let d = DevelopmentDefaults::load(&root)?;
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let mut game = Game::load(&root)?;
    let lua = pack::load(&root.join("packs/land-use-activity.json")).map_err(|e| e.to_string())?;
    let sign =
        lua.effects.iter().find(|e| e.id == "density-decreases-vmt").map(|e| format!("{:?}", e.sign)).ok_or("no density-decreases-vmt")?;
    println!("land-use-activity's density effect on VMT: {sign}");
    println!("round  dwellings  work floor m²  person trips  vehicle-km  km a person trip  km a vehicle trip");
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
        let (mut persons, mut metres, mut vehicles) = (0.0, 0.0, 0.0);
        for h in 0..24 {
            let t = game.travel(h);
            persons += t.persons * 3600.0;
            metres += t.driving * 3600.0;
            vehicles += game.trips_in(h).0.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
        }
        println!(
            "{round:>5}  {homes:>9.0}  {work:>13.0}  {persons:>12.0}  {:>10.0}  {:>16.3}  {:>17.3}",
            metres / 1000.0,
            metres / 1000.0 / persons,
            metres / 1000.0 / vehicles
        );
    }
    Ok(())
}
