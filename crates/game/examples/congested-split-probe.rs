//! How far the game's mode split of the starter city's busiest hour is from the split the
//! traffic it makes in that hour alone would settle. In play each trip's car time is its
//! quickest route at the flows the gravity model's feedback settled the busiest hour's split
//! trips on (the gameplay default `macro-mode-split-car-time`, settled-congested), the flows
//! averaged over the feedback's passes with the trips spread again on each. Here the hour's
//! trips, as spread in play, are split at the flows their own assignment gives,
//! routed again, and split again, averaging each trip's rate over the rounds (the method of
//! successive averages), for the rounds given, else 8; with no charge, and with a charge of 4
//! 1990 dollars on vehicles driving into the blocks with offices on them (ITE 710). Each round
//! prints the vehicles the city's trips run, those crossing into the office blocks, the
//! assignment's relative gap and the largest change in a trip's rate, then how much longer the
//! vehicles' time on the city's streets is at the last assignment's flows than it would be on
//! empty streets at the same flows. The game runs no such
//! split, its trips held spread; output is evidence about the engine and its defaults, never about cities.
//!
//!     cargo run --release -p game --example congested-split-probe -- [rounds]

use game::{busiest_hour, route, Cordon, Game, MacroDefaults, Place};
use sim_core::assign::{arcs_at, Trips};

fn main() -> Result<(), String> {
    let rounds: usize = match std::env::args().nth(1) {
        Some(a) => a.parse().map_err(|_| format!("not a count: {a}"))?,
        None => 8,
    };
    let root = pack::repo_root()?;
    let macro_ = MacroDefaults::load(&root)?;
    let mut game = Game::load(&root)?;
    let hour = busiest_hour(game.city(), &macro_);
    let bpr = macro_.bpr.1;
    let ends = game.city().ends();
    let core: Vec<(usize, usize)> = game.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
    let inside = |link| ends.iter().any(|e| e.off.contains(&link) && matches!(e.place, Place::Block(c, r, _) if core.contains(&(c, r))));
    let outside = |link| ends.iter().any(|e| e.on.contains(&link) && !matches!(e.place, Place::Block(c, r, _) if core.contains(&(c, r))));
    let per_hour = |t: &[Trips]| t.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
    let inward = |t: &[Trips]| t.iter().filter(|t| outside(t.origin) && inside(t.destination)).map(|t| t.rate).sum::<f64>() * 3600.0;
    println!("{hour}:00, the office blocks {core:?}; ITE's rates give {:.0} veh/h", per_hour(game.trips_in(hour).1));
    for charge in [0.0, 4.0] {
        game.set_cordon(Cordon { blocks: core.clone(), charge })?;
        let mut trips = game.trips_in(hour).0.to_vec();
        println!("charge {charge:.2} 1990 dollars");
        println!("  in play:    {:.0} veh/h, {:.1} cross inward", per_hour(&trips), inward(&trips));
        let mut last = None;
        for k in 1..=rounds {
            let (a, _) = route(game.lens().meso(), &trips, bpr);
            last = Some(a.flows.clone());
            let next = game.split_at(hour, &a.flows)?;
            let mut change: f64 = 0.0;
            for (t, n) in trips.iter_mut().zip(&next) {
                let step = (n.rate - t.rate) / (k as f64 + 1.0);
                change = change.max(step.abs() * 3600.0);
                t.rate += step;
            }
            println!(
                "  round {k}:    {:.0} veh/h, {:.1} cross inward; gap {:.1e}, largest change {:.3} veh/h",
                per_hour(&trips),
                inward(&trips),
                a.relative_gap,
                change
            );
        }
        if let Some(flows) = last {
            let arcs = arcs_at(game.lens().meso(), &flows);
            let (loaded, empty) =
                arcs.iter().zip(&flows).fold((0.0, 0.0), |(l, e), (arc, &f)| (l + f * arc.time(bpr, f), e + f * arc.time(bpr, 0.0)));
            println!("  on the streets, {:.1}% longer at the flows than empty", 100.0 * (loaded / empty - 1.0));
        }
    }
    Ok(())
}
