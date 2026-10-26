//! Mode shares from the game's work mode choice, Model 26W, over a probe's commutes: a worker
//! of the given household income (thousands of 1990 dollars) and vehicles per worker going 1 to
//! 20 km to work zones in and out of the CBD, at a work-zone employment density of 0, 24 and
//! 1,068 in the variable's own unit. travel-demand holds that the printed employees a square
//! mile is not that unit, whose median is 24 and maximum 1,068 in the estimation data, and
//! leaves what it is open; the pack still gives the printed unit, so the probe hands the binding
//! each value as if in it, and the model's term is its coefficient times the value.
//!
//! The commutes' speeds, waits and costs are a probe's, not level content or corpus values: a
//! car at 30 km/h with 2 min out of the vehicle and 10 1990 cents a km, shared rides 5 and 10
//! min slower with 4 and 6 min out and half and a third the cost, transit at 20 km/h with 10
//! min out and a 1990 dollar's fare, a bike at 15 km/h and walking at 5 km/h. They show what
//! the model does on the engine, and nothing about workers.
//!
//! `cargo run --release -p game --example mode-probe -- [income [vehicles per worker]]`

use game::ModeChoiceDefaults;
use sim_core::mode_choice::{Commute, Leg};

const SQUARE_MILE: f64 = 1609.344 * 1609.344;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize, default: f64| args.get(i).map_or(Ok(default), |a| a.parse::<f64>().map_err(|e| format!("{a}: {e}")));
    let (income, vpw) = (arg(0, 40.0)? * 1000.0, arg(1, 1.0)?);
    let (set, model) = ModeChoiceDefaults::load(&pack::repo_root()?)?.work;
    println!("Model 26W, set {set}; household income {income:.0} 1990 dollars, {vpw} vehicles a worker");
    println!(
        "{:>5} {:>7} {:>4}  {:>6} {:>6} {:>6} {:>6} {:>6} {:>6}",
        "km", "density", "CBD", "alone", "SR2", "SR3+", "trans", "bike", "walk"
    );
    for km in [1.0, 2.0, 5.0, 10.0, 20.0] {
        for density in [0.0, 24.0, 1_068.0] {
            for cbd in [false, true] {
                let minutes = |kmh: f64| km / kmh * 60.0;
                let leg = |min: f64, out: f64, cost: f64| Some(Leg { time: min * 60.0, out_of_vehicle: out * 60.0, cost });
                let car = minutes(30.0);
                let c = Commute {
                    income,
                    vehicles_per_worker: vpw,
                    cbd,
                    employment_density: density / SQUARE_MILE,
                    distance: km * 1000.0,
                    legs: [
                        leg(car + 2.0, 2.0, 0.10 * km),
                        leg(car + 7.0, 4.0, 0.05 * km),
                        leg(car + 12.0, 6.0, 0.10 * km / 3.0),
                        leg(minutes(20.0) + 10.0, 10.0, 1.0),
                        leg(minutes(15.0), 0.0, 0.0),
                        leg(minutes(5.0), 0.0, 0.0),
                    ],
                };
                let p = model.shares(&c)?;
                println!(
                    "{km:>5} {density:>7} {:>4}  {:>6.3} {:>6.3} {:>6.3} {:>6.3} {:>6.3} {:>6.3}",
                    if cbd { "yes" } else { "no" },
                    p[0],
                    p[1],
                    p[2],
                    p[3],
                    p[4],
                    p[5]
                );
            }
        }
    }
    Ok(())
}
