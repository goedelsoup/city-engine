//! How much the IDM ring's figures depend on the initial perturbation draw.
//!
//!     cargo run --release -p conformance --example ring-seeds -- <set> <cars> [offsets-file]
//!
//! Without an offsets file, sweeps SplitMix64 seeds 1–20. With one (one displacement per
//! line, metres), replays exactly those draws, e.g. another implementation's. DURATION=<s>
//! in the environment lengthens the run; the window stays the final 300 s.

use sim_core::idm::{run_ring, run_ring_from, IdmParams, RingConfig};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p = match args.get(1).map(String::as_str) {
        Some("table-i") => IdmParams { v0: 120.0 / 3.6, t: 1.6, a: 0.73, b: 1.67, delta: 4.0, s0: 2.0, s1: 0.0, length: 5.0 },
        Some("sugiyama-ring-refit") => IdmParams { v0: 50.0 / 3.6, t: 0.6, a: 1.5, b: 3.0, delta: 4.0, s0: 1.0, s1: 0.0, length: 5.0 },
        _ => panic!("usage: ring-seeds <table-i|sugiyama-ring-refit> <cars> [offsets-file]"),
    };
    let cars: usize = args.get(2).and_then(|s| s.parse().ok()).expect("cars");
    let mut c = RingConfig {
        ring_length: 230.0,
        cars,
        perturbation: 0.1,
        seed: 1,
        dt: 0.05,
        duration: std::env::var("DURATION").ok().and_then(|d| d.parse().ok()).unwrap_or(1200.0),
        window: 300.0,
        sample_interval: 0.5,
        stopped_below: 1.0 / 3.6,
    };
    let show = |label: String, r: sim_core::idm::RingResult| {
        let k = 3.6;
        println!(
            "{label:>10}  eq {:.2}  mean {:.2}  sd {:.2}  min {:.2}  max {:.2}  stopped {}  wave {:.2}  onset {:?}",
            r.equilibrium_speed * k,
            r.mean_speed * k,
            r.speed_sd * k,
            r.min_speed * k,
            r.max_speed * k,
            r.stopped_max,
            r.wave_speed * k,
            r.onset
        );
    };
    if let Some(path) = args.get(3) {
        let offsets: Vec<f64> = std::fs::read_to_string(path).unwrap().lines().map(|l| l.trim().parse().unwrap()).collect();
        show("replayed".into(), run_ring_from(&p, &c, &offsets));
    } else {
        for seed in 1..=20 {
            c.seed = seed;
            show(format!("seed {seed}"), run_ring(&p, &c));
        }
    }
}
