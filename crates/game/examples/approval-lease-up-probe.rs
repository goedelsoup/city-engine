//! The stages urban-land-markets' pack exports around the pro forma's build period
//! (`binding::game_pro_forma_stages`), priced with it on the starter city
//! (`game::DevelopmentDefaults::stages`), which play prices none of. Approval, from application to
//! decision, comes before the build period with the land bought at application, so it delays
//! both the building and the sale; lease-up comes after it, the sale waiting while the floor
//! lets with no rent counted during letting, and as the pack's lease-up is apartments' it is
//! priced on floor for living only. For play, approval at either end of the pack's band, lease-up
//! to half and to nine-tenths let, and the longest of both, the probe prints break-even for
//! living and for work, what new floor would leave for each block's land, the blocks where it
//! pays, and how far a hundred rounds of development grow the city.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example approval-lease-up-probe

use game::{busiest_hour, end_rates, DevelopmentDefaults, MacroDefaults, StarterCity};
use sim_core::proforma::{ProForma, Stages};

const MONTH: f64 = 365.25 * 86400.0 / 12.0;
const ROUNDS: usize = 100;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
    let st = binding::game_pro_forma_stages(&ulm)?;
    for (node, span, tier) in &st.sources {
        println!("read {node} at {tier:?}: {span:?}");
    }
    let d = DevelopmentDefaults::load(&root)?;
    let macro_ = MacroDefaults::load(&root)?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let start = StarterCity::parse(&text)?;
    let p: ProForma = d.pro_forma;
    println!(
        "build period {:.1} mo at {:.4}/yr, costs at {} of it; break-even {:.4} as played",
        p.build_period / MONTH,
        p.finance_rate * 12.0 * MONTH,
        p.cost_timing,
        p.break_even()
    );
    let (lo, hi) = st.approval;
    let (half, nine) = (st.lease_up_to_half, st.lease_up_to_nine_tenths);
    let cases = [
        ("as played", Stages::default()),
        ("approval low", Stages { approval: lo, lease_up: 0.0 }),
        ("approval high", Stages { approval: hi, lease_up: 0.0 }),
        ("lease-up half", Stages { approval: 0.0, lease_up: half }),
        ("lease-up 9/10", Stages { approval: 0.0, lease_up: nine }),
        ("both longest", Stages { approval: hi, lease_up: nine }),
    ];
    let sizes = |c: &StarterCity| {
        let homes: f64 = c.demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        let work: f64 = c.demand.blocks.iter().map(|b| b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0)).sum();
        let hour = busiest_hour(c, &macro_);
        (homes, work, end_rates(c, &macro_, hour).iter().sum::<f64>() * 3600.0, hour)
    };
    let opt = |x: Option<f64>| x.map_or("-".into(), |x| format!("{x:+.4}"));
    let values = d.values(&start)?;
    println!("residuals at the starting city's prices, living then work, by case");
    print!("  block  ");
    for (name, _) in &cases {
        print!(" {name:>21}");
    }
    println!();
    for b in &values {
        print!("  ({}, {})", b.column, b.row);
        for (_, s) in &cases {
            let (h, w) = DevelopmentDefaults { stages: *s, ..d.clone() }.residuals(b);
            print!(" {:>10} {:>10}", opt(h), opt(w));
        }
        println!();
    }
    let (homes0, work0, vph0, _) = sizes(&start);
    println!("starting city: {homes0:.0} dwellings, {work0:.0} commercial m², {vph0:.0} veh/h in the busiest hour");
    println!(
        "{:>14} {:>9} {:>9} {:>8} {:>8} {:>8} {:>10} {:>14} {:>10}",
        "case", "approval", "lease-up", "be live", "be work", "paying", "rounds", "dwellings", "commercial m²"
    );
    for (name, s) in &cases {
        let v = DevelopmentDefaults { stages: *s, ..d.clone() };
        let living = ProForma { levy: v.levy, ..p }.break_even_staged(*s);
        let work = p.break_even_staged(Stages { lease_up: 0.0, ..*s });
        let paying = values
            .iter()
            .map(|b| v.residuals(b))
            .fold((0, 0), |(h, w), (rh, rw)| (h + usize::from(rh.is_some_and(|r| r > 0.0)), w + usize::from(rw.is_some_and(|r| r > 0.0))));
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
        let (homes, work_floor, vph, hour) = sizes(&c);
        let rounds = if rounds == ROUNDS { format!("{ROUNDS}+") } else { rounds.to_string() };
        println!(
            "{name:>14} {:>6.1} mo {:>6.1} mo {living:8.4} {work:8.4} {:>3}L {:>2}W {rounds:>10} {homes:>9.0} ({:+.2}%) {work_floor:>9.0} ({:+.2}%)  {vph:.0} veh/h at {hour:02}:00",
            s.approval / MONTH,
            s.lease_up / MONTH,
            paying.0,
            paying.1,
            100.0 * (homes / homes0 - 1.0),
            100.0 * (work_floor / work0 - 1.0),
        );
    }
    Ok(())
}
