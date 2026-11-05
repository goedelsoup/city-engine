//! Ahlfeldt, Redding, Sturm and Wolf's quantitative city (`game::ArswDefaults`) on the starter
//! city's four blocks and on a hypothetical row of them, as shares of workers and ratios of
//! prices, which are all the engine's closure gives in any unit of floor, land or workers.
//!
//! On the starter city each block's residential floor is its dwellings and its commercial floor
//! its offices' floor area and its shopping centre's leasable area, each block's land is the
//! same, and its fundamentals are one. A worker walks between blocks at the mean of the desired
//! speeds the game's walkers draw, along the streets from block centre to block centre, a
//! junction's spacing a block, and none within a block. The probe prints where workers live and
//! work, the commutes and the prices under the six Berlin estimates and with either spillover,
//! or both, set to none.
//!
//! On the row, nine blocks a junction's spacing apart hold homes of equal floor, but for the
//! middle one, which holds offices. The probe prints how residents and floor and land prices
//! fall off with distance from the offices at walking times and at times k times as long, with
//! and without residential spillovers, beside the gradient the model gives with none. Nothing in
//! the loop runs the model.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example arsw-probe

use game::{ArswDefaults, PedestrianDefaults, StarterCity};
use sim_core::arsw::{equilibrium, Arsw, Block};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let m = ArswDefaults::load(&root)?.0;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let city = StarterCity::parse(&text)?;
    let walk = PedestrianDefaults::load(&root)?.desired_speed.mean;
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
    let variants = [
        ("estimates", m),
        ("λ = 0", Arsw { lambda: 0.0, ..m }),
        ("η = 0", Arsw { eta: 0.0, ..m }),
        ("λ = η = 0", Arsw { lambda: 0.0, eta: 0.0, ..m }),
    ];

    let cells: Vec<(usize, usize)> = (1..city.grid.rows).flat_map(|r| (1..city.grid.columns).map(move |c| (c, r))).collect();
    let name = |&(c, r): &(usize, usize)| format!("{}{}", ["S", "N"][r - 1], ["W", "E"][c - 1]);
    let blocks: Vec<Block> = cells
        .iter()
        .map(|&(c, r)| {
            let on = city.demand.blocks.iter().filter(|b| (b.column, b.row) == (c, r));
            let (mut residential_floor, mut commercial_floor) = (0.0, 0.0);
            for b in on {
                residential_floor += b.dwellings.unwrap_or(0.0);
                commercial_floor += b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0);
            }
            Block { residential_floor, commercial_floor, land: 1.0, productivity: 1.0, amenity: 1.0 }
        })
        .collect();
    let times: Vec<Vec<f64>> =
        cells.iter().map(|a| cells.iter().map(|b| (a.0.abs_diff(b.0) + a.1.abs_diff(b.1)) as f64 * step).collect()).collect();
    println!("the starter city's blocks: dwellings and commercial m²");
    for (cell, b) in cells.iter().zip(&blocks) {
        println!("  {} {:>6} {:>8}", name(cell), b.residential_floor, b.commercial_floor);
    }
    for (label, v) in &variants {
        let e = equilibrium(v, &blocks, &times)?;
        println!("{label}: {} iterations", e.iterations);
        println!("  block residents  workers  wage/SE  floor price/SW  commercial price/SE  land/SW");
        let (se, sw) = (cells.iter().position(|&c| c == (2, 1)).unwrap(), cells.iter().position(|&c| c == (1, 1)).unwrap());
        for (i, cell) in cells.iter().enumerate() {
            let ratio = |x: &[f64], to: usize| if x[i] > 0.0 { format!("{:.4}", x[i] / x[to]) } else { "-".into() };
            let land =
                if e.floor_price[i] > 0.0 { format!("{:.4}", v.land_ratio(e.floor_price[i] / e.floor_price[sw])) } else { "-".into() };
            println!(
                "  {:>5} {:9.4} {:8.4} {:>8} {:>15} {:>20} {:>8}",
                name(cell),
                e.residents[i],
                e.workers[i],
                ratio(&e.wage, se),
                ratio(&e.floor_price, sw),
                ratio(&e.commercial_price, se),
                land
            );
        }
        let mut commutes = Vec::new();
        for (i, a) in cells.iter().enumerate() {
            for (j, b) in cells.iter().enumerate().filter(|&(j, _)| e.commutes[i][j] > 0.0) {
                commutes.push(format!("{}→{} {:.4}", name(a), name(b), e.commutes[i][j]));
            }
        }
        println!("  commutes: {}", commutes.join(", "));
    }

    let n = 9;
    let mid = n / 2;
    let row: Vec<Block> = (0..n)
        .map(|i| {
            let (residential_floor, commercial_floor) = if i == mid { (0.0, 1.0) } else { (1.0, 0.0) };
            Block { residential_floor, commercial_floor, land: 1.0, productivity: 1.0, amenity: 1.0 }
        })
        .collect();
    println!("a row of {n} blocks, offices in the middle: by blocks from the offices, against the next block");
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
