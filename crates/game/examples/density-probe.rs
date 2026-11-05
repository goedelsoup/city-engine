//! Ciccone and Hall's density production function (`game::DensityDefaults`) on hypothetical
//! zones, as ratios of output per worker, which are all the relation gives in any unit of area.
//! The probe prints how output per worker rises as employment grows denser everywhere alike; as
//! more of a fixed workforce packs into one of four equal zones, the starter city's four blocks
//! between its junctions; and as the same cluster of employment is read in one zone covering a
//! region against zones fine enough to see it. Each runs under γ, which the game sums by, and,
//! as probes beside the default, under θ's estimate and two standard errors either side. Nothing
//! in the loop has employment.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example density-probe

use game::DensityDefaults;
use sim_core::density::{DensityProduction, Zone};

fn main() {
    let root = pack::repo_root().expect("repo root");
    let d = DensityDefaults::load(&root).expect("density defaults").0;
    let (theta, sd) = d.theta;
    println!("{}: γ {}, θ {} (se {}); the game sums by {}", d.set, d.gamma, theta, sd, d.production.elasticity);
    let under: [(String, f64); 4] = [
        ("γ".into(), d.production.elasticity),
        (format!("θ−2se {:.3}", theta - 2.0 * sd), theta - 2.0 * sd),
        ("θ".into(), theta),
        (format!("θ+2se {:.3}", theta + 2.0 * sd), theta + 2.0 * sd),
    ];
    let head = under.iter().map(|(n, _)| format!("{n:>13}")).collect::<String>();
    let row = |label: String, f: &dyn Fn(DensityProduction) -> f64| {
        let cells = under.iter().map(|&(_, e)| format!("{:13.4}", f(DensityProduction { elasticity: e }))).collect::<String>();
        println!("  {label:>8} {cells}");
    };

    println!("employment everywhere k times as dense: output per worker against k = 1");
    println!("  {:>8} {head}", "k");
    for k in [2.0, 4.0, 10.0, 100.0, 1000.0] {
        row(format!("{k}"), &|p| p.per_worker(&[Zone { employment: k, area: 1.0 }]) / p.per_worker(&[Zone { employment: 1.0, area: 1.0 }]));
    }

    // The starter city's four blocks between its junctions, each 120 m square.
    let block = 120.0 * 120.0;
    println!("a fixed workforce over four {block} m² zones, a share s in one and the rest even: against s = 0.25");
    println!("  {:>8} {head}", "s");
    let four = |s: f64| {
        let mut z = [Zone { employment: (1.0 - s) / 3.0, area: block }; 4];
        z[0].employment = s;
        z
    };
    for s in [0.25, 0.4, 0.55, 0.7, 0.85, 1.0] {
        row(format!("{s}"), &|p| p.per_worker(&four(s)) / p.per_worker(&four(0.25)));
    }

    println!("all of it on a share f of a region: read in zones that see the cluster, against one zone over the region");
    println!("  {:>8} {head}", "1/f");
    for m in [4.0, 16.0, 100.0, 1e3, 1e4, 1e5] {
        let fine = [Zone { employment: 1.0, area: block }, Zone { employment: 0.0, area: block * (m - 1.0) }];
        let coarse = [Zone { employment: 1.0, area: block * m }];
        row(format!("{m}"), &|p| p.per_worker(&fine) / p.per_worker(&coarse));
    }
}
