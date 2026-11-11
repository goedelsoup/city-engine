//! Whether the heavy vehicles' swings from street to street, as development runs, are their
//! routes' or the city's. Each hour the game routes its trips to user equilibrium, and the heavy
//! trips among them either follow the trips' routes as the assignment's marked trips
//! (`game::route_with`), or are each put whole on the cheapest route at the costs equilibrium
//! leaves, as the game did before. Round by round, as the viewer's `B` runs development, the
//! probe prints each way's heavy vehicle-links a day and the most any link's heavy vehicles a
//! day rose and fell from the city as founded, over the links that carried at least one.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example heavy-route-probe -- [rounds]

use game::{
    city_trips, heavy_trips, route_with, DevelopmentDefaults, FleetDefaults, Game, HeavyEnds, MacroDefaults, MicroDefaults, StarterCity,
};
use sim_core::assign;

/// Each link's heavy vehicles a day in `city`, by link id: followed on the trips' routes, and
/// each heavy trip whole on its cheapest route.
fn heavy_a_day(game: &Game, city: &StarterCity, macro_: &MacroDefaults, ends: HeavyEnds) -> (Vec<f64>, Vec<f64>) {
    let meso = game.lens().meso();
    let links = meso.graph().link_count();
    let (mut followed, mut cheapest) = (vec![0.0; links], vec![0.0; links]);
    for h in 0..24 {
        let trips = city_trips(city, macro_, h);
        let heavy = heavy_trips(city, macro_, ends, h, &trips);
        let (a, _) = route_with(meso, &trips, &heavy, macro_.bpr.1, None);
        let arcs = assign::arcs_at(meso, &a.flows);
        for (arc, &m) in arcs.iter().zip(&a.marked) {
            followed[arc.link.0] += 3600.0 * m;
        }
        let cost: Vec<f64> = arcs.iter().zip(&a.flows).map(|(arc, &f)| arc.time(macro_.bpr.1, f)).collect();
        for (t, r) in heavy.iter().zip(assign::cheapest_routes(links, &arcs, &heavy, &cost)) {
            for i in r {
                cheapest[arcs[i].link.0] += 3600.0 * t.rate;
            }
        }
    }
    (followed, cheapest)
}

/// The most any link's heavy vehicles rose and fell from `then` to `now`, in percent, over the
/// links that carried at least one a day in `then`.
fn moved(now: &[f64], then: &[f64]) -> (f64, f64) {
    let m: Vec<f64> = now.iter().zip(then).filter(|(_, t)| **t >= 1.0).map(|(n, t)| (n / t - 1.0) * 100.0).collect();
    (m.iter().copied().fold(0.0, f64::max), m.iter().copied().fold(0.0, f64::min))
}

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(12), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let d = DevelopmentDefaults::load(&root)?;
    let game = Game::load(&root)?;
    let mut city = game.city().clone();
    let (f0, c0) = heavy_a_day(&game, &city, &macro_, fleet.ends);
    let apart = moved(&c0, &f0);
    println!(
        "as founded, cheapest-route heavy vehicles a day stray from followed ones by up to {:.1}% and {:.1}% on a link",
        apart.0, apart.1
    );
    println!("round  followed vehicle-links  most up  most down  cheapest vehicle-links  most up  most down");
    for round in 0..=rounds {
        if round > 0 {
            let (demand, grown) = d.develop(&city)?;
            if grown.is_empty() {
                println!("round {round}: new floor pays nowhere; nothing grew");
                break;
            }
            city.demand = demand;
        }
        let (f, c) = heavy_a_day(&game, &city, &macro_, fleet.ends);
        let ((fu, fd), (cu, cd)) = (moved(&f, &f0), moved(&c, &c0));
        println!(
            "{round:>5}  {:>22.1}  {fu:>6.1}%  {fd:>8.1}%  {:>22.1}  {cu:>6.1}%  {cd:>8.1}%",
            f.iter().sum::<f64>(),
            c.iter().sum::<f64>()
        );
    }
    Ok(())
}
