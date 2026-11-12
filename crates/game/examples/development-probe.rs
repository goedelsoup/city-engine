//! Rounds of development (`game::DevelopmentDefaults::develop`) on the starter city until no
//! block's new floor pays for its land, as the viewer's B key runs them one at a time. Each
//! round prices the blocks under the quantitative city, grows each use on a block where new
//! floor of its kind leaves something for land under the pro forma, and solves again. The
//! probe prints, round by round, which blocks grew, the city's dwellings and commercial floor
//! and the vehicles its ends send in the busiest hour, and at the end each block's floor,
//! prices and residuals beside those it started with. It then runs development to its end again
//! with the value over cost of new floor at the city's mean, which the corpus holds open, set
//! otherwise, and prints how far each city grew, and again with a permit
//! (`game::Permit`) letting no block hold more than the most any block holds at the start, a
//! trial the level does not set. The city's streets stay as they are.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example development-probe

use game::{busiest_hour, end_rates, DevelopmentDefaults, MacroDefaults, Permit, StarterCity};
use sim_core::proforma::ProForma;

const ROUNDS: usize = 100;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let d = DevelopmentDefaults::load(&root)?;
    let macro_ = MacroDefaults::load(&root)?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let start = city.clone();
    println!(
        "a round of {} yr, elasticity {} a round, workers {:+.4} a round; break-even at {:.4} times the mean",
        d.round / (365.25 * 86400.0),
        d.elasticity,
        d.growth,
        d.pro_forma.break_even()
    );
    let sizes = |c: &StarterCity| {
        let homes: f64 = c.demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        let work: f64 = c.demand.blocks.iter().map(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0)).sum();
        let hour = busiest_hour(c, &macro_);
        (homes, work, end_rates(c, &macro_, hour).iter().sum::<f64>() * 3600.0, hour)
    };
    println!("round  dwellings  commercial m²  veh/h in the busiest hour  grew (column, row: L living, W work)");
    let show = |round: usize, c: &StarterCity, grew: &str| {
        let (homes, work, vph, hour) = sizes(c);
        println!("{round:5} {homes:10.0} {work:14.0} {vph:10.0} at {hour:02}:00  {grew}");
    };
    show(0, &city, "");
    let mut rounds = 0;
    for round in 1..=ROUNDS {
        let (demand, grown) = d.develop(&city)?;
        if grown.is_empty() {
            break;
        }
        city.demand = demand;
        rounds = round;
        let grew: Vec<String> = grown
            .iter()
            .map(|g| format!("({}, {}{}{})", g.column, g.row, if g.living { " L" } else { "" }, if g.work { " W" } else { "" }))
            .collect();
        show(round, &city, &grew.join(" "));
    }
    if rounds == ROUNDS {
        println!("{ROUNDS} rounds grew the city, still growing");
    } else {
        println!("{rounds} rounds grew the city; the round after grew nothing");
    }
    println!("  block   floor before  after  price before  after  residual  commercial before  after  price before  after  residual");
    let (before, after) = (d.values(&start)?, d.values(&city)?);
    let floor = |c: &StarterCity, col, row| -> (f64, f64) {
        c.demand.blocks.iter().filter(|b| (b.column, b.row) == (col, row)).fold((0.0, 0.0), |(h, w), b| {
            (h + b.dwellings.unwrap_or(0.0), w + b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0))
        })
    };
    let opt = |x: Option<f64>| x.map_or("-".into(), |x| format!("{x:.4}"));
    for (a, b) in before.iter().zip(&after) {
        let ((h0, w0), (h1, w1)) = (floor(&start, a.column, a.row), floor(&city, a.column, a.row));
        let (homes, work) = b.residuals(&d.pro_forma);
        println!(
            "  ({}, {}) {h0:13.0} {h1:6.0} {:>12} {:>6} {:>9} {w0:18.0} {w1:6.0} {:>12} {:>6} {:>9}",
            a.column,
            a.row,
            opt(a.floor_price),
            opt(b.floor_price),
            opt(homes),
            opt(a.commercial_price),
            opt(b.commercial_price),
            opt(work)
        );
    }

    let most = start.demand.blocks.iter().fold((0.0_f64, 0.0_f64), |(h, w), b| {
        let (h1, w1) = floor(&start, b.column, b.row);
        (h.max(h1), w.max(w1))
    });
    let mut permitted = start.clone();
    permitted.demand.permit = Some(Permit { dwellings: Some(most.0), floor_area: Some(most.1) });
    for (title, start) in [("no permit", &start), ("a permit of the most a block holds", &permitted)] {
        println!("{title}");
        println!("value over cost  break-even  rounds  dwellings  commercial m²  veh/h in the busiest hour  mixed block's floor price");
        for k in [1.2, 1.3, 1.4, 1.5] {
            let v = DevelopmentDefaults { pro_forma: ProForma { value_over_cost: k, ..d.pro_forma }, ..d.clone() };
            let mut c = start.clone();
            let mut rounds = 0;
            while rounds < ROUNDS {
                let (demand, grown) = v.develop(&c)?;
                if grown.is_empty() {
                    break;
                }
                c.demand = demand;
                rounds += 1;
            }
            let (homes, work, vph, hour) = sizes(&c);
            let mixed = v.values(&c)?.into_iter().find(|b| (b.column, b.row) == (2, 3)).and_then(|b| b.floor_price);
            let rounds = if rounds == ROUNDS { format!("{ROUNDS}, still growing") } else { rounds.to_string() };
            println!(
                "{k:15} {:11.4} {rounds:>7} {homes:10.0} {work:14.0} {vph:10.0} at {hour:02}:00  {:>8}",
                v.pro_forma.break_even(),
                opt(mixed)
            );
        }
    }
    Ok(())
}
