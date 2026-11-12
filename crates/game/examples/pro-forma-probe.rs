//! The residual land value pro forma (`game::ProFormaDefaults`) on the starter city's nine
//! blocks, at the prices the quantitative city gives them (`game::block_values`), as the viewer
//! shows them. For each block the probe prints what a unit of new floor for living and for work
//! would leave for its land, as a share of what building it costs, and the price against the
//! city's mean at which it leaves nothing. It then sweeps the mean floor's value over cost, the
//! finance rate and the build period, the gameplay defaults the corpus holds open, and counts
//! the blocks where new floor pays. Nothing in the loop builds on the residual.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example pro-forma-probe

use game::{block_values, ArswDefaults, BlockTimes, BlockValue, ProFormaDefaults, StarterCity};
use sim_core::proforma::ProForma;

const YEAR: f64 = 365.25 * 86400.0;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let p = ProFormaDefaults::load(&root)?.0;
    let m = ArswDefaults::load(&root)?.0;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let city = StarterCity::parse(&text)?;
    let values = block_values(&city, &m, &BlockTimes::load(&root)?.times(&city)?)?;
    println!(
        "k {}, profit {}, fees {}, finance {:.3}/yr, build {} yr, costs at {} of it; break-even at {:.4} times the mean",
        p.value_over_cost,
        p.profit,
        p.fees,
        p.finance_rate * YEAR,
        p.build_period / YEAR,
        p.cost_timing,
        p.break_even()
    );
    println!("  block   floor price  residual  commercial price  residual");
    let opt = |x: Option<f64>| x.map_or("-".into(), |x| format!("{x:+.4}"));
    for b in &values {
        let (homes, work) = b.residuals(&p);
        let price = |x: Option<f64>| x.map_or("-".into(), |x| format!("{x:.4}"));
        println!(
            "  ({}, {}) {:>12} {:>9} {:>17} {:>9}",
            b.column,
            b.row,
            price(b.floor_price),
            opt(homes),
            price(b.commercial_price),
            opt(work)
        );
    }

    let sweep = |label: &str, cases: Vec<(String, ProForma)>| {
        println!("{label}: break-even, and the blocks where new floor for living and for work pays");
        for (name, q) in cases {
            let ((homes, of_homes), (work, of_work)) = paying(&values, &q);
            println!("  {name:>10} {:8.4} {homes:>2} of {of_homes} {work:>2} of {of_work}", q.break_even());
        }
    };
    sweep("k", [1.0, 1.1, 1.2, 1.3, 1.5, 2.0].map(|k| (format!("{k}"), ProForma { value_over_cost: k, ..p })).to_vec());
    sweep("finance", [0.0, 0.03, 0.06, 0.1].map(|r| (format!("{r}/yr"), ProForma { finance_rate: r / YEAR, ..p })).to_vec());
    sweep("build", [1.0, 2.0, 4.0].map(|t| (format!("{t} yr"), ProForma { build_period: t * YEAR, ..p })).to_vec());
    Ok(())
}

/// How many blocks' new floor for living, and for work, leaves something for land under `q`,
/// each of how many have such floor.
fn paying(values: &[BlockValue], q: &ProForma) -> ((usize, usize), (usize, usize)) {
    let count = |had: Vec<f64>| (had.iter().filter(|&&r| r > 0.0).count(), had.len());
    let (homes, work): (Vec<_>, Vec<_>) = values.iter().map(|b| b.residuals(q)).unzip();
    (count(homes.into_iter().flatten().collect()), count(work.into_iter().flatten().collect()))
}
