//! How the founded city's trips split by mode at the game's traveller and at Model 26W's
//! estimation sample's: the household income, vehicles a worker and drive-alone cost a mile and
//! a trip travel-demand's pack withholds for units the engine's schema has only since
//! cb44e0e6, read around the pack as gameplay defaults with their spans
//! (`SampleTravellerDefaults`, `binding::game_sample_traveller`). The game's traveller is the
//! gameplay defaults' (`ModeSplitDefaults`): 40,000 1990 dollars, one vehicle a worker, 0.10
//! 1990 dollars a km and nothing a trip. The probe loads `map`'s city, the starter city's file
//! unless another is given, split as play splits it, and splits it again with each of the
//! sample's four values set alone into the game's traveller, with the two parts of the cost set
//! together, and with all four, printing over the day the person trips, those walked and the
//! walk share, the vehicle trips and the vehicle-kilometres, each beside the game's with the
//! change. Nothing in play reads the sample's values; whether the game's traveller should become
//! the sample's is a decision the figures inform, not one the probe takes. Output is evidence
//! about the engine, never about cities.
//!
//!     cargo run --release -p game --example traveller-probe -- [map]

use game::{Game, MacroDefaults, ModeSplitDefaults, SampleTravellerDefaults};
use sim_core::mode_choice::Traveller;

const MILE: f64 = 1609.344;

struct Day {
    persons: f64,
    walked: f64,
    vehicles: f64,
    vkm: f64,
}

fn day(game: &Game) -> Day {
    let mut d = Day { persons: 0.0, walked: 0.0, vehicles: 0.0, vkm: 0.0 };
    for h in 0..24 {
        let t = game.travel(h);
        d.persons += t.persons * 3600.0;
        d.walked += t.walked * 3600.0;
        d.vkm += t.driving * 3600.0 / 1e3;
        d.vehicles += game.trips_in(h).0.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
    }
    d
}

fn describe(t: &Traveller) -> String {
    format!(
        "income {:.0} 1990 dollars, {:.2} vehicles a worker, a car at {:.2} 1990 cents a mile ({:.3} dollars a km) and {:.1} cents a trip",
        t.income,
        t.vehicles_per_worker,
        t.car_cost * MILE * 100.0,
        t.car_cost * 1000.0,
        t.car_cost_per_trip * 100.0
    )
}

fn main() -> Result<(), String> {
    let map = std::env::args().nth(1).unwrap_or_else(|| "starter-city.toml".to_string());
    let root = pack::repo_root()?;
    let macro_ = MacroDefaults::load(&root)?;
    let defaults = ModeSplitDefaults::load(&root)?;
    let sample = SampleTravellerDefaults::load(&root)?;
    let game_t = defaults.traveller;
    let s = &sample.sample;
    println!("{map}");
    println!("the game's traveller, the gameplay defaults': {}", describe(&game_t));
    println!("Model 26W's estimation sample's, read around travel-demand's pack as gameplay defaults with their spans:");
    for v in [&s.income, &s.vehicles_per_worker, &s.car_cost_per_mile, &s.car_cost_per_trip] {
        println!("  {}: {} ({:?}), from {}: {:?}", v.id, v.unit.symbol(), v.tier, v.node, v.span);
    }
    println!("  as a traveller: {}", describe(&s.traveller));
    let variants: [(&str, Traveller); 7] = [
        ("the game's", game_t),
        ("income alone", Traveller { income: s.traveller.income, ..game_t }),
        ("vehicles a worker alone", Traveller { vehicles_per_worker: s.traveller.vehicles_per_worker, ..game_t }),
        ("cost a mile alone", Traveller { car_cost: s.traveller.car_cost, ..game_t }),
        ("cost a trip alone", Traveller { car_cost_per_trip: s.traveller.car_cost_per_trip, ..game_t }),
        (
            "both parts of the cost",
            Traveller { car_cost: s.traveller.car_cost, car_cost_per_trip: s.traveller.car_cost_per_trip, ..game_t },
        ),
        ("the sample's", s.traveller),
    ];
    let mut game = Game::load_map(&root, &map, None)?;
    println!("the day's trips, split by mode as play splits them, at each traveller:");
    println!("  traveller                 person trips   walked   walk share   vehicle trips   vehicle-km");
    let mut base: Option<Day> = None;
    for (name, t) in variants {
        game.set_mode_split(ModeSplitDefaults { traveller: t, ..defaults.clone() }, &macro_)?;
        let d = day(&game);
        let share = d.walked / d.persons;
        match &base {
            None => println!("  {name:<24} {:>13.1} {:>8.1} {:>12.4} {:>15.1} {:>12.1}", d.persons, d.walked, share, d.vehicles, d.vkm),
            Some(b) => println!(
                "  {name:<24} {:>13.1} {:>8.1} {:>12.4} {:>15.1} {:>12.1}   walked {:+.1}%, vehicles {:+.2}%, vehicle-km {:+.2}%",
                d.persons,
                d.walked,
                share,
                d.vehicles,
                d.vkm,
                100.0 * (d.walked / b.walked - 1.0),
                100.0 * (d.vehicles / b.vehicles - 1.0),
                100.0 * (d.vkm / b.vkm - 1.0)
            ),
        }
        if base.is_none() {
            base = Some(d);
        }
    }
    println!("the figures are the engine's, about its own split; nothing is fitted or applied");
    Ok(())
}
