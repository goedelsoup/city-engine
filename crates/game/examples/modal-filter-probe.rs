//! Where the traffic crossing the starter city between its gates goes when the street between
//! the two office blocks with no dwellings is closed to vehicles (`Game::set_closed`), as a
//! modal filter closes it: block 2,2's east kerb and the link back along the same street. With
//! the street open and closed, and the streets beside homes unsigned and signed with a limit
//! (`Game::set_street_limit` on `Game::streets_beside_homes`), by default 30 km/h, it prints the
//! vehicles a day on the closed street, the vehicle-km a day beside homes, past the office blocks
//! (ITE 710; their kerbs and the links back along the same streets, less those beside homes) and
//! elsewhere, each with the part driven by trips between two gates
//! (`Game::vehicles_a_day_marked`), the day's vehicle trips and hours walked and cycled, then the
//! level the average dwelling hears, the loudest block with dwellings', the loudest block's, and
//! the relative risk of ischaemic heart disease over the dwellings. The links' vehicles are the
//! equilibrium's, but how they divide among trips is one division of many it allows. A weekday
//! stands for every day, and the city is as founded.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example modal-filter-probe -- [km/h]

use game::{Game, NoiseExposureDefaults, Place, SpeedLimitDefaults};
use sim_core::network::LinkId;

fn main() -> Result<(), String> {
    let km_h: f64 = std::env::args().nth(1).map_or(Ok(30.0), |a| a.parse().map_err(|_| format!("not a speed: {a}")))?;
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let (_, ihd) = &n.ihd;
    let limit = SpeedLimitDefaults::load(&root, Some(km_h))?.limit;
    let city = Game::load(&root)?;
    let homes = city.streets_beside_homes();
    let offices: Vec<(usize, usize)> =
        city.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
    let g = city.lens().meso().graph();
    let back = |k: LinkId| (0..g.link_count()).map(LinkId).find(|&l| g.link(l).from == g.link(k).to && g.link(l).to == g.link(k).from);
    let mut past: Vec<LinkId> = offices
        .iter()
        .flat_map(|&(c, r)| city.city().kerbs(c, r))
        .flat_map(|k| std::iter::once(k).chain(back(k)))
        .filter(|l| !homes.contains(l))
        .collect();
    past.sort_by_key(|l| l.0);
    past.dedup();
    let kerb = city.city().kerbs(2, 2)[1];
    let street: Vec<LinkId> = std::iter::once(kerb).chain(back(kerb)).collect();
    let gates: Vec<(LinkId, LinkId)> =
        city.city().ends().into_iter().filter_map(|e| matches!(e.place, Place::Gate(_)).then(|| (e.on[0], e.off[0]))).collect();
    let between_gates = |o: LinkId, d: LinkId| gates.iter().any(|g| g.0 == o) && gates.iter().any(|g| g.1 == d);
    println!(
        "limit {km_h} km/h on {} links beside homes; {} links past the offices {offices:?}; the street closed is links {:?}",
        homes.len(),
        past.len(),
        street.iter().map(|l| l.0).collect::<Vec<_>>()
    );
    println!(
        "street  homes' streets  on the closed street  vehicle-km beside homes  between gates  past the offices  between gates  elsewhere  between gates  vehicle trips  walked and cycled, h"
    );
    let mut levels = Vec::new();
    for closed in [false, true] {
        for signed in [false, true] {
            let mut game = Game::load(&root)?;
            if signed {
                game.set_street_limit(&homes, limit)?;
            }
            if closed {
                game.set_closed(&street, true)?;
            }
            let g = game.lens().meso().graph();
            let day = game.vehicles_a_day();
            let gate_day = game.vehicles_a_day_marked(|t| between_gates(t.origin, t.destination));
            let (mut km, mut gate_km) = ([0.0; 3], [0.0; 3]);
            for (l, &(cars, heavy)) in day.iter().enumerate() {
                let at = if homes.contains(&LinkId(l)) {
                    0
                } else if past.contains(&LinkId(l)) {
                    1
                } else {
                    2
                };
                let length = g.link(LinkId(l)).length / 1e3;
                km[at] += (cars + heavy) * length;
                gate_km[at] += gate_day[l] * length;
            }
            let on_street = street.iter().map(|l| day[l.0].0 + day[l.0].1).fold(0.0, |a, b| a + b);
            let (mut vehicles, mut active) = (0.0, 0.0);
            for h in 0..24 {
                vehicles += game.trips_in(h).0.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
                let t = game.travel(h);
                active += t.walking + t.cycling;
            }
            let (s, h) = (if closed { "closed" } else { "open" }, if signed { "signed" } else { "unsigned" });
            println!(
                "{s:>6}  {h:>14}  {on_street:>20.0}  {:>23.0}  {:>13.0}  {:>16.0}  {:>13.0}  {:>9.0}  {:>13.0}  {vehicles:>13.0}  {active:>20.1}",
                km[0], gate_km[0], km[1], gate_km[1], km[2], gate_km[2],
            );
            let (mut heard, mut risk, mut all, mut home) = (0.0, 0.0, 0.0, f64::NEG_INFINITY);
            let blocks = game.block_lden(&n);
            for l in &blocks {
                let on = game
                    .city()
                    .demand
                    .blocks
                    .iter()
                    .filter(|b| (b.column, b.row) == (l.column, l.row))
                    .filter_map(|b| b.dwellings)
                    .fold(0.0, |a, b| a + b);
                let db = l.db.unwrap_or(0.0);
                heard += on * db;
                risk += on * l.db.map_or(0.0, |d| ihd.relative_risk(d));
                all += on;
                if on > 0.0 {
                    home = home.max(db);
                }
            }
            let (loudest, at) = blocks
                .iter()
                .filter_map(|l| l.db.map(|d| (d, (l.column, l.row))))
                .fold((f64::NEG_INFINITY, (0, 0)), |a, b| if b.0 > a.0 { b } else { a });
            levels.push(format!(
                "{s:>6}  {h:>14}  {:>23.2}  {home:>12.2}  {loudest:>13.2}  {:>8}  {:>13.5}",
                heard / all,
                format!("{},{}", at.0, at.1),
                risk / all
            ));
        }
    }
    println!("street  homes' streets  average dwelling's Lden  loudest home  loudest block  which one  relative risk");
    for l in levels {
        println!("{l}");
    }
    Ok(())
}
