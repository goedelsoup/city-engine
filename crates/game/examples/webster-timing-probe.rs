//! The starter city's signals timed by Webster's rule against the level's plan: the flows the
//! assignment routes under the level's plan in the hour whose critical flow ratios sum highest,
//! each phase's its busiest approach's at any junction, give a cycle and its split (`game::webster_design_plan`), with each phase's
//! lost time and each lane's saturation flow the engine's own reckoning. It prints the ratios,
//! the lost time and the plan beside the level's, then routes that hour and the busiest hour,
//! the one in which the gates send in the most, again under each
//! plan and prints the mean trip time, the mean of a trip's waits at red, the busiest signalled
//! movement's flow over its capacity and the lost time the plan's own greens give, and whether
//! the level's crossings fit; then the plan Webster's rule would give from each hour's flows. Nothing
//! in the loop runs the plan. The trips are spread by the game's gravity model settled once under
//! the level's plan (`game::settled`), and keep that spread under each plan. Beside the engine's lost time and a lane's capacity on the meso
//! curve it prints traffic-design's site inputs for them, the FHWA manual's lost time a phase
//! and start-up lost time and HCM 2000's base saturation flow, labelled as the corpus's; the
//! plan does not take them, and nothing is fitted to them.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example webster-timing-probe

use game::{
    busiest_hour, city_trips, lost_per_phase, meso_city, route, webster_design_plan, webster_plan, MacroDefaults, MesoDefaults,
    PedestrianDefaults, SignalDefaults, StarterCity,
};
use sim_core::assign;

/// The mean trip time, s, the mean of a trip's waits at red, s, and the largest flow over
/// capacity of any signalled movement, routing `hour` in `city`; and each phase's lost time.
fn evaluate(city: &StarterCity, meso: &MesoDefaults, macro_: &MacroDefaults, hour: usize) -> Result<(f64, f64, f64, f64), String> {
    let sim = meso_city(city, meso, macro_, hour);
    let trips = city_trips(city, macro_, hour);
    let (a, _) = route(&sim, &trips, macro_.bpr.1);
    let arcs = assign::arcs_at(&sim, &a.flows);
    let n: f64 = trips.iter().map(|t| t.rate).sum();
    let time: f64 = arcs.iter().zip(&a.flows).map(|(arc, &f)| f * arc.time(macro_.bpr.1, f)).sum();
    let wait: f64 = arcs.iter().zip(&a.flows).map(|(arc, &f)| f * arc.wait).sum();
    let x = arcs.iter().zip(&a.flows).filter(|(arc, _)| arc.wait > 0.0).map(|(arc, &f)| f / arc.capacity).fold(0.0, f64::max);
    Ok((time / n, wait / n, x, lost_per_phase(city, &sim)?))
}

fn print_plan(name: &str, s: &game::city::Signals) {
    let ns = s.cycle - 2.0 * s.left_arrow - s.east_west_green - 4.0 * (s.amber + s.all_red);
    println!(
        "{name:8} cycle {:5.1} s: arrows {:4.1} s, east–west {:4.1} s, north–south {:4.1} s, each then {} s amber and {} s all-red",
        s.cycle, s.left_arrow, s.east_west_green, ns, s.amber, s.all_red
    );
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let (meso_d, macro_d, sig, ped) =
        (MesoDefaults::load(&root)?, MacroDefaults::load(&root)?, SignalDefaults::load(&root)?, PedestrianDefaults::load(&root)?);
    let city = game::settled(&StarterCity::parse(&text)?, &meso_d, &macro_d);
    let w = sig.webster;
    let plan = webster_design_plan(&city, &meso_d, &macro_d, &w)?;
    let hour = plan.hour;
    let y: f64 = plan.flow_ratios.iter().sum();
    println!(
        "{}: C = ({} L + {} s)/(1 − Y); critical hour {hour}:00, busiest approaches at junctions {:?}",
        sig.set,
        w.lost_time_coefficient,
        w.constant,
        plan.junctions.map(|j| j.0)
    );
    println!(
        "flow ratios: arrows {:.3} each, east–west {:.3}, north–south {:.3}; Y {y:.3}; lost {:.2} s a phase, L {:.1} s",
        plan.flow_ratios[0],
        plan.flow_ratios[1],
        plan.flow_ratios[3],
        plan.lost,
        4.0 * plan.lost
    );
    let td = pack::load(&root.join("packs/traffic-design.json")).map_err(|e| e.to_string())?;
    let (lost, start_up, saturation) = binding::signal_site_inputs(&td)?;
    let capacity = meso_city(&city, &meso_d, &macro_d, hour).flow_density().capacity();
    println!(
        "traffic-design's, not the plan's: lost {lost} s a phase and start-up lost {start_up} s (the FHWA manual's), against \
         the engine's {:.2} s; base saturation flow {:.0} a lane an hour (HCM 2000's), against the meso curve's {:.0}",
        plan.lost,
        saturation * 3600.0,
        capacity * 3600.0
    );
    print_plan("level", &city.signals);
    print_plan("Webster", &plan.signals);
    let webster_city = StarterCity { signals: plan.signals.clone(), ..city.clone() };
    for name in ["level", "Webster"] {
        let c = if name == "level" { &city } else { &webster_city };
        match ped.check(c) {
            Ok(()) => println!("{name:8} crossings fit"),
            Err(e) => println!("{name:8} crossings refused: {e}"),
        }
    }
    println!("routing under each: mean trip s, mean wait at red s, busiest signalled v/c, lost s a phase");
    for h in [hour, busiest_hour(&city, &macro_d)] {
        for (name, c) in [("level", &city), ("Webster", &webster_city)] {
            let (t, r, x, l) = evaluate(c, &meso_d, &macro_d, h)?;
            println!("{h:2}:00 {name:8} {t:6.1}   {r:5.1}   {x:5.3}   {l:5.2}");
        }
    }
    println!("hour   Y      cycle s  arrows  east–west  north–south");
    for h in 0..24 {
        match webster_plan(&city, &meso_d, &macro_d, &w, h) {
            Ok(p) => {
                let s = &p.signals;
                let ns = s.cycle - 2.0 * s.left_arrow - s.east_west_green - 4.0 * (s.amber + s.all_red);
                println!(
                    "{h:2}:00  {:.3}  {:6.1}  {:6.1}  {:9.1}  {:11.1}",
                    p.flow_ratios.iter().sum::<f64>(),
                    s.cycle,
                    s.left_arrow,
                    s.east_west_green,
                    ns
                );
            }
            Err(e) => println!("{h:2}:00  {e}"),
        }
    }
    Ok(())
}
