//! A standing queue released at a line on the game's micro IDM set, against what meso's line
//! lets out of the same queue. The queue stands s0 apart with its head's front at the line and
//! moves off together, stepped as micro steps; its head moves off by the set's free-start a, as
//! the game's do, or with SETA by the set's a. Meso passes the curve's capacity from the
//! green's start, less the game's head lag while the head is slower. For a car at each of
//! several places in the queue it prints when it crosses, the headway behind the car ahead, and
//! how many cars ahead of meso micro is by then, the head counted as it moves off. A probe;
//! output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example release-probe -- [cars]

use game::{MesoDefaults, MicroDefaults, MICRO_STEP};
use sim_core::meso::released_queue;

fn main() -> Result<(), String> {
    let cars: usize = std::env::args().nth(1).map_or(Ok(400), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let (micro_d, meso_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?);
    let (set, p) = (&micro_d.idm.0, micro_d.idm.1);
    let slow = std::env::var("SETA").is_err();
    let head_a = match micro_d.free_start {
        Some((a, _)) if slow => a,
        _ => p.a,
    };
    let q = meso_d.flow_density.1.capacity();
    let lag = |t: f64| if slow { meso_d.head_lag.as_ref().map_or(0.0, |(_, h)| h.at(t)) } else { 0.0 };
    let crossed = released_queue(&p, head_a, cars, MICRO_STEP);
    println!(
        "IDM set {set}, head on a {head_a} m/s², the rest on {} m/s²; meso's capacity {:.3} veh/s, one every {:.3} s",
        p.a,
        q,
        1.0 / q
    );
    println!("{:>5} {:>9} {:>8} {:>10} {:>12}", "car", "crosses", "headway", "meso by", "micro ahead");
    for i in [1, 2, 3, 4, 5, 10, 15, 20, 30, 40, 80, 160, 300, 399].into_iter().filter(|&i| i < cars) {
        let t = crossed[i];
        let meso = q * (t - lag(t)).max(0.0);
        println!("{:>5} {:>8.2}s {:>7.3}s {:>10.2} {:>12.2}", i + 1, t, t - crossed[i - 1], meso, (i + 1) as f64 - meso);
    }
    Ok(())
}
