//! What splitting a block's trips among its kerbs by frontage, the gameplay default kerb-split
//! the game runs on, does against the equal split it ran on before, each city laid under both
//! (`Game::set_kerb_split`): on the starter city as founded, where every kerb is a block long
//! and the two splits coincide, so that any difference is the laying again; with home block
//! (1, 1) cut north–south, whose halves have two kerbs of a block and two of half one and whose
//! southern neighbour five; and on the free city, whose faces are no squares. For each it prints
//! every block's kerbs with their lengths, their shares under each split and the trip ends and
//! vehicles a day on them, the day under each — person trips, walk share, vehicle trips,
//! vehicle-km and the busiest hour's mean drive from block to block — the vehicles a day moved
//! between links and the links that move most. The trips are ITE's, the links' vehicles the
//! equilibrium's, and a weekday stands for every day. The probe applies neither split to the
//! game. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example kerb-split-probe

use game::{Game, KerbSplit, Place, Segment, StreetBuildingDefaults};
use sim_core::network::LinkId;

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
            if let Some(s) = near.time(block(t.origin, true).unwrap_or((0, 0)), block(t.destination, false).unwrap_or((0, 0))) {
                if block(t.origin, true).is_some() && block(t.destination, false).is_some() {
                    rate += t.rate;
                    time += t.rate * s;
                }
            }
        }
        d.drive = time / rate;
    }
    d
}

/// The two segments north–south through the middle of block (`column`, `row`).
fn through(column: usize, row: usize) -> Vec<Segment> {
    let (x, y) = (2 * column, 2 * row);
    let line = |p: [usize; 2], q: [usize; 2]| Segment::new(p, q).expect("neighbours on a line");
    vec![line([x, y - 1], [x, y]), line([x, y], [x, y + 1])]
}

/// A way of making a game to measure.
type Make<'a> = Box<dyn Fn() -> Result<Game, String> + 'a>;

/// `game` with each block's trips split among its kerbs by `split`.
fn split(mut game: Game, split: KerbSplit) -> Result<Game, String> {
    game.set_kerb_split(split)?;
    Ok(game)
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let b = StreetBuildingDefaults::load(&root)?;
    let cut = |root: &std::path::Path| -> Result<Game, String> {
        let mut game = Game::load(root)?;
        game.build(&through(1, 1), &StreetBuildingDefaults { construction: 0.0, ..b })?;
        game.set_speed(1.0);
        while !game.works().is_empty() {
            game.frame(0.01);
        }
        Ok(game)
    };
    println!(
        "the gameplay default kerb-split is {:?}; each city is laid under both splits and the probe applies neither",
        Game::load(&root)?.city().kerb_split
    );
    let cases: [(&str, Make); 3] = [
        ("starter city as founded, where the two splits coincide", Box::new(|| Game::load(&root))),
        ("starter city with home block (1, 1) cut north-south", Box::new(|| cut(&root))),
        ("free city", Box::new(|| Game::load_map(&root, "free-city.toml", None))),
    ];
    for (name, make) in &cases {
        let equal = split(make()?, KerbSplit::Equal)?;
        let frontage = split(make()?, KerbSplit::Frontage)?;
        println!("{name}:");
        let g = equal.lens().meso().graph();
        let (ends_e, ends_f) = (equal.city().ends(), frontage.city().ends());
        let (trip_ends_e, trip_ends_f) = (equal.trip_ends(), frontage.trip_ends());
        let (day_e, day_f) = (equal.vehicles_a_day(), frontage.vehicles_a_day());
        let total = |d: &[(f64, f64)], l: LinkId| d[l.0].0 + d[l.0].1;
        println!("  block             kerb  length m  share equal  share frontage  trip ends a day equal  frontage  vehicles a day equal  frontage");
        let mut kerbs: Vec<LinkId> = Vec::new();
        for (e, f) in ends_e.iter().zip(&ends_f) {
            let Place::Block(c, r, part) = e.place else { continue };
            assert_eq!((&e.on, &e.place), (&f.on, &f.place));
            for (i, &l) in e.on.iter().enumerate() {
                kerbs.push(l);
                println!(
                    "  {:<16} {:>5}  {:>8.1}  {:>11.4}  {:>14.4}  {:>21.1}  {:>8.1}  {:>20.1}  {:>8.1}",
                    if i == 0 { format!("({c}, {r}) {part:?}") } else { String::new() },
                    l.0,
                    g.link(l).length,
                    e.share[i],
                    f.share[i],
                    trip_ends_e[l.0],
                    trip_ends_f[l.0],
                    total(&day_e, l),
                    total(&day_f, l)
                );
            }
        }
        for (label, game) in [("equal", &equal), ("frontage", &frontage)] {
            let d = day(game);
            println!(
                "  the day, {label:<8}: {:.0} person trips, walk share {:.4}, {:.0} vehicle trips, {:.1} vehicle-km, busiest hour's mean drive block to block {:.2} s",
                d.persons,
                d.walked / d.persons,
                d.vehicles,
                d.vkm,
                d.drive
            );
        }
        let mut moved: Vec<(f64, LinkId)> = (0..g.link_count()).map(LinkId).map(|l| (total(&day_f, l) - total(&day_e, l), l)).collect();
        let all: f64 = moved.iter().map(|m| m.0.abs()).sum::<f64>() / 2.0;
        let on_kerbs: f64 = moved.iter().filter(|m| kerbs.contains(&m.1)).map(|m| m.0.abs()).sum::<f64>() / 2.0;
        moved.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        println!("  vehicles a day moved between links {all:.1}, of them between kerbs {on_kerbs:.1}; the links that move most:");
        for (d, l) in moved.iter().take(5) {
            println!(
                "    link {:>3} {:>6.1} m{}: {:.1} -> {:.1} ({d:+.1})",
                l.0,
                g.link(*l).length,
                if kerbs.contains(l) { ", a kerb" } else { "" },
                total(&day_e, *l),
                total(&day_f, *l)
            );
        }
    }
    Ok(())
}
