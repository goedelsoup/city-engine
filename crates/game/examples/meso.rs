//! Loads the starter city on both tiers, micro and meso, from empty, and prints them side by
//! side each game minute.
//!
//!     cargo run --release -p game --example meso -- [minutes]
//!
//! Micro counts vehicles; meso counts them as flow, so its counts are fractional. Time in the
//! city is vehicle-seconds over the vehicles that entered (Little's law), which is fair once
//! the city has filled. Output is evidence about the engine, never about cities.

use game::{meso_city, MesoDefaults, MicroDefaults, StarterCity, MICRO_STEP};
use sim_core::micro::MicroSim;

fn main() -> Result<(), String> {
    let minutes: f64 = match std::env::args().nth(1) {
        Some(a) => a.parse().map_err(|_| format!("not a number: {a}"))?,
        None => 10.0,
    };
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let city = StarterCity::parse(&text)?;
    let (micro_d, meso_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?);
    let fd = &meso_d.flow_density.1;
    println!(
        "meso curve: the equilibrium of IDM set {} (gameplay default): {:.0} vehicles an hour a lane at {:.1} a km, jam at {:.1} a km",
        meso_d.flow_density.0,
        fd.capacity() * 3600.0,
        fd.critical() * 1000.0,
        fd.jam() * 1000.0
    );
    let mut micro = city.build(|g| MicroSim::new(g, micro_d.idm.1, MICRO_STEP, micro_d.stop.1));
    micro.set_lane_changes(micro_d.mobil.1);
    let mut meso = meso_city(&city, &meso_d);
    let mut micro_vs = 0.0;
    println!("minute | in the city, micro meso | entered, micro meso | left, micro meso | waiting, micro meso");
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while micro.time() + 1e-9 < t {
            micro.step();
            micro_vs += micro.vehicles().len() as f64 * MICRO_STEP;
        }
        meso.run_until(t);
        let (a, b) = (micro.log(), meso.log());
        println!(
            "{minute:>6} | {:>16} {:>6.1} | {:>14} {:>6.1} | {:>11} {:>6.1} | {:>14} {:>6.1}",
            micro.vehicles().len(),
            meso.vehicles(),
            a.inserted,
            b.entered,
            a.exited,
            b.exited,
            micro.waiting(),
            meso.waiting()
        );
    }
    println!(
        "time in the city: micro {:.1} s, meso {:.1} s a vehicle; meso's densest cell {:.0}% of jam",
        micro_vs / micro.log().inserted as f64,
        meso.log().vehicle_seconds / meso.log().entered,
        100.0 * meso.log().peak_occupancy
    );
    Ok(())
}
