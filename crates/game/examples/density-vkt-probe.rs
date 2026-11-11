//! What rounds of development do to the distance `map`'s trips drive, the starter city's file
//! unless another is given (`Game::load_map`), set beside the sign and the two elasticities
//! land-use-activity's pack exports for density on vehicle-miles travelled, Ewing and Cervero's
//! 2010 weighted average and Stevens's 2017 meta-regression, neither of which the corpus holds as
//! governing, so the probe prints both and chooses neither. Each round grows the blocks where new floor
//! pays, as the viewer's `B` does, development founded on `map`
//! (`DevelopmentDefaults::founded_on`), and the game works its trips out again and splits them
//! by mode; the probe sums over the day the person trips the light vehicles carry, the
//! vehicle-kilometres every vehicle drives and those driven by trips with an end on a block,
//! each trip its whole length, its cheapest route on empty streets and its ends' distances
//! beyond the gates, as [`game::Game::travel`] counts them. The city's land is fixed, so its
//! dwellings and floor for work are its density. Last it prints the arc elasticities against the
//! dwellings, from the first round to the last, of the vehicle-kilometres a person trip, a
//! vehicle trip and, for the blocks' trips, a dwelling. The first two average the gates' trips
//! with the blocks', and the gates' do not grow. The third counts the trips to and from the
//! blocks' floor for work, which grows too, and those to and from the sites, which do not. The
//! corpus's elasticities are of a household's VMT against its own surroundings' density, other
//! things equal, and none of the engine's three is that, so they are set beside them and nothing
//! is fitted to them. Output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example density-vkt-probe -- [rounds] [map]

use game::{DevelopmentDefaults, FleetDefaults, Game, MacroDefaults, MicroDefaults, StarterCity};

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(12), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let map = std::env::args().nth(2).unwrap_or_else(|| "starter-city.toml".to_string());
    let root = pack::repo_root()?;
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let mut game = Game::load_map(&root, &map, None)?;
    let d = DevelopmentDefaults::load(&root)?.founded_on(game.city())?;
    let lua = pack::load(&root.join("packs/land-use-activity.json")).map_err(|e| e.to_string())?;
    let sign =
        lua.effects.iter().find(|e| e.id == "density-decreases-vmt").map(|e| format!("{:?}", e.sign)).ok_or("no density-decreases-vmt")?;
    println!("{map}");
    println!("land-use-activity's density effect on VMT: {sign}");
    for id in ["density-decreases-vmt-ewing-cervero-2010", "density-decreases-vmt-stevens-2017"] {
        let e = lua.effects.iter().find(|e| e.id == id).ok_or(format!("no {id}"))?;
        let m = e.magnitude.as_ref().ok_or(format!("{id} has no magnitude"))?;
        println!("  {id}: elasticity {} ({:?}), the corpus's, {}", m.value, e.tier, m.basis);
    }
    println!(
        "round  dwellings  work floor m²  person trips  vehicle-km  km a person trip  km a vehicle trip  blocks' vehicle-km  a dwelling"
    );
    let sizes = |c: &StarterCity| {
        let homes: f64 = c.demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        let work: f64 = c.demand.blocks.iter().map(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0)).sum();
        (homes, work)
    };
    let mut first: Option<(f64, [f64; 3])> = None;
    let mut last = None;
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
        let (mut persons, mut metres, mut blocks, mut vehicles) = (0.0, 0.0, 0.0, 0.0);
        for h in 0..24 {
            let t = game.travel(h);
            persons += t.persons * 3600.0;
            metres += t.driving * 3600.0;
            blocks += t.block_driving * 3600.0;
            vehicles += game.trips_in(h).0.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
        }
        let per = blocks / 1000.0 / homes;
        println!(
            "{round:>5}  {homes:>9.0}  {work:>13.0}  {persons:>12.0}  {:>10.0}  {:>16.3}  {:>17.3}  {:>18.0}  {per:>10.3}",
            metres / 1000.0,
            metres / 1000.0 / persons,
            metres / 1000.0 / vehicles,
            blocks / 1000.0
        );
        let at = (homes, [metres / persons, metres / vehicles, per]);
        first.get_or_insert(at);
        last = Some(at);
    }
    if let (Some((h0, p0)), Some((h1, p1))) = (first, last) {
        if h1 > h0 {
            let e = |i: usize| (p1[i] / p0[i]).ln() / (h1 / h0).ln();
            println!(
                "arc elasticities against dwellings: {:.4} a person trip, {:.4} a vehicle trip, {:.4} the blocks' a dwelling",
                e(0),
                e(1),
                e(2)
            );
        }
    }
    Ok(())
}
