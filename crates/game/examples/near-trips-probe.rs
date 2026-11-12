//! What making the city's trips near (`Game::set_near`) does to walking, cycling and driving on
//! `map`, the starter city's file unless another is given (`Game::load_map`): the city as
//! founded, its trips near, and after `rounds` rounds of development
//! (`DevelopmentDefaults::develop`, founded on `map` by `DevelopmentDefaults::founded_on`, its
//! trips worked out again by `Game::set_demand`) with its trips spread by the game's gravity
//! model (`game::settled`) and near, with how many
//! blocks grew. For each it prints the person trips a day
//! and those walked, with walking's share, the minutes a week a worker making the gameplay
//! default's commutes at the day's mean trip walks and cycles, WHO HEAT's reduction in all-cause
//! mortality risk for each, given apart, and the vehicle-kilometres driven a day. A weekday
//! stands for every day. First it prints the times between the blocks the near trips are worked
//! out with, and in the busiest hour the share of the city's trips that run from a block to a
//! block and their mean time, by the gravity model and near.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example near-trips-probe -- [rounds] [map]

use game::{DevelopmentDefaults, FleetDefaults, Game, HeatDefaults, MacroDefaults, MicroDefaults, NearDefaults, Place, StarterCity};

const WEEK_MIN: f64 = 7.0 * 24.0 * 60.0;

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(5), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let map = std::env::args().nth(2).unwrap_or_else(|| "starter-city.toml".to_string());
    let root = pack::repo_root()?;
    let load = || Game::load_map(&root, &map, None);
    let (heat, near, d, macro_) =
        (HeatDefaults::load(&root)?, NearDefaults::load(&root)?, DevelopmentDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let d = d.founded_on(load()?.city())?;
    println!("{map}");
    println!("HEAT set {}; {} commutes a week; ARSW nu {} a second", heat.set, heat.commutes, near.nu);
    let grow = |near_: bool| -> Result<(String, Game), String> {
        let mut game = load()?;
        if near_ {
            game.set_near(Some(&near), &macro_, Some(&fleet))?;
        }
        let mut grew = 0;
        for _ in 0..rounds {
            let (demand, grown) = d.develop(game.city())?;
            grew += grown.len();
            game.set_demand(demand, &macro_, Some(&fleet))?;
        }
        Ok((format!("{rounds} rounds, {grew} grew{}", if near_ { ", near" } else { "" }), game))
    };
    let mut cases: Vec<(String, Game)> = vec![("as founded".to_string(), load()?)];
    let mut near_game = load()?;
    near_game.set_near(Some(&near), &macro_, Some(&fleet))?;
    let n = near_game.city().deterrence.clone().ok_or("the trips are not near")?;
    let apart: Vec<f64> = n.times.iter().flatten().copied().collect();
    println!(
        "{} blocks, {:.0} s to {:.0} s apart, {:.1} s on average",
        n.cells.len(),
        apart.iter().copied().fold(f64::INFINITY, f64::min),
        apart.iter().copied().fold(0.0, f64::max),
        apart.iter().sum::<f64>() / apart.len() as f64
    );
    let hour = game::busiest_hour(near_game.city(), &macro_);
    let gravity = load()?.city().clone();
    for (name, city) in [("gravity", &gravity), ("near", near_game.city())] {
        let ends = city.ends();
        let block = |link, on: bool| {
            ends.iter().find(|e| if on { e.on.contains(&link) } else { e.off.contains(&link) }).and_then(|e| match e.place {
                Place::Block(c, r, _) => Some((c, r)),
                Place::Gate(_) => None,
            })
        };
        let trips = game::city_trips(city as &StarterCity, &macro_, hour);
        let all: f64 = trips.iter().map(|t| t.rate).sum();
        let between: Vec<(f64, f64)> =
            trips.iter().filter_map(|t| Some((t.rate, n.time(block(t.origin, true)?, block(t.destination, false)?)?))).collect();
        let rate: f64 = between.iter().map(|b| b.0).sum();
        println!(
            "hour {hour}, {name}: {:.4} of {:.4} vehicles a second run block to block, {:.1}%, {:.2} s apart on average",
            rate,
            all,
            100.0 * rate / all,
            between.iter().map(|b| b.0 * b.1).sum::<f64>() / rate
        );
    }
    cases.push(("trips near".to_string(), near_game));
    cases.push(grow(false)?);
    cases.push(grow(true)?);
    println!("case                       person trips  trips walked  walked  min walked  min cycled  walking   cycling   vehicle-km");
    println!("                                  a day         a day   share      a week      a week  risk off  risk off       a day");
    for (name, game) in cases {
        let a = game.active_health(&heat).ok_or("the trips are not split by mode")?;
        let vkm: f64 = (0..24).map(|h| game.travel(h).driving * 3.6).sum();
        println!(
            "{name:<26} {:>12.0}  {:>12.0}  {:>6.4}  {:>10.2}  {:>10.2}  {:>8.5}  {:>8.5}  {:>10.0}",
            a.persons,
            a.walked,
            a.walked / a.persons,
            a.walking * WEEK_MIN,
            a.cycling * WEEK_MIN,
            a.walking_off,
            a.cycling_off,
            vkm
        );
    }
    Ok(())
}
