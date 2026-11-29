//! The work zone's employment density Model 26W is handed in play, beside other readings of it.
//! Play hands a trip ending on a city block that block's own density: its offices' gross floor at
//! ITE 710's 3.3 employees per 1,000 sq ft GFA and its retail's leasable floor at the same figure
//! (`binding::game_work_floor`), over the block's land, at most the estimation data's 1,068; a
//! trip ending at a gate takes 24 employees per commercial/industrial acre, net, the estimation
//! data's median (gameplay default `macro-work-zone-employment-density`), which every work zone
//! took before. The game holds no employees, only floor. So the probe also turns each block's
//! commercial floor into jobs at a floor area a worker, its own swept argument (25, 50 and 100 m²
//! by default) and no corpus value, and divides them by the block's land, the grid's block between
//! street centrelines squared. A block mixing
//! homes and work counts all its land as commercial, so its density is a lower bound, and land
//! between centrelines is more than the net land of a lot, a second lower bound.
//!
//! It then splits the city's commutes between blocks, by the quantitative city's equilibrium, with
//! the cordon charge probe's commutes (its speeds, waits, costs and 15 km/h bike, a probe's and not
//! level content), once at 24 for every work zone, once at each block's density as played and once
//! at each work block's own density at each swept floor area, and
//! prints the shares of the work trips and the vehicles a worker, for the starting city and after
//! development as played. The city has no transit, so none is open.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example work-density-probe -- [m² of floor a worker ...]

use game::{block_commutes, block_values, DevelopmentDefaults, ModeChoiceDefaults, ModeSplitDefaults, PersonTripDefaults, StarterCity};
use pack::units::Unit;
use sim_core::mode_choice::{vehicles_per_person, Commute, Leg, WorkModeChoice};

/// The probe's bike, 15 km/h.
const BIKE: f64 = 15.0 / 3.6;
/// The density play hands a gate's work zone, and handed every work zone before, employees per
/// commercial/industrial acre.
const PLAYED: f64 = 24.0;
/// The estimation data's maximum, employees per commercial/industrial acre.
const MAXIMUM: f64 = 1_068.0;
const ACRE: f64 = 4_046.856_422_4;
const ROUNDS: usize = 100;
const MODES: [&str; 6] = ["alone", "SR2", "SR3+", "transit", "bike", "walk"];

fn main() -> Result<(), String> {
    let mut per_worker: Vec<f64> =
        std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    if per_worker.is_empty() {
        per_worker = vec![25.0, 50.0, 100.0];
    }
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let start = StarterCity::parse(&text)?;
    let d = DevelopmentDefaults::load(&root)?;
    let (set, model) = ModeChoiceDefaults::load(&root)?.work;
    let occupancy = PersonTripDefaults::load(&root)?.occupancy_3plus;
    let floor = ModeSplitDefaults::load(&root)?.work_floor;
    println!(
        "Model 26W set {set}; play hands a gate's work zone {PLAYED} employees per commercial/industrial acre and a block its own, at {:.2} m² of office floor and {:.2} m² of retail floor a worker, at most {:.0}; the estimation data's maximum is {MAXIMUM}",
        1.0 / floor.per_floor_area,
        1.0 / floor.per_leasable_area,
        floor.most * ACRE
    );
    read("starting city", &start, &d, &model, occupancy, &floor, &per_worker)?;
    let mut grown = start.clone();
    let mut rounds = 0;
    while rounds < ROUNDS {
        let (demand, more) = d.develop(&grown)?;
        if more.is_empty() {
            break;
        }
        grown.demand = demand;
        rounds += 1;
    }
    read(&format!("after {rounds} rounds of development as played"), &grown, &d, &model, occupancy, &floor, &per_worker)
}

fn read(
    label: &str,
    city: &StarterCity,
    d: &DevelopmentDefaults,
    model: &WorkModeChoice,
    occupancy: f64,
    work: &binding::WorkFloor,
    per_worker: &[f64],
) -> Result<(), String> {
    println!("== {label}");
    let times = d.times.times(city)?;
    let commutes = block_commutes(city, &d.arsw, &times)?;
    let cells: Vec<(usize, usize)> = block_values(city, &d.arsw, &times)?.iter().map(|b| (b.column, b.row)).collect();
    let n = cells.len();
    let land = city.grid.block * city.grid.block;
    let floor: Vec<f64> = cells
        .iter()
        .map(|&cell| {
            city.demand
                .blocks
                .iter()
                .filter(|b| (b.column, b.row) == cell)
                .map(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0))
                .sum()
        })
        .collect();
    let played: Vec<f64> = cells
        .iter()
        .map(|&cell| {
            let workers: f64 = city
                .demand
                .blocks
                .iter()
                .filter(|b| (b.column, b.row) == cell)
                .map(|b| b.floor_area.unwrap_or(0.0) * work.per_floor_area + b.leasable_area.unwrap_or(0.0) * work.per_leasable_area)
                .sum();
            (workers / land).min(work.most) * ACRE
        })
        .collect();
    let mixed: Vec<bool> = cells
        .iter()
        .map(|&cell| city.demand.blocks.iter().any(|b| (b.column, b.row) == cell && b.dwellings.unwrap_or(0.0) > 0.0))
        .collect();
    let drawn: Vec<f64> = (0..n).map(|j| (0..n).map(|i| commutes[i][j]).sum()).collect();
    println!(
        "block land {:.0} m², {:.3} acres, between centrelines; {:.3} of the city's workers commute between its blocks",
        land,
        land / ACRE,
        drawn.iter().sum::<f64>()
    );
    print!("{:>9} {:>10} {:>6} {:>9} {:>10}", "block", "floor m²", "homes", "workers", "as played");
    for w in per_worker {
        print!(" {:>13}", format!("jobs/ac @{w}"));
    }
    println!();
    for j in (0..n).filter(|&j| floor[j] > 0.0) {
        print!(
            "{:>9} {:>10.0} {:>6} {:>9.4} {:>10.1}",
            format!("({}, {})", cells[j].0, cells[j].1),
            floor[j],
            if mixed[j] { "yes" } else { "no" },
            drawn[j],
            played[j]
        );
        for w in per_worker {
            print!(" {:>13.1}", floor[j] / w / (land / ACRE));
        }
        println!();
    }
    let metres = |i: usize, j: usize| (cells[i].0.abs_diff(cells[j].0) + cells[i].1.abs_diff(cells[j].1)) as f64 * city.grid.block;
    let commute = |i: usize, j: usize, density: f64| {
        let (car, m) = (times[i][j] / 60.0, metres(i, j));
        let km = m / 1000.0;
        let leg = |min: f64, out: f64, cost: f64| Some(Leg { time: min * 60.0, out_of_vehicle: out * 60.0, cost });
        let walk = if i == j { d.times.own } else { m / d.times.walk };
        Commute {
            income: 40_000.0,
            vehicles_per_worker: 1.0,
            cbd: false,
            employment_density: Unit::EmployeePerCommercialAcre.to_si(density),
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
    let split = |density: &dyn Fn(usize) -> f64| -> Result<([f64; 6], f64), String> {
        let (mut shares, mut vehicles, mut total) = ([0.0; 6], 0.0, 0.0);
        for (i, row) in commutes.iter().enumerate() {
            for (j, &c) in row.iter().enumerate() {
                if c <= 0.0 {
                    continue;
                }
                let s = model.shares(&commute(i, j, density(j)))?;
                for k in 0..6 {
                    shares[k] += c * s[k];
                }
                vehicles += c * vehicles_per_person(&s, occupancy);
                total += c;
            }
        }
        Ok((shares.map(|s| s / total), vehicles / total))
    };
    print!("{:>26}", "density");
    for m in MODES {
        print!(" {m:>7}");
    }
    println!(" {:>9} {:>10}", "veh/wkr", "vs 24");
    let (everywhere, played_vehicles) = split(&|_| PLAYED)?;
    let row = |name: &str, (s, v): ([f64; 6], f64)| {
        print!("{name:>26}");
        for x in s {
            print!(" {x:>7.4}");
        }
        println!(" {v:>9.4} {:>+9.2}%", 100.0 * (v / played_vehicles - 1.0));
    };
    row(&format!("{PLAYED} everywhere, as before"), (everywhere, played_vehicles));
    row("own, as played", split(&|j| played[j])?);
    for w in per_worker {
        let own = |j: usize| floor[j] / w / (land / ACRE);
        let (s, v) = split(&own)?;
        row(&format!("own at {w} m² a worker"), (s, v));
        let capped = |j: usize| own(j).min(MAXIMUM);
        if (0..n).any(|j| own(j) > MAXIMUM) {
            row(&format!("  capped at {MAXIMUM}"), split(&capped)?);
        }
    }
    Ok(())
}
