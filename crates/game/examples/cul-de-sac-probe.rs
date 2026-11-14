//! What a cul-de-sac does — a street built by points that ends within a block, its end a
//! one-leg junction where vehicles turn back in one sweep and walkers turn round — against the
//! same city without it: on the starter city, with a spur up from the first row's street into
//! the south-west block, and on the free city, with Cross Lane stopped short of Hill Street.
//! For each it prints the block the head lies in — its kerbs, their lengths and shares and the
//! trip ends and vehicles a day on them — the day, person trips, walk share, vehicle trips,
//! vehicle-km and the busiest hour's mean drive block to block, the intersections the design
//! measures count, the walkway's nodes, ends and walls, and the vehicles a day on the street's
//! last piece out and back. Before them the head's gameplay default: its radius, the speed the
//! pack's relation caps the turn at there and the half circle's time; after them the refusals a
//! street's end still meets. The trips are ITE's, the links' vehicles the equilibrium's, and a
//! weekday stands for every day. A probe; output is evidence about the engine, never about
//! cities.
//!
//!     cargo run --release -p game --example cul-de-sac-probe

use game::{Game, Place, Street, StreetBuildingDefaults, StreetLimits};
use sim_core::network::{JunctionId, LinkId};
use std::f64::consts::PI;

/// The city's day: person trips, those walked, vehicle trips, vehicle-kilometres, and the
/// busiest hour's mean drive between blocks, s, weighted by the trips between them.
struct Day {
    persons: f64,
    walked: f64,
    vehicles: f64,
    vkm: f64,
    drive: f64,
}

fn day(game: &Game) -> Day {
    let mut d = Day { persons: 0.0, walked: 0.0, vehicles: 0.0, vkm: 0.0, drive: f64::NAN };
    let hourly: Vec<f64> = (0..24).map(|h| game.trips_in(h).1.iter().map(|t| t.rate).sum::<f64>()).collect();
    for h in 0..24 {
        let t = game.travel(h);
        d.persons += t.persons * 3600.0;
        d.walked += t.walked * 3600.0;
        d.vkm += t.driving * 3600.0 / 1e3;
        d.vehicles += game.trips_in(h).0.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
    }
    let busiest = (0..24).max_by(|&a, &b| hourly[a].total_cmp(&hourly[b])).expect("24 hours");
    if let Some(near) = &game.city().deterrence {
        let ends = game.city().ends();
        let block = |link: LinkId, on: bool| {
            ends.iter().find(|e| if on { e.on.contains(&link) } else { e.off.contains(&link) }).and_then(|e| match e.place {
                Place::Block(c, r, _) => Some((c, r)),
                Place::Gate(_) => None,
            })
        };
        let (mut rate, mut time) = (0.0, 0.0);
        for t in game.trips_in(busiest).1 {
            if let (Some(from), Some(to)) = (block(t.origin, true), block(t.destination, false)) {
                if let Some(s) = near.time(from, to) {
                    rate += t.rate;
                    time += t.rate * s;
                }
            }
        }
        d.drive = time / rate;
    }
    d
}

/// `game` with `street` built and finished.
fn built(mut game: Game, street: &Street, b: &StreetBuildingDefaults) -> Result<Game, String> {
    game.build_street(street, &StreetBuildingDefaults { construction: 0.0, ..*b })?;
    game.set_speed(1.0);
    while !game.street_works().is_empty() {
        game.frame(0.01);
    }
    Ok(game)
}

/// What the probe prints of one city, `with` the cul-de-sac whose head is at `head`, if any,
/// against `without` it.
fn report(without: &Game, with: &Game, head: [f64; 2]) {
    let g = with.lens().meso().graph();
    let head_j = (0..g.junction_count()).map(JunctionId).find(|&j| g.junction(j).position == head).expect("the head is a junction");
    let out = (0..g.link_count()).map(LinkId).find(|&l| g.link(l).from == head_j).expect("a link out of the head");
    let into = (0..g.link_count()).map(LinkId).find(|&l| g.link(l).to == head_j).expect("a link into the head");
    let ends = with.city().ends();
    let home = ends.iter().find(|e| e.on.contains(&out)).expect("the head's block");
    let Place::Block(c, r, part) = home.place else { panic!("the head lies in a block") };
    let before = without.city().ends().into_iter().find(|e| matches!(e.place, Place::Block(bc, br, _) if (bc, br) == (c, r)));
    println!(
        "  the head at {head:?} lies in block ({c}, {r}) {part:?}, which had {} kerbs and has {}:",
        before.as_ref().map_or(0, |e| e.on.len()),
        home.on.len()
    );
    let (trip_ends, vehicles) = (with.trip_ends(), with.vehicles_a_day());
    println!("    kerb  length m   share  trip ends a day  vehicles a day");
    for (i, &l) in home.on.iter().enumerate() {
        let mark = if l == out {
            "  out to the head"
        } else if l == into {
            "  back from the head"
        } else {
            ""
        };
        println!(
            "    {:>4}  {:>8.1}  {:>6.4}  {:>15.1}  {:>14.1}{mark}",
            l.0,
            g.link(l).length,
            home.share[i],
            trip_ends[l.0],
            vehicles[l.0].0 + vehicles[l.0].1
        );
    }
    for (label, game) in [("without", without), ("with   ", with)] {
        let d = day(game);
        let m = game.city().design_measures(400.0, 3);
        let (w, crossings) = game.city().walkway();
        println!(
            "  {label}: {:.0} person trips, walk share {:.4}, {:.0} vehicle trips, {:.1} vehicle-km, busiest hour's mean drive block to block {:.2} s; {} intersections; walkway {} nodes, {} ends, {} walls, {} crossings",
            d.persons,
            d.walked / d.persons,
            d.vehicles,
            d.vkm,
            d.drive,
            m.intersections,
            w.node_count(),
            w.ends().len(),
            w.walls().len(),
            crossings.len()
        );
    }
    let bends = with.city().bends();
    let bend = bends[head_j.0].expect("the head is a bend");
    println!(
        "  the head turns {:.4} rad; the last piece out, link {}, and back, link {}, are capped at {:.2} km/h and no other link is capped: {}",
        bend.deflection,
        out.0,
        into.0,
        with.link_cap(out).unwrap_or(f64::NAN) * 3.6,
        (0..g.link_count()).map(LinkId).all(|l| with.link_cap(l).is_none() || l == out || l == into)
    );
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let b = StreetBuildingDefaults::load(&root)?;
    let starter = Game::load(&root)?;
    let bend = &starter.defaults().bend;
    let cap = bend.speed.at(bend.head_radius);
    println!(
        "the head's radius is the gameplay default cul-de-sac-radius, {} m; the pack's relation ({}) caps the turn there at {:.2} m/s, {:.1} km/h, and the half circle takes {:.1} s",
        bend.head_radius,
        bend.set,
        cap,
        cap * 3.6,
        PI * bend.head_radius / cap
    );
    let street = |points: &[[f64; 2]]| Street { points: points.to_vec(), bends: Vec::new() };
    let (xs, ys) = starter.city().lattice();
    let spur = street(&[[xs[2], ys[1]], [xs[2], ys[2]]]);
    println!("starter city, with a spur from {:?} up to {:?} in the south-west block:", spur.points[0], spur.points[1]);
    report(&starter, &built(Game::load(&root)?, &spur, &b)?, spur.points[1]);
    let text = std::fs::read_to_string(root.join("free-city.toml")).map_err(|e| e.to_string())?;
    let short = text.replacen("[640.0, 514.0]]", "[640.0, 400.0]]", 1);
    assert_ne!(short, text, "Cross Lane ends at [640, 514]");
    let (free, free_short) = (Game::load_map(&root, "free-city.toml", None)?, Game::load_text(&root, &short, None)?);
    println!(
        "free city, with Cross Lane stopped at [640, 400] short of Hill Street: {} blocks instead of {}",
        free_short.city().cells().len(),
        free.city().cells().len()
    );
    report(&free, &free_short, [640.0, 400.0]);
    println!("refusals a street's end still meets, in the starter city:");
    for points in [[[xs[1], ys[2]], [xs[0], ys[2]]], [[xs[2], ys[1]], [xs[2], ys[2] + 40.0]], [[xs[2], ys[1]], [xs[2], ys[2] + 35.0]]] {
        let s = street(&points);
        println!(
            "  {:?} to {:?}: {}",
            s.points[0],
            s.points[1],
            starter.city().street_refusal(&s, StreetLimits::NONE).unwrap_or_else(|| "allowed".into())
        );
    }
    Ok(())
}
