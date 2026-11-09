//! Whether a street built round the starter city's grid (`Game::build` on every segment of
//! `StarterCity::buildable`, the band between the grid and the city's edge) takes the traffic
//! crossing it between its gates off its homes: alone, with the street between the two office
//! blocks closed to vehicles (`Game::set_closed`), and with each other street closed in turn,
//! each with the streets beside homes unsigned and signed with a limit (`Game::set_street_limit`
//! on `Game::streets_beside_homes`), by default 30 km/h. For the city as founded, while the ring
//! is being built, and with it open, it prints the vehicles a day on the ring, the vehicle-km a
//! day beside homes and the part driven by trips between two gates
//! (`Game::vehicles_a_day_marked`), the level the average dwelling hears and the loudest home's;
//! then the seconds a vehicle takes at no flow to drive straight on along a link of the grid into
//! one of its signalled junctions and along one of the ring's (`sim_core::assign::arcs`), on
//! average, and the ring's lane-metres and what building it costs (`Game::build_cost`). The ring opens at
//! once and its junctions give way, as they do by default in the band. The links' vehicles are
//! the equilibrium's, but how they divide among trips is one division of many it allows. A
//! weekday stands for every day, and the city is as founded.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example bypass-probe -- [km/h]

use game::{BudgetDefaults, Game, NoiseExposureDefaults, Place, SpeedLimitDefaults, StreetBuildingDefaults};
use sim_core::assign::{arcs, Bpr};
use sim_core::network::{LaneGraph, LinkId};

/// The founded links, which keep their ids however the city is built on.
const FOUNDED: usize = 80;

/// Whether each of `game`'s links is one it built: the parts of the founded links cut where a
/// built street meets them are new links too, so those are the links no link of `founded` runs
/// along.
fn built(game: &Game, founded: &Game) -> Vec<bool> {
    let (g, f) = (game.lens().meso().graph(), founded.lens().meso().graph());
    let ends = |g: &LaneGraph, l: usize| (g.junction(g.link(LinkId(l)).from).position, g.junction(g.link(LinkId(l)).to).position);
    (0..g.link_count())
        .map(|l| {
            let (a, b) = ends(g, l);
            !(0..f.link_count()).any(|k| {
                let (p, q) = ends(f, k);
                let on = |x: [f64; 2]| (0..2).all(|i| x[i] >= p[i].min(q[i]) && x[i] <= p[i].max(q[i]));
                on(a) && on(b)
            })
        })
        .collect()
}

/// The vehicles a day on the links `game` built, the vehicle-km a day on `homes` and the part
/// of them between two gates, the level the average dwelling hears and the loudest home's;
/// `founded` is the city as founded.
fn measure(game: &Game, founded: &Game, homes: &[LinkId], n: &NoiseExposureDefaults) -> [f64; 5] {
    let g = game.lens().meso().graph();
    let gates: Vec<(LinkId, LinkId)> =
        game.city().ends().into_iter().filter_map(|e| matches!(e.place, Place::Gate(_)).then(|| (e.on[0], e.off[0]))).collect();
    let day = game.vehicles_a_day();
    let gate_day = game.vehicles_a_day_marked(|t| gates.iter().any(|g| g.0 == t.origin) && gates.iter().any(|g| g.1 == t.destination));
    let built = built(game, founded);
    let ring: f64 = (0..day.len()).filter(|&l| built[l]).map(|l| day[l].0 + day[l].1).sum::<f64>() / 2.0 + 0.0;
    let (mut km, mut gate_km) = (0.0, 0.0);
    for l in homes {
        let length = g.link(*l).length / 1e3;
        km += (day[l.0].0 + day[l.0].1) * length;
        gate_km += gate_day[l.0] * length;
    }
    let (mut heard, mut all, mut home) = (0.0, 0.0, f64::NEG_INFINITY);
    for l in game.block_lden(n) {
        let on = game
            .city()
            .demand
            .blocks
            .iter()
            .filter(|b| (b.column, b.row) == (l.column, l.row))
            .filter_map(|b| b.dwellings)
            .fold(0.0, |a, b| a + b);
        heard += on * l.db.unwrap_or(0.0);
        all += on;
        if on > 0.0 {
            home = home.max(l.db.unwrap_or(0.0));
        }
    }
    [ring, km, gate_km, heard / all, home]
}

fn main() -> Result<(), String> {
    let km_h: f64 = std::env::args().nth(1).map_or(Ok(30.0), |a| a.parse().map_err(|_| format!("not a speed: {a}")))?;
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let limit = SpeedLimitDefaults::load(&root, Some(km_h))?.limit;
    let b = StreetBuildingDefaults::load(&root)?;
    let costs = BudgetDefaults::load(&root)?.streets;
    let city = Game::load(&root)?;
    let homes = city.streets_beside_homes();
    let ring = city.city().buildable();
    let g = city.lens().meso().graph();
    let back = |k: LinkId| (0..FOUNDED).map(LinkId).find(|&l| g.link(l).from == g.link(k).to && g.link(l).to == g.link(k).from);
    let mut streets: Vec<Vec<LinkId>> = Vec::new();
    for l in (0..FOUNDED).map(LinkId) {
        if !streets.iter().any(|s| s.contains(&l)) {
            streets.push(std::iter::once(l).chain(back(l).filter(|&b| b != l)).collect());
        }
    }
    let kerb = city.city().kerbs(2, 2)[1];
    let offices: Vec<LinkId> = std::iter::once(kerb).chain(back(kerb)).collect();
    // `ring`: none, being built, or open.
    let made = |ring_state: usize, signed: bool, closed: &[LinkId]| -> Result<Game, String> {
        let mut game = Game::load(&root)?;
        if signed {
            game.set_street_limit(&homes, limit)?;
        }
        if ring_state > 0 {
            let now = StreetBuildingDefaults { construction: if ring_state == 2 { 0.0 } else { b.construction }, ..b };
            game.build(&ring, &now)?;
            if ring_state == 2 {
                game.set_speed(1.0);
                while !game.works().is_empty() {
                    game.frame(0.01);
                }
            }
        }
        if !closed.is_empty() {
            game.set_closed(closed, true)?;
        }
        Ok(game)
    };
    println!(
        "limit {km_h} km/h on {} links beside homes; the ring is {} segments, the office street links {:?}",
        homes.len(),
        ring.len(),
        offices.iter().map(|l| l.0).collect::<Vec<_>>()
    );
    println!("city                     homes' streets  vehicles a day on the ring  vehicle-km beside homes  between gates  average dwelling's Lden  loudest home");
    let cases: [(&str, usize, &[LinkId]); 4] =
        [("as founded", 0, &[]), ("ring being built", 1, &[]), ("ring open", 2, &[]), ("ring, office street shut", 2, &offices)];
    for (name, state, closed) in cases {
        for signed in [false, true] {
            let m = measure(&made(state, signed, closed)?, &city, &homes, &n);
            let h = if signed { "signed" } else { "unsigned" };
            println!("{name:<24} {h:>14}  {:>26.0}  {:>23.0}  {:>13.0}  {:>23.2}  {:>12.2}", m[0], m[1], m[2], m[3], m[4]);
        }
    }
    println!("with the ring open, each street closed in turn");
    println!("links    unsigned: vehicle-km beside homes  between gates  Lden    signed: vehicle-km beside homes  between gates  Lden");
    for street in &streets {
        let ids: Vec<String> = street.iter().map(|l| l.0.to_string()).collect();
        let mut cells = Vec::new();
        for signed in [false, true] {
            match made(2, signed, street) {
                Ok(game) => {
                    let m = measure(&game, &city, &homes, &n);
                    cells.push(format!("{:>32.0}  {:>13.0}  {:>5.2}", m[1], m[2], m[3]));
                }
                Err(e) => {
                    cells.push(format!("  refused: {e}"));
                    break;
                }
            }
        }
        println!("{:<7}  {}", ids.join(","), cells.join("  "));
    }
    // Straight on: the link out runs the way the link in does.
    let open = made(2, false, &[])?;
    let m = open.lens().meso();
    let g = m.graph();
    let way = |l: LinkId| {
        let (p, q) = (g.junction(g.link(l).from).position, g.junction(g.link(l).to).position);
        [(q[0] - p[0]).signum(), (q[1] - p[1]).signum()]
    };
    let ours = built(&open, &city);
    let (mut signalled, mut on_ring) = (Vec::new(), Vec::new());
    for a in arcs(m) {
        if a.to.is_some_and(|to| way(to) == way(a.link)) {
            let t = a.time(Bpr { a: 0.0, b: 1.0 }, 0.0);
            if a.signal.is_some() {
                signalled.push(t);
            } else if ours[a.link.0] {
                on_ring.push(t);
            }
        }
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    println!(
        "straight on at no flow: {:.1} s on average along a link into a signalled junction ({} arcs), {:.1} s along the ring ({} arcs)",
        mean(&signalled),
        signalled.len(),
        mean(&on_ring),
        on_ring.len()
    );
    let metres = city.city().lane_metres(&ring);
    println!(
        "the ring lays {metres:.0} lane-metres of through lane, costing {:.0} dollars of {} at the price of {:?}",
        city.build_cost(&ring, &costs, &b),
        costs.year,
        b.stand_in
    );
    Ok(())
}
