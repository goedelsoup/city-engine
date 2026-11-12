//! Whether one set of routes for the starter city's busiest hour is a user equilibrium under the
//! assignment's prices at another commit. With DUMP set it prints the flows this commit's
//! assignment gives each arc, one arc a line as its link, the link it goes on to (−1 for an arc
//! out of the network) and its vehicles a second. With FLOWS naming such a file it prices those
//! flows on this commit's arcs, at the capacities and waits they give: their relative gap, and
//! their time and wait per vehicle, beside this commit's own flows; then it runs the assignment
//! from them and gives how far it moves them: the change in each arc's flow summed, over their
//! flow summed. Copied into a worktree at an older commit, it
//! sets the routes one commit found against the prices of another. A probe; output is evidence
//! about the engine, never about cities.
//!
//!     DUMP=1 cargo run --release -p game --example platoon-probe > flows.txt
//!     FLOWS=flows.txt cargo run --release -p game --example platoon-probe

use std::collections::HashMap;

use game::{
    busiest_hour, city_trips, meso_city, route, MacroDefaults, MesoDefaults, StarterCity, ASSIGNMENT_CONVERGENCE, ASSIGNMENT_ROUNDS,
};
use sim_core::assign::{self, Arc, Convergence};

/// An arc's link and the link it goes on to, −1 for none.
fn key(a: &Arc) -> (usize, i64) {
    (a.link.0, a.to.map_or(-1, |t| t.0 as i64))
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let (meso_d, macro_d) = (MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let city = game::settled(&StarterCity::parse(&text)?, &meso_d, &macro_d);
    let hour = busiest_hour(&city, &macro_d);
    let meso = meso_city(&city, &meso_d, &macro_d, hour);
    let trips = city_trips(&city, &macro_d, hour);
    let bpr = macro_d.bpr.1;
    let links = meso.graph().link_count();
    let (a, _) = route(&meso, &trips, bpr);
    let arcs = assign::arcs_at(&meso, &a.flows);
    if std::env::var("DUMP").is_ok() {
        for (arc, v) in arcs.iter().zip(&a.flows) {
            let (l, t) = key(arc);
            println!("{l} {t} {v}");
        }
        return Ok(());
    }
    let path = std::env::var("FLOWS").map_err(|_| "set DUMP, or FLOWS to a file of flows")?;
    let file = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let mut given = HashMap::new();
    for line in file.lines() {
        let p: Vec<&str> = line.split(' ').collect();
        let bad = || format!("{path}: not an arc's flow: {line}");
        let [l, t, v] = p[..] else {
            return Err(bad());
        };
        given.insert((l.parse::<usize>().map_err(|_| bad())?, t.parse::<i64>().map_err(|_| bad())?), v.parse::<f64>().map_err(|_| bad())?);
    }
    let theirs: Vec<f64> = arcs
        .iter()
        .map(|a| given.get(&key(a)).copied().ok_or(format!("{path} has no flow for arc {:?}", key(a))))
        .collect::<Result<_, _>>()?;
    let vehicles: f64 = trips.iter().map(|t| t.rate).sum();
    // One step of the assignment reports the relative gap of the flows it starts from.
    let once = Convergence { max_iterations: 1, relative_gap: 0.0 };
    let report = |name: &str, x: &[f64]| {
        let arcs = assign::arcs_at(&meso, x);
        let gap = assign::assign_from(links, &arcs, &trips, bpr, once, x).relative_gap;
        let time: f64 = arcs.iter().zip(x).map(|(a, &v)| v * a.time(bpr, v)).sum();
        let wait: f64 = arcs.iter().zip(x).map(|(a, &v)| v * a.wait).sum();
        println!("{name}: relative gap {gap:.4}, {:.2} s a vehicle, {:.2} of it waiting", time / vehicles, wait / vehicles);
    };
    println!("at {hour:02}:00, {:.0} vehicles an hour", vehicles * 3600.0);
    report("the given flows", &theirs);
    report("this commit's flows", &a.flows);
    let (_, w) = assign::assign_meso_from(&meso, &trips, bpr, ASSIGNMENT_CONVERGENCE, ASSIGNMENT_ROUNDS, &theirs);
    report("assigned from the given flows", &w.flows);
    let share = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(a, b)| (a - b).abs()).sum::<f64>() / theirs.iter().sum::<f64>();
    println!(
        "assigned from them, the arcs' flows change by {:.3} of the given flow summed, ending {:.3} from this commit's flows",
        share(&w.flows, &theirs),
        share(&w.flows, &a.flows)
    );
    Ok(())
}
