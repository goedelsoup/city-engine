//! What WHO HEAT would make of the starter city's walks and rides to work. The quantitative city says what
//! share of its workers live on each block and work on each, at the blocks' times as the game
//! takes them; each worker makes the gameplay default's commutes a week, and HEAT turns a
//! block's mean weekly walking, and its cycling, to work into a reduction in all-cause mortality
//! risk.
//!
//! In play every trip drives, as NCHRP 758's baseline gives walking and biking none, so every
//! block walks and cycles none and HEAT finds nothing. The probe also splits each pair of blocks' commutes
//! by Model 26W, the car's time the busiest hour's drive the game takes between them and its
//! length, and the walk's, the blocks between them along the streets, walked at the mean of the
//! desired speeds the game's walkers draw. A commute within a block walks for the time a block
//! is from itself, which the game takes as 0. The city has no transit, so none is open. The rest
//! is the commute probe's, not level content or corpus values: a worker of household income
//! 40,000 1990 dollars and one vehicle a worker, outside the CBD, a car costing 10 1990 cents a
//! km with 2 min out of the vehicle, shared rides 5 and 10 min slower with 4 and 6 min out and
//! half and a third the cost, and a bike at 15 km/h. Work-zone employment density is swept at 0,
//! 24 and 1,068 in the variable's own unit, handed to the binding as if in the printed unit, as
//! the commute probe does. A ride lasts the bike leg's time, at the probe's 15 km/h, not HEAT's
//! own cycling speed, which it uses only to turn a distance into a time. Walking and cycling are
//! printed apart and not added, as the pack gives no rule for combining them, and only commutes
//! count. Output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example commute-health-probe

use game::{block_commutes, block_values, DevelopmentDefaults, HeatDefaults, ModeChoiceDefaults, StarterCity};
use sim_core::mode_choice::{Commute, Leg};

const SQUARE_MILE: f64 = 1609.344 * 1609.344;
const WEEK_MIN: f64 = 7.0 * 24.0 * 60.0;
/// The probe's bike, 15 km/h.
const BIKE: f64 = 15.0 / 3.6;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let city = StarterCity::parse(&text)?;
    let d = DevelopmentDefaults::load(&root)?;
    let heat = HeatDefaults::load(&root)?;
    let (set, model) = ModeChoiceDefaults::load(&root)?.work;
    let times = d.times.times(&city)?;
    let commutes = block_commutes(&city, &d.arsw, &times)?;
    let cells: Vec<(usize, usize)> = block_values(&city, &d.arsw, &times)?.iter().map(|b| (b.column, b.row)).collect();
    let n = cells.len();
    let metres = |i: usize, j: usize| (cells[i].0.abs_diff(cells[j].0) + cells[i].1.abs_diff(cells[j].1)) as f64 * city.grid.block;
    let walk: Vec<Vec<f64>> =
        (0..n).map(|i| (0..n).map(|j| if i == j { d.times.own } else { metres(i, j) / d.times.walk }).collect()).collect();
    let ride: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| metres(i, j) / BIKE).collect()).collect();
    println!(
        "WHO HEAT set {}, {} commutes a week; Model 26W set {set}; the blocks' times driven by a share of {:?}, walking at {:.2} m/s",
        heat.set, heat.commutes, d.times.driving, d.times.walk
    );
    let living: Vec<f64> = commutes.iter().map(|r| r.iter().sum()).collect();
    let print = |label: &str, walked: &[f64], cycled: &[f64]| {
        println!("{label}:");
        for (i, &(column, row)) in cells.iter().enumerate().filter(|&(i, _)| living[i] > 0.0) {
            println!(
                "  ({column}, {row}) {:.3} of workers live here: {:>5.1} min a week walking to work, HEAT risk {:.4} lower; {:>5.1} cycling, {:.4} lower",
                living[i],
                walked[i] * WEEK_MIN,
                heat.walking.risk_reduction(walked[i]),
                cycled[i] * WEEK_MIN,
                heat.cycling.risk_reduction(cycled[i])
            );
        }
        let mean = |v: &[f64]| -> f64 { v.iter().zip(&living).map(|(w, l)| w * l).sum() };
        let (walked, cycled) = (mean(walked), mean(cycled));
        println!(
            "  every worker {:.1} min a week walking, HEAT risk {:.4} lower; {:.1} cycling, {:.4} lower",
            walked * WEEK_MIN,
            heat.walking.risk_reduction(walked),
            cycled * WEEK_MIN,
            heat.cycling.risk_reduction(cycled)
        );
    };
    let walk_bike = game::PersonTripDefaults::load(&root)?.baseline.walk_bike;
    let baseline = vec![vec![walk_bike; n]; n];
    print(
        "the engine's mode shares",
        &heat.commute_activity(&commutes, &baseline, &walk),
        &heat.commute_activity(&commutes, &baseline, &ride),
    );
    for density in [0.0, 24.0, 1_068.0] {
        let (mut share, mut bike) = (vec![vec![0.0; n]; n], vec![vec![0.0; n]; n]);
        for (i, (row, bikes)) in share.iter_mut().zip(bike.iter_mut()).enumerate() {
            for (j, (s, b)) in row.iter_mut().zip(bikes.iter_mut()).enumerate().filter(|&(j, _)| j != i) {
                let (car, m) = (times[i][j] / 60.0, metres(i, j));
                let km = m / 1000.0;
                let leg = |min: f64, out: f64, cost: f64| Some(Leg { time: min * 60.0, out_of_vehicle: out * 60.0, cost });
                let c = Commute {
                    income: 40_000.0,
                    vehicles_per_worker: 1.0,
                    cbd: false,
                    employment_density: density / SQUARE_MILE,
                    distance: m,
                    legs: [
                        leg(car + 2.0, 2.0, 0.10 * km),
                        leg(car + 7.0, 4.0, 0.05 * km),
                        leg(car + 12.0, 6.0, 0.10 * km / 3.0),
                        None,
                        leg(ride[i][j] / 60.0, 0.0, 0.0),
                        leg(walk[i][j] / 60.0, 0.0, 0.0),
                    ],
                };
                let shares = model.shares(&c)?;
                (*s, *b) = (shares[5], shares[4]);
            }
        }
        let label = format!("Model 26W at employment density {density} in the variable's own unit");
        print(&label, &heat.commute_activity(&commutes, &share, &walk), &heat.commute_activity(&commutes, &bike, &ride));
    }
    Ok(())
}
