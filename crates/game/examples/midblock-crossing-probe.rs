//! What a walker would wait to cross the starter city's streets between its junctions, where no
//! signal stops traffic: each block given a crossing across the street's whole width, its
//! critical gap the HCM's, tc = L/Sp + ts, with the start-up time and walking speed of the
//! traffic-design set `midblock-crossing-gap-set` names, and the wait Adams' delay for that gap in the block's two-way flow as the
//! assignment routes it under the level's plan (`game::midblock_waits`). It prints each block at
//! the busiest hour beside the mean wait for WALK at a signalled crossing, (C − walk)²/2C for a
//! walker arriving at random, then the spread of waits over the day; and, as probes beside the
//! defaults, the same at the other set's walking speed and with a refuge halving the crossing,
//! each half waited out in one direction's flow. Nothing in the loop crosses so.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example midblock-crossing-probe

use game::{
    busiest_hour, midblock_waits, MacroDefaults, MesoDefaults, MidblockWait, PedestrianDefaults, PedestrianGapDefaults, StarterCity,
};

fn main() {
    let root = pack::repo_root().expect("repo root");
    let city = StarterCity::parse(&std::fs::read_to_string(root.join("starter-city.toml")).expect("level")).expect("starter city");
    let (meso, macro_) = (MesoDefaults::load(&root).expect("meso defaults"), MacroDefaults::load(&root).expect("macro defaults"));
    let p = PedestrianGapDefaults::load(&root).expect("pedestrian gap defaults");
    let walk = PedestrianDefaults::load(&root).expect("pedestrian defaults").walk;
    let c = city.signals.cycle;
    let at_signal = (c - walk).powi(2) / (2.0 * c);
    let hour = busiest_hour(&city, &macro_);
    let ws = midblock_waits(&city, &meso, &macro_, &p, hour);
    let w = ws[0];
    println!(
        "{}: tc = L/Sp + {} s; a crossing of {:.1} m at {} m/s needs a gap of {:.1} s; at a signal a walker waits {at_signal:.1} s for a {walk} s WALK in a {c} s cycle",
        p.set, p.gap.start_up, w.length, p.speed, w.critical_gap
    );
    // A refuge halves the crossing; each half is waited out in one direction's flow, taken here
    // as half the block's.
    let refuge = |m: &MidblockWait| 2.0 * p.gap.wait(m.length / 2.0, p.speed, m.flow / 2.0);
    let td = pack::load(&root.join("packs/traffic-design.json")).expect("traffic-design pack");
    let (other, other_speed) = td
        .models
        .iter()
        .find(|m| m.node == binding::PEDESTRIAN_GAP_NODE)
        .and_then(|m| m.parameter_sets.iter().find(|s| s.id != p.set))
        .and_then(|s| Some((s.id.clone(), s.get("walking_speed")?.value?)))
        .expect("a second critical gap set with a walking speed");
    println!("{hour}:00, each block: veh/h both ways, wait s (default | at {other}'s {other_speed} m/s | with a refuge)");
    for m in &ws {
        println!(
            "  links {:2} and {:2}  {:6.0}   {:9.1} | {:9.1} | {:7.1}",
            m.links[0].0,
            m.links[1].0,
            m.flow * 3600.0,
            m.wait,
            p.gap.wait(m.length, other_speed, m.flow),
            refuge(m)
        );
    }
    let quiet = |v: &[MidblockWait]| v.iter().filter(|m| m.wait < at_signal).count();
    println!("hour  blocks quicker than the signal (of {})   wait s: least  median  most", ws.len());
    for h in 0..24 {
        let v = midblock_waits(&city, &meso, &macro_, &p, h);
        let mut t: Vec<f64> = v.iter().map(|m| m.wait).collect();
        t.sort_by(f64::total_cmp);
        println!("{h:2}:00  {:3}                                    {:8.1} {:8.1} {:8.1}", quiet(&v), t[0], t[t.len() / 2], t[t.len() - 1]);
    }
}
