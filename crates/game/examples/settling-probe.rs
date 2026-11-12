//! How the game's gravity model settles (`game::settled_in`) on `map`, the starter city's file
//! unless another is given: the passes the feedback between the busiest hour's trips and the drive
//! between the blocks makes, the time it takes on this machine, and in that hour the share of the
//! city's trips that run from a block to a block and their mean drive, with the trips spread by
//! what each end sends alone and by the settled gravity model.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example settling-probe -- [map]

use game::{busiest_hour, city_trips, settled_in, MacroDefaults, MesoDefaults, Place, StarterCity};

fn main() -> Result<(), String> {
    let map = std::env::args().nth(1).unwrap_or_else(|| "starter-city.toml".to_string());
    let root = pack::repo_root()?;
    let (meso, macro_) = (MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let free = StarterCity::parse(&std::fs::read_to_string(root.join(&map)).map_err(|e| e.to_string())?)?;
    let d = &macro_.distribution;
    println!("{map}: {} b {} c {:.6} per s, settled below {} of the hour's trips moved", d.picked, d.b, d.c, d.settled);
    let started = std::time::Instant::now();
    let (city, passes) = settled_in(&free, &meso, &macro_);
    println!("{passes} passes, {:.2} s on this machine", started.elapsed().as_secs_f64());
    let g = city.deterrence.clone().ok_or("not settled")?;
    let hour = busiest_hour(&city, &macro_);
    for (name, c) in [("by what each end sends", &free), ("gravity", &city)] {
        let ends = c.ends();
        let block = |link, on: bool| {
            ends.iter().find(|e| if on { e.on.contains(&link) } else { e.off.contains(&link) }).and_then(|e| match e.place {
                Place::Block(col, row, _) => Some((col, row)),
                Place::Gate(_) => None,
            })
        };
        let trips = city_trips(c, &macro_, hour);
        let all: f64 = trips.iter().map(|t| t.rate).sum();
        let between: Vec<(f64, f64)> =
            trips.iter().filter_map(|t| Some((t.rate, g.time(block(t.origin, true)?, block(t.destination, false)?)?))).collect();
        let rate: f64 = between.iter().map(|b| b.0).sum();
        println!(
            "hour {hour}, {name}: {rate:.4} of {all:.4} vehicles a second run block to block, {:.1}%, {:.1} s apart on average",
            100.0 * rate / all,
            between.iter().map(|b| b.0 * b.1).sum::<f64>() / rate
        );
    }
    Ok(())
}
