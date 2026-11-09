//! Where the traffic past the starter city's office blocks comes from and goes, with the streets
//! beside homes unsigned and signed with a limit (`Game::set_street_limit` on
//! `Game::streets_beside_homes`), by default 30 km/h. For each link past the office blocks (ITE
//! 710), their kerbs and the links back along the same streets less those beside homes, it
//! prints the vehicles a day crossing it and how they divide by their trips' ends
//! (`Game::vehicles_a_day_marked`): between two gates, to or from an office block, between a
//! gate and another block, and between two other blocks. The links' vehicles are the
//! equilibrium's, but how they divide among trips is one division of many it allows. A weekday
//! stands for every day, and the city is as founded.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example through-traffic-probe -- [km/h]

use game::{Game, Place, SpeedLimitDefaults};
use sim_core::assign::Trips;
use sim_core::network::LinkId;

/// Which kind of trip `t` is in `ends`: 0 between two gates, 1 to or from an office block, 2
/// between a gate and another block, 3 between two other blocks.
fn kind(ends: &[game::End], offices: &[(usize, usize)], t: &Trips) -> usize {
    let at = |link: LinkId, on: bool| ends.iter().find(|e| if on { e.on.contains(&link) } else { e.off.contains(&link) }).map(|e| e.place);
    let (from, to) = (at(t.origin, true), at(t.destination, false));
    let office = |p: Option<Place>| matches!(p, Some(Place::Block(c, r, _)) if offices.contains(&(c, r)));
    let gate = |p: Option<Place>| matches!(p, Some(Place::Gate(_)));
    if gate(from) && gate(to) {
        0
    } else if office(from) || office(to) {
        1
    } else if gate(from) || gate(to) {
        2
    } else {
        3
    }
}

fn main() -> Result<(), String> {
    let km_h: f64 = std::env::args().nth(1).map_or(Ok(30.0), |a| a.parse().map_err(|_| format!("not a speed: {a}")))?;
    let root = pack::repo_root()?;
    let limit = SpeedLimitDefaults::load(&root, Some(km_h))?.limit;
    let city = Game::load(&root)?;
    let ends = city.city().ends();
    let homes = city.streets_beside_homes();
    let offices: Vec<(usize, usize)> =
        city.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
    let g = city.lens().meso().graph();
    let back = |k: LinkId| (0..g.link_count()).map(LinkId).find(|&l| g.link(l).from == g.link(k).to && g.link(l).to == g.link(k).from);
    let sides = ["south", "east", "north", "west"];
    let mut past: Vec<(LinkId, String)> = Vec::new();
    for &(c, r) in &offices {
        for (side, k) in city.city().kerbs(c, r).into_iter().enumerate() {
            for (l, how) in [(Some(k), "kerb"), (back(k), "back")] {
                if let Some(l) = l.filter(|l| !homes.contains(l) && !past.iter().any(|(p, _)| p == l)) {
                    past.push((l, format!("{c},{r} {} {how}", sides[side])));
                }
            }
        }
    }
    println!("offices {offices:?}; {} links past them, not beside homes", past.len());
    for signed in [false, true] {
        let mut game = Game::load(&root)?;
        if signed {
            game.set_street_limit(&homes, limit)?;
        }
        let by: Vec<Vec<f64>> = (0..4).map(|k| game.vehicles_a_day_marked(|t| kind(&ends, &offices, t) == k)).collect();
        let day = game.vehicles_a_day();
        println!("{}", if signed { format!("streets beside homes signed {km_h} km/h") } else { "no limit".to_owned() });
        println!(
            "  link  past              vehicles a day  gate to gate  to or from an office  a gate and another block  two other blocks"
        );
        let mut sums = [0.0; 5];
        for (l, name) in &past {
            let total = day[l.0].0 + day[l.0].1;
            let parts: Vec<f64> = by.iter().map(|b| b[l.0]).collect();
            println!(
                "  {:>4}  {name:<16}  {total:>14.0}  {:>12.0}  {:>20.0}  {:>24.0}  {:>16.0}",
                l.0, parts[0], parts[1], parts[2], parts[3]
            );
            sums[0] += total;
            for k in 0..4 {
                sums[k + 1] += parts[k];
            }
        }
        println!("  all past the offices    {:>14.0}  {:>12.0}  {:>20.0}  {:>24.0}  {:>16.0}", sums[0], sums[1], sums[2], sums[3], sums[4]);
    }
    Ok(())
}
