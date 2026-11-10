//! What taking roadspace away and adding it do to the starter city's traffic, set beside the
//! effects travel-demand's pack exports for each: `roadspace-removal-cuts-screenline-traffic` and
//! `added-lane-km-raises-vkt`, with the magnitudes it gives them. The screenline runs north to south 1 m west of the grid's second
//! column of junctions, so the first column of blocks lies west of it and the rest east, and it
//! crosses each street running east to west there. The probe counts the screenline's traffic
//! two ways: the vehicles a day on the links that cross it, both ways, and the vehicles a day
//! on trips with an end on either side of it, an end lying where the middle of its links does.
//! The two differ because the engine's trips start and end on a block's kerbs, so a link that
//! crosses the line carries the trip ends on it as well as the traffic crossing. Each of those
//! streets is closed to vehicles in turn (`Game::set_closed`), its two ways together, and for
//! each it prints both counts and the vehicle-km a day the city drives, against the city as
//! founded. Then the ring is built round the grid and opened at once (`Game::build` on every
//! segment of `StarterCity::ring`), and it prints the lane-km before and after, the vehicle-km
//! a day and their arc elasticity against the lane-km. The vehicles and vehicle-km are each
//! hour's trips assigned to equilibrium as the game routes them (`Game::vehicles_a_day`), each
//! link's vehicles times its length. The day's vehicle trips are ITE's for the city's land and
//! do not change with its streets. The magnitudes are printed as the corpus's, with their basis;
//! nothing is fitted to either. A weekday stands for every day, and the city is as founded.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example road-supply-probe

use game::{Game, StreetBuildingDefaults};
use sim_core::network::LinkId;

/// The founded links, which keep their ids however the city is built on.
const FOUNDED: usize = 80;

/// The day's vehicle-km, the vehicles a day on links crossing the screenline at `x` and on trips
/// with an end either side of it, and the vehicle trips.
fn measure(game: &Game, x: f64) -> (f64, f64, f64, f64) {
    let g = game.lens().meso().graph();
    let mid = |l: &LinkId| (g.junction(g.link(*l).from).position[0] + g.junction(g.link(*l).to).position[0]) / 2.0;
    let ends = game.city().ends();
    let side = |link: LinkId, on: bool| {
        let e = ends.iter().find(|e| if on { e.on.contains(&link) } else { e.off.contains(&link) }).expect("every trip runs between ends");
        let links: Vec<&LinkId> = e.on.iter().chain(&e.off).collect();
        links.iter().map(|l| mid(l)).sum::<f64>() / links.len() as f64 > x
    };
    let day = game.vehicles_a_day();
    let (mut km, mut across) = (0.0, 0.0);
    for (l, (cars, heavy)) in day.iter().enumerate() {
        let link = g.link(LinkId(l));
        km += (cars + heavy) * link.length / 1e3;
        let (a, b) = (g.junction(link.from).position[0], g.junction(link.to).position[0]);
        if (a - x) * (b - x) < 0.0 {
            across += cars + heavy;
        }
    }
    let (mut trips, mut between) = (0.0, 0.0);
    for h in 0..24 {
        for t in game.trips_in(h).0.iter() {
            trips += t.rate * 3600.0;
            if side(t.origin, true) != side(t.destination, false) {
                between += t.rate * 3600.0;
            }
        }
    }
    (km, across, between, trips)
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let td = pack::load(&root.join("packs/travel-demand.json")).map_err(|e| e.to_string())?;
    for id in ["roadspace-removal-cuts-screenline-traffic", "added-lane-km-raises-vkt"] {
        let e = td.effects.iter().find(|e| e.id == id).ok_or(format!("no {id}"))?;
        let m = e.magnitude.as_ref().ok_or(format!("{id} has no magnitude"))?;
        println!("travel-demand's {id}: {:?}, {} {}, the corpus's, {}", e.sign, m.value, m.unit.symbol(), m.basis);
    }
    let city = Game::load(&root)?;
    let g = city.lens().meso().graph();
    let xs: Vec<f64> = (0..g.junction_count()).map(|j| g.junction(sim_core::network::JunctionId(j)).position[0]).collect();
    let mut columns = xs.clone();
    columns.sort_by(f64::total_cmp);
    columns.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    // The outermost columns are the gates' far ends, so the grid's second column is the third.
    let x = columns[2] - 1.0;
    let back = |k: LinkId| (0..FOUNDED).map(LinkId).find(|&l| g.link(l).from == g.link(k).to && g.link(l).to == g.link(k).from);
    let crosses = |l: LinkId| (g.junction(g.link(l).from).position[0] - x) * (g.junction(g.link(l).to).position[0] - x) < 0.0;
    let mut streets: Vec<Vec<LinkId>> = Vec::new();
    for l in (0..FOUNDED).map(LinkId).filter(|&l| crosses(l)) {
        if !streets.iter().any(|s| s.contains(&l)) {
            streets.push(std::iter::once(l).chain(back(l).filter(|&b| b != l)).collect());
        }
    }
    let (km0, across0, between0, trips0) = measure(&city, x);
    println!("screenline at x = {x:.1} m crosses {} streets", streets.len());
    println!("city                 on links crossing  change  on trips across  change  vehicle-km a day  change  vehicle trips a day");
    let row = |name: &str, (km, across, between, trips): (f64, f64, f64, f64)| {
        let pc = |a: f64, b: f64| format!("{:>+5.1}%", 100.0 * (a / b - 1.0));
        println!(
            "{name:<20} {across:>17.0}  {}  {between:>15.0}  {}  {km:>16.0}  {}  {trips:>19.0}",
            pc(across, across0),
            pc(between, between0),
            pc(km, km0)
        );
    };
    row("as founded", (km0, across0, between0, trips0));
    for street in &streets {
        let ids: Vec<String> = street.iter().map(|l| l.0.to_string()).collect();
        let mut game = Game::load(&root)?;
        let name = format!("links {} closed", ids.join(","));
        match game.set_closed(street, true) {
            Ok(()) => row(&name, measure(&game, x)),
            Err(e) => println!("{name:<20} refused: {e}"),
        }
    }
    let b = StreetBuildingDefaults::load(&root)?;
    let mut ringed = Game::load(&root)?;
    ringed.build(&city.city().ring(), &StreetBuildingDefaults { construction: 0.0, ..b })?;
    ringed.set_speed(1.0);
    while !ringed.works().is_empty() {
        ringed.frame(0.01);
    }
    let ring = measure(&ringed, x);
    let km1 = ring.0;
    let lane_km = |g: &Game| g.lane_metres().iter().sum::<f64>() / 1e3;
    let (l0, l1) = (lane_km(&city), lane_km(&ringed));
    row("ring open", ring);
    println!(
        "lane-km {l0:.2} as founded, {l1:.2} with the ring; arc elasticity of vehicle-km against lane-km {:.4}",
        (km1 / km0).ln() / (l1 / l0).ln()
    );
    Ok(())
}
