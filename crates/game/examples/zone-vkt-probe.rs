//! What a cordon charge does to the vehicle-kilometres driven inside its zone, set beside the
//! sign travel-demand's pack exports for London's charge on vehicle-kilometres in its zone. A
//! charge on the office blocks (ITE 710), in 1990 dollars, is swept from none to 4; at each the
//! game splits its trips again and the probe routes every hour's to user equilibrium, as the
//! game's assignment does, and sums vehicle-kilometres over the day: on the links that run
//! along the blocks inside, kerb to the block (the zone), and on every link of the city. The
//! game charges a vehicle only for a trip from outside the blocks to inside them; one driving
//! through, or from one block inside to another, pays nothing, as London's charge would not
//! have it. The pack's magnitude is printed as the corpus's, with its basis; nothing is fitted to it. Output is
//! evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example zone-vkt-probe

use game::{route, Cordon, Game, MacroDefaults};
use sim_core::assign::arcs_at;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let macro_ = MacroDefaults::load(&root)?;
    let bpr = macro_.bpr.1;
    let mut game = Game::load(&root)?;
    let td = pack::load(&root.join("packs/travel-demand.json")).map_err(|e| e.to_string())?;
    let e = td.effects.iter().find(|e| e.id == "london-charge-cuts-zone-vkt").ok_or("no london-charge-cuts-zone-vkt")?;
    let m = e.magnitude.as_ref().ok_or("london-charge-cuts-zone-vkt has no magnitude")?;
    let sign = format!("{:?}, {} {}, the corpus's, {}", e.sign, m.value, m.unit.symbol(), m.basis);
    let blocks: Vec<(usize, usize)> = game.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
    let zone: Vec<_> = blocks.iter().flat_map(|&(c, r)| game.city().kerbs(c, r)).collect();
    println!("the office blocks {blocks:?}, {} links along them; travel-demand's London zone VKT effect: {sign}", zone.len());
    println!("charge  cross in  zone veh-km  city veh-km   zone change");
    let mut first = None;
    for charge in [0.0, 1.0, 2.0, 4.0] {
        game.set_cordon(Cordon { blocks: blocks.clone(), charge })?;
        let (mut in_zone, mut all, mut crossing) = (0.0, 0.0, 0.0);
        for h in 0..24 {
            let (a, _) = route(game.lens().meso(), game.trips_in(h).0, bpr);
            for (arc, &f) in arcs_at(game.lens().meso(), &a.flows).iter().zip(&a.flows) {
                let km = f * 3600.0 * game.lens().meso().graph().link(arc.link).length / 1000.0;
                all += km;
                if zone.contains(&arc.link) {
                    in_zone += km;
                }
            }
            crossing += game.crossing_in(h) * 3600.0;
        }
        let base = *first.get_or_insert(in_zone);
        println!("{charge:>6.1}  {crossing:>8.0}  {in_zone:>11.1}  {all:>11.1}  {:>+11.2}%", 100.0 * (in_zone / base - 1.0));
    }
    Ok(())
}
