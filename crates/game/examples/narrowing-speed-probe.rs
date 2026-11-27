//! What the speed falls traffic-design's lane-narrowing mechanism holds for a narrowing a driver
//! feels would do to the starter city, were the streets beside its homes narrowed so
//! (`NarrowingComparatorDefaults`): each fall is taken off the cars' desired speed on those
//! streets, as a limit with a share of one at the free desired speed less the fall
//! (`Game::set_street_limit`), and the day is run as `street-limit-probe` runs it. Beside them,
//! the corpus's own comparison: the same streets signed 20 mph in a city signed 30 mph, at the
//! engine's limit share. Then what the engine itself does with a narrower lane: works that close
//! a lane on the streets they meet (`Game::build` with no construction time, read before the
//! works open), and the grid's lane width, which no desired speed reads.
//! The game narrows no street, and the probe applies nothing.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example narrowing-speed-probe

use game::{Game, NarrowingComparatorDefaults, SpeedLimitDefaults, StreetBuildingDefaults};
use sim_core::idm::SpeedLimit;
use sim_core::network::LinkId;

const MPH: f64 = 1609.344 / 3600.0;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let c = NarrowingComparatorDefaults::load(&root)?.comparators;
    let base = Game::load(&root)?;
    let homes = base.streets_beside_homes();
    let free = base.lens().micro().link_idm(homes[0]).v0;
    let heavy = base.heavy().map(|h| h.v0);
    println!(
        "narrowing falls from {} at {}: rumble strips {:.1} mph, chokers {:.1}–{:.1}, Ewing's narrowings {:.1}",
        binding::LANE_NARROWING_NODE,
        c.tier,
        c.rumble_strips / MPH,
        c.chokers.0 / MPH,
        c.chokers.1 / MPH,
        c.review / MPH
    );
    println!(
        "free car v0 {:.2} km/h ({:.1} mph); heavy v0 {}; {} of {} links beside homes",
        free * 3.6,
        free / MPH,
        heavy.map_or("none".into(), |v| format!("{:.2} km/h", v * 3.6)),
        homes.len(),
        base.lens().meso().graph().link_count()
    );
    let narrowed = |fall: f64| -> Result<Game, String> {
        let mut g = Game::load(&root)?;
        g.set_street_limit(&homes, Some(SpeedLimit { limit: free - fall, share: 1.0 }))?;
        Ok(g)
    };
    let thirty = 30.0 * MPH * 3.6;
    let twenty = SpeedLimitDefaults::load(&root, Some(20.0 * MPH * 3.6))?.limit;
    let mut in_thirty = Game::load_under(&root, Some(thirty))?;
    in_thirty.set_street_limit(&homes, twenty)?;
    let cases: Vec<(String, Game)> = vec![
        ("none".into(), Game::load(&root)?),
        (format!("chokers' least, {:.1} mph", c.chokers.0 / MPH), narrowed(c.chokers.0)?),
        (format!("Ewing's narrowings, {:.1} mph", c.review / MPH), narrowed(c.review)?),
        (format!("chokers' most, {:.1} mph", c.chokers.1 / MPH), narrowed(c.chokers.1)?),
        (format!("rumble strips, {:.1} mph", c.rumble_strips / MPH), narrowed(c.rumble_strips)?),
        ("city signed 30 mph".into(), Game::load_under(&root, Some(thirty))?),
        ("homes 20 mph, city 30".into(), in_thirty),
    ];
    println!(
        "narrowed beside homes          car v0 km/h  fall mph  heavy v0 km/h  vehicle-km beside homes  on the rest  vehicle trips  walked and cycled, h"
    );
    for (name, game) in cases {
        let g = game.lens().meso().graph();
        let p = game.lens().micro().link_idm(homes[0]);
        let heavy_here = game.heavy().map(|h| game.lens().micro().link_limit(homes[0]).map_or(h.v0, |l| l.on(&h).v0));
        let (mut on, mut rest) = (0.0, 0.0);
        for hour in game.vehicles_by_hour() {
            for (l, (cars, heavy)) in hour.into_iter().enumerate() {
                let km = (cars + heavy) * 3600.0 * g.link(LinkId(l)).length / 1e3;
                if homes.contains(&LinkId(l)) {
                    on += km;
                } else {
                    rest += km;
                }
            }
        }
        let (mut vehicles, mut active) = (0.0, 0.0);
        for h in 0..24 {
            let t = game.travel(h);
            vehicles += game.trips_in(h).0.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
            active += t.walking + t.cycling;
        }
        println!(
            "{name:<29}  {:>11.2}  {:>8.2}  {:>13}  {on:>23.0}  {rest:>11.0}  {vehicles:>13.0}  {active:>20.1}",
            p.v0 * 3.6,
            (free - p.v0) / MPH,
            heavy_here.map_or("-".into(), |v| format!("{:.2}", v * 3.6)),
        );
    }

    // Works: the ring built with no construction time, read before its works open, when each
    // link the works meet keeps a lane fewer each way.
    let mut works = Game::load(&root)?;
    let before = works.lane_metres();
    let ring = works.city().ring();
    let b = StreetBuildingDefaults::load(&root)?;
    works.build(&ring, &StreetBuildingDefaults { construction: 0.0, ..b })?;
    let during = works.lane_metres();
    let met: Vec<usize> = before.iter().zip(&during).enumerate().filter(|(_, (a, d))| *d < *a).map(|(l, _)| l).collect();
    let moved = met
        .iter()
        .filter(|&&l| (works.lens().micro().link_idm(LinkId(l)).v0 - base.lens().micro().link_idm(LinkId(l)).v0).abs() > 1e-12)
        .count();
    let closed: f64 = met.iter().map(|&l| before[l] - during[l]).sum();
    println!("works: {} links keep a lane fewer, {closed:.0} lane-metres closed; desired speed moved on {moved} of them", met.len());
    println!(
        "lane width: the grid's {:.2} m sets street widths, crossings and asphalt; no desired speed reads it",
        base.city().grid.lane_width
    );
    Ok(())
}
