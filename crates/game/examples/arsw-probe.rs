//! Ahlfeldt, Redding, Sturm and Wolf's quantitative city (`game::ArswDefaults`) on the starter
//! city's nine blocks and on a hypothetical row of them, as shares of workers and ratios of
//! prices, which are all the engine's closure gives in any unit of floor, land or workers.
//!
//! On the starter city the probe runs `game::block_values`, the viewer's prices, at the times
//! between the blocks `game::BlockTimes` gives, which it prints beside the walk alone. It prints
//! where workers live and work and each block's prices and land rent under the six Berlin
//! estimates and with either spillover, or both, set to none.
//!
//! On the row, nine blocks a junction's spacing apart hold homes of equal floor, but for the
//! middle one, which holds offices. The probe prints how residents and floor and land prices
//! fall off with distance from the offices at walking times and at times k times as long, with
//! and without residential spillovers, beside the gradient the model gives with none. The row's
//! one block of offices has no workers around it but its own, so there a block's own density
//! counts in its spillovers whatever `arsw-own-block-spillover` says. Nothing in the loop runs
//! the model.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example arsw-probe

use game::{block_values, ArswDefaults, BlockTimes, StarterCity};
use sim_core::arsw::{equilibrium, Arsw, Block};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let m = ArswDefaults::load(&root)?.0;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let city = StarterCity::parse(&text)?;
    let t = BlockTimes::load(&root)?;
    let (walk, times) = (t.walk, t.times(&city)?);
    let walking = BlockTimes { driving: None, ..t.clone() }.times(&city)?;
    let step = city.grid.block / walk;
    println!(
        "ε {}, ν {:.4}/min, λ {}, δ {:.4}/min, η {}, ρ {:.4}/min; α {}, β {}, µ {}",
        m.epsilon,
        m.nu * 60.0,
        m.lambda,
        m.delta * 60.0,
        m.eta,
        m.rho * 60.0,
        m.alpha,
        m.beta,
        m.mu
    );
    println!("a block's walk is {} m at {walk} m/s, {step:.1} s", city.grid.block);
    println!(
        "the blocks are apart by {}, a block {} s from itself; s from each block, by column and row, to each",
        t.driving.map_or("walking".to_string(), |s| format!("the drive at the busiest hour and the walk, {s} of trips driving")),
        t.own
    );
    for (i, row) in times.iter().enumerate() {
        let cells: Vec<String> = row.iter().zip(&walking[i]).map(|(t, w)| format!("{t:5.0} ({w:3.0})")).collect();
        println!("  {}  walking in brackets", cells.join(" "));
    }
    let variants = [
        ("estimates", m),
        ("λ = 0", Arsw { lambda: 0.0, ..m }),
        ("η = 0", Arsw { eta: 0.0, ..m }),
        ("λ = η = 0", Arsw { lambda: 0.0, eta: 0.0, ..m }),
    ];

    println!("the starter city's blocks under game::block_values, by column and row: dwellings and commercial m²");
    for b in &city.demand.blocks {
        let size = b.dwellings.or(b.floor_area).or(b.leasable_area).unwrap_or(0.0);
        println!("  ({}, {}) {} {size}", b.column, b.row, b.land_use);
    }
    for (label, v) in &variants {
        println!("{label}: each against the mean over the blocks that have one");
        println!("  block   residents  workers  floor price  commercial price  land rent");
        let opt = |x: Option<f64>| x.map_or("-".into(), |x| format!("{x:.4}"));
        for b in block_values(&city, v, &times)? {
            println!(
                "  ({}, {}) {:9.4} {:8.4} {:>12} {:>17} {:10.4}",
                b.column,
                b.row,
                b.residents,
                b.workers,
                opt(b.floor_price),
                opt(b.commercial_price),
                b.land_rent
            );
        }
    }

    let n = 9;
    let mid = n / 2;
    let row: Vec<Block> = (0..n)
        .map(|i| {
            let (residential_floor, commercial_floor) = if i == mid { (0.0, 1.0) } else { (1.0, 0.0) };
            Block { residential_floor, commercial_floor, land: 1.0, productivity: 1.0, amenity: 1.0 }
        })
        .collect();
    println!("a row of {n} blocks, offices in the middle, each block's own density in its spillovers: by blocks from the offices, against the next block");
    let m = Arsw { own_in_spillovers: true, ..m };
    for k in [0.25, 1.0, 4.0] {
        let times: Vec<Vec<f64>> = (0..n).map(|a: usize| (0..n).map(|b: usize| a.abs_diff(b) as f64 * step * k).collect()).collect();
        let bare = (m.nu * step * k / (1.0 + (1.0 - m.beta) * m.epsilon)).exp();
        println!("  times ×{k}, {:.1} s a block; with no spillovers each block out holds 1/{bare:.4} of the one before", step * k);
        println!("  {:>12} {:>3} {:>9} {:>11} {:>8}", "", "d", "residents", "floor price", "land");
        for (label, v) in [("estimates", m), ("η = 0", Arsw { eta: 0.0, ..m })] {
            let e = equilibrium(&v, &row, &times)?;
            for d in 1..=mid {
                let i = mid + d;
                let floor = e.floor_price[i] / e.floor_price[mid + 1];
                println!(
                    "  {:>12} {d:>3} {:9.4} {floor:11.4} {:8.4}",
                    if d == 1 { label } else { "" },
                    e.residents[i] / e.residents[mid + 1],
                    v.land_ratio(floor)
                );
            }
        }
    }
    Ok(())
}
