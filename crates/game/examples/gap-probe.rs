//! Whether the game's assignment reaches its target at every hour of the starter city's day. For
//! each hour it routes that hour's trips from nothing, as the game does as the hour before
//! begins, and again from those routes, as it does every interval within the hour. For each it
//! gives the descent's iterations in its last round, the relative gap the assignment reports,
//! which is at the capacities and waits its last round ran on, and the relative gap at the
//! capacities and waits its flows give, the prices the routes are charged once they run; the two
//! differ when the rounds stop before those settle. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example gap-probe

use game::{city_trips, meso_city, route, route_from, MacroDefaults, MesoDefaults, StarterCity, ASSIGNMENT_CONVERGENCE};
use sim_core::assign::{self, Assignment, Convergence};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let (meso_d, macro_d) = (MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let city = game::settled(&StarterCity::parse(&text)?, &meso_d, &macro_d);
    let bpr = macro_d.bpr.1;
    // One step of the assignment reports the relative gap of the flows it starts from.
    let once = Convergence { max_iterations: 1, relative_gap: 0.0 };
    println!(
        "target: relative gap {} within {} iterations a round; columns: veh/h | from nothing: iterations, gap reported, gap at its flows' prices | from those routes: the same",
        ASSIGNMENT_CONVERGENCE.relative_gap, ASSIGNMENT_CONVERGENCE.max_iterations
    );
    for hour in 0..24 {
        let meso = meso_city(&city, &meso_d, &macro_d, hour);
        let trips = city_trips(&city, &macro_d, hour);
        let links = meso.graph().link_count();
        let vehicles: f64 = trips.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
        let at = |a: &Assignment| assign::assign_from(links, &assign::arcs_at(&meso, &a.flows), &trips, bpr, once, &a.flows).relative_gap;
        let (cold, _) = route(&meso, &trips, bpr);
        let (warm, _) = route_from(&meso, &trips, bpr, Some(&cold.flows));
        let mut line = format!("{hour:02}:00 {vehicles:>6.0} |");
        for a in [&cold, &warm] {
            line += &format!(" {:>3} {:.5} {:.5} |", a.iterations, a.relative_gap, at(a));
        }
        println!("{line}");
    }
    Ok(())
}
