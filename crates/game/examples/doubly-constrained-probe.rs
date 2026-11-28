//! The game's gravity model in the form travel-demand's NCHRP 365 node gives it, beside the form
//! play runs. Play spreads each end's trips by NCHRP 365's Equation 4-1, which holds what each
//! end sends, so an end nearer the rest draws more than it sends; the report then balances the
//! table to what each end attracts, by the Fratar method, the doubly constrained form
//! (`binding::TripDistribution::doubly`, `sim_core::trips::balance`). The probe settles the
//! starter city both ways, the trips' times fed back from assignment (`game::settled_in`), and
//! for each prints the passes the feedback made, how far the busiest hour's table balanced, each
//! end's trips sent and drawn, the mean drive of the trips between blocks, and the busiest
//! hour's vehicle-hours and vehicle-kilometres assigned, the trips unsplit by mode.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example doubly-constrained-probe

use game::{
    busiest_hour, city_trips, end_rates, meso_city, route, settled_in, DevelopmentDefaults, MacroDefaults, MesoDefaults, Place,
    StarterCity, BALANCING_PASSES,
};
use sim_core::assign;

const ROUNDS: usize = 100;

struct Reading {
    passes: usize,
    sent: Vec<f64>,
    drawn: Vec<f64>,
    mean_drive: f64,
    to_gates: f64,
    veh_h: f64,
    veh_km: f64,
    gap: f64,
}

fn read(start: &StarterCity, meso_: &MesoDefaults, macro_: &MacroDefaults) -> (StarterCity, Reading) {
    let (city, passes) = settled_in(start, meso_, macro_);
    let hour = busiest_hour(&city, macro_);
    let ends = city.ends();
    let trips = city_trips(&city, macro_, hour);
    let at =
        |l, on: bool| ends.iter().position(|e| if on { e.on.contains(&l) } else { e.off.contains(&l) }).expect("a trip's link is an end's");
    let sent: Vec<f64> = end_rates(&city, macro_, hour).iter().map(|r| r * 3600.0).collect();
    let mut drawn = vec![0.0; ends.len()];
    let (mut timed, mut weighed, mut to_gates) = (0.0, 0.0, 0.0);
    let d = city.deterrence.as_ref().expect("settled");
    for t in &trips {
        let (i, j) = (at(t.origin, true), at(t.destination, false));
        drawn[j] += t.rate * 3600.0;
        match (ends[i].place, ends[j].place) {
            (Place::Block(a, b, _), Place::Block(c, e, _)) => {
                if let Some(s) = d.time((a, b), (c, e)) {
                    timed += t.rate;
                    weighed += t.rate * s;
                }
            }
            (_, Place::Gate(_)) => to_gates += t.rate * 3600.0,
            _ => {}
        }
    }
    let meso = meso_city(&city, meso_, macro_, hour);
    let bpr = macro_.bpr.1;
    let (a, _) = route(&meso, &trips, bpr);
    let arcs = assign::arcs_at(&meso, &a.flows);
    let veh_h: f64 = arcs.iter().zip(&a.flows).map(|(arc, &v)| v * arc.time(bpr, v)).sum();
    let length = |l: sim_core::network::LinkId| meso.graph().link(l).length;
    let veh_km: f64 = arcs.iter().zip(&a.flows).map(|(arc, &v)| v * 3600.0 * length(arc.link) / 1000.0).sum();
    let reading = Reading { passes, sent, drawn, mean_drive: weighed / timed / 60.0, to_gates, veh_h, veh_km, gap: a.relative_gap };
    (city, reading)
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let meso_ = MesoDefaults::load(&root)?;
    let singly = MacroDefaults::load(&root)?;
    let td = &singly.distribution;
    println!(
        "gravity model {} at b {} c {:.6}/s; feedback settled below {} of the trips; play's form {}",
        td.picked,
        td.b,
        td.c,
        td.settled,
        if td.doubly { "doubly constrained" } else { "singly constrained" }
    );
    let doubly = MacroDefaults { distribution: binding::TripDistribution { doubly: true, ..td.clone() }, ..singly.clone() };
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let start = StarterCity::parse(&text)?;
    compare("starting city", &start, &meso_, &singly, &doubly);
    let d = DevelopmentDefaults::load(&root)?;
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
    compare(&format!("after {rounds} rounds of development as played"), &grown, &meso_, &singly, &doubly);
    Ok(())
}

fn compare(label: &str, start: &StarterCity, meso_: &MesoDefaults, singly: &MacroDefaults, doubly: &MacroDefaults) {
    let td = &singly.distribution;
    println!("== {label}");
    let (city1, one) = read(start, meso_, singly);
    let (city2, two) = read(start, meso_, doubly);
    // How far the doubly constrained city's busiest hour balanced, read again as city_trips balances it.
    let hour = busiest_hour(&city2, doubly);
    let seed = city_trips(&city2, singly, hour);
    let ends = city2.ends();
    let rates = end_rates(&city2, doubly, hour);
    let destinations: Vec<_> =
        ends.iter().zip(&rates).flat_map(|(e, &r)| e.off.iter().zip(&e.share).map(move |(&l, &s)| (l, r * s))).collect();
    let (_, how) = sim_core::trips::balance(&seed, &destinations, td.settled, BALANCING_PASSES);
    println!(
        "busiest hour {:02}:00 both ways; Fratar balancing took {} of at most {BALANCING_PASSES} passes, misfit {:.2e} of an end link's draw",
        busiest_hour(&city1, singly),
        how.passes,
        how.misfit
    );
    println!("{:>12} {:>9} {:>12} {:>8} {:>12} {:>8}", "end", "sent/h", "singly drew", "of sent", "doubly drew", "of sent");
    for (k, e) in city1.ends().iter().enumerate() {
        let name = match e.place {
            Place::Block(c, r, game::Part::Whole) => format!("({c}, {r})"),
            Place::Block(c, r, p) => format!("({c}, {r}) {p:?}"),
            Place::Gate(g) => format!("{:?} {}", g.side, g.street),
        };
        let of = |d: f64, s: f64| if s > 0.0 { format!("{:.4}", d / s) } else { "-".into() };
        println!(
            "{name:>12} {:>9.1} {:>12.1} {:>8} {:>12.1} {:>8}",
            one.sent[k],
            one.drawn[k],
            of(one.drawn[k], one.sent[k]),
            two.drawn[k],
            of(two.drawn[k], two.sent[k])
        );
    }
    let spread = |r: &Reading| {
        r.drawn
            .iter()
            .zip(&r.sent)
            .filter(|(_, &s)| s > 0.0)
            .map(|(d, s)| d / s)
            .fold((f64::MAX, 0.0f64), |(lo, hi), x| (lo.min(x), hi.max(x)))
    };
    println!(
        "{:>8} {:>7} {:>18} {:>15} {:>12} {:>10} {:>10} {:>9}",
        "form", "passes", "drawn/sent range", "mean drive min", "to gates/h", "veh-h", "veh-km", "rel gap"
    );
    for (name, r) in [("singly", &one), ("doubly", &two)] {
        let (lo, hi) = spread(r);
        println!(
            "{name:>8} {:>7} {:>8.4}–{:<9.4} {:>15.3} {:>12.1} {:>10.1} {:>10.1} {:>9.1e}",
            r.passes, lo, hi, r.mean_drive, r.to_gates, r.veh_h, r.veh_km, r.gap
        );
    }
    println!(
        "doubly against singly: mean drive {:+.2}%, to the gates {:+.2}%, vehicle-hours {:+.2}%, vehicle-kilometres {:+.2}%",
        100.0 * (two.mean_drive / one.mean_drive - 1.0),
        100.0 * (two.to_gates / one.to_gates - 1.0),
        100.0 * (two.veh_h / one.veh_h - 1.0),
        100.0 * (two.veh_km / one.veh_km - 1.0)
    );
}
