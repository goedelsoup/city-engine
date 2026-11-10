//! What a charge on driving into the starter city's office core would do to its commutes, as
//! Model 26W splits them. The core is the blocks with offices on them (ITE 710), the cordon
//! their edge, and a commute pays when it lives outside the core and works inside it; one
//! within the core, or leaving it, crosses inward nowhere and pays nothing. The charge is per
//! vehicle, in 1990 dollars, the model's own money, shared among its riders
//! (`Commute::charged`), and swept over the values given, else 0, 0.5, 1, 2 and 4.
//!
//! The quantitative city says what share of its workers live on each block and work on each,
//! and the rest is the commute health probe's, not level content or corpus values: the car's
//! time the busiest hour's drive the game takes between the blocks, a worker of household
//! income 40,000 1990 dollars and one vehicle a worker, outside the CBD, a car costing 10 1990
//! cents a km with 2 min out of the vehicle, shared rides 5 and 10 min slower with 4 and 6 min
//! out and half and a third the cost, a bike at 15 km/h, and walking at the mean of the desired
//! speeds the game's walkers draw along the streets. Work-zone employment density is taken at
//! 24 in the variable's own unit, the estimation data's median, handed to the binding as if in
//! the printed unit. The city has no transit, so none is open. Vehicles count a shared ride of
//! three or more at the gameplay default's occupancy.
//!
//! It splits commutes alone, from inside the city; play splits every trip, the parts beyond the
//! gates too, and answers a charge through `Game::set_cordon` (the play split probe). travel-demand's pack exports the Stockholm and London charges' effects
//! on traffic across their cordons with magnitudes, and the probe prints its own change beside
//! theirs, labelled as the corpus's; it fits nothing to them. Output is evidence about the engine, never about
//! cities.
//!
//!     cargo run --release -p game --example cordon-charge-probe -- [charges...]

use game::{block_commutes, block_values, DevelopmentDefaults, ModeChoiceDefaults, PersonTripDefaults, StarterCity};
use sim_core::mode_choice::{vehicles_per_person, Commute, Leg};

const SQUARE_MILE: f64 = 1609.344 * 1609.344;
/// The probe's bike, 15 km/h.
const BIKE: f64 = 15.0 / 3.6;
/// The probe's work-zone employment density, in the variable's own unit.
const DENSITY: f64 = 24.0;

fn main() -> Result<(), String> {
    let mut charges: Vec<f64> =
        std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    if charges.is_empty() {
        charges = vec![0.0, 0.5, 1.0, 2.0, 4.0];
    }
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let city = StarterCity::parse(&text)?;
    let d = DevelopmentDefaults::load(&root)?;
    let (set, model) = ModeChoiceDefaults::load(&root)?.work;
    let occupancy = PersonTripDefaults::load(&root)?.occupancy_3plus;
    let times = d.times.times(&city)?;
    let commutes = block_commutes(&city, &d.arsw, &times)?;
    let cells: Vec<(usize, usize)> = block_values(&city, &d.arsw, &times)?.iter().map(|b| (b.column, b.row)).collect();
    let n = cells.len();
    let core: Vec<bool> = cells
        .iter()
        .map(|&(column, row)| city.demand.blocks.iter().any(|b| (b.column, b.row) == (column, row) && b.land_use == "710"))
        .collect();
    let metres = |i: usize, j: usize| (cells[i].0.abs_diff(cells[j].0) + cells[i].1.abs_diff(cells[j].1)) as f64 * city.grid.block;
    let commute = |i: usize, j: usize| {
        let (car, m) = (times[i][j] / 60.0, metres(i, j));
        let km = m / 1000.0;
        let leg = |min: f64, out: f64, cost: f64| Some(Leg { time: min * 60.0, out_of_vehicle: out * 60.0, cost });
        let walk = if i == j { d.times.own } else { m / d.times.walk };
        Commute {
            income: 40_000.0,
            vehicles_per_worker: 1.0,
            cbd: false,
            employment_density: DENSITY / SQUARE_MILE,
            distance: m,
            legs: [
                leg(car + 2.0, 2.0, 0.10 * km),
                leg(car + 7.0, 4.0, 0.05 * km),
                leg(car + 12.0, 6.0, 0.10 * km / 3.0),
                None,
                leg(m / BIKE / 60.0, 0.0, 0.0),
                leg(walk / 60.0, 0.0, 0.0),
            ],
        }
    };
    let inward: Vec<(usize, usize)> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).filter(|&(i, j)| !core[i] && core[j]).collect();
    let crossing: f64 = inward.iter().map(|&(i, j)| commutes[i][j]).sum();
    let core_cells: Vec<_> = cells.iter().zip(&core).filter(|&(_, &c)| c).map(|(c, _)| *c).collect();
    println!("Model 26W set {set}; the core is the blocks {core_cells:?}, and {crossing:.3} of the city's workers commute into it across the cordon");
    let mut first = None;
    for charge in charges {
        let (mut vehicles, mut drive, mut walk_bike) = (0.0, 0.0, 0.0);
        for &(i, j) in &inward {
            let s = model.shares(&commute(i, j).charged(charge, occupancy))?;
            vehicles += commutes[i][j] * vehicles_per_person(&s, occupancy);
            drive += commutes[i][j] * (s[0] + s[1] + s[2]);
            walk_bike += commutes[i][j] * (s[4] + s[5]);
        }
        let base = *first.get_or_insert(vehicles);
        println!(
            "  charge {charge:>4.2} 1990 dollars: {:.4} vehicles a worker cross inward, {:+.1}% against the first; {:.1}% of those commutes go by car, {:.1}% walk or cycle",
            vehicles,
            100.0 * (vehicles / base - 1.0),
            100.0 * drive / crossing,
            100.0 * walk_bike / crossing
        );
    }
    let td = pack::load(&root.join("packs/travel-demand.json")).map_err(|e| e.to_string())?;
    for id in ["stockholm-charge-cuts-cordon-traffic", "stockholm-charge-cuts-cordon-traffic-2013", "london-charge-cuts-zone-entries"] {
        let e = td.effects.iter().find(|e| e.id == id).ok_or(format!("no {id}"))?;
        let m = e.magnitude.as_ref().ok_or(format!("{id} has no magnitude"))?;
        println!("travel-demand's {id}: {:?}, {} {}, the corpus's, {}", e.sign, m.value, m.unit.symbol(), m.basis);
    }
    Ok(())
}
