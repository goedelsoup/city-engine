//! Runs the starter city on the lens, the whole city in view, and on meso alone, from its
//! busiest hour, and sets what each signalled movement costs a vehicle on each tier against what
//! the assignment charges it. Over minutes 10 to 40, for each movement out of a link: on micro,
//! each vehicle's time on the link before it, from entering it to entering the next, less the
//! link's free-flow time at meso's curve, and whether it stood (below 1 m/s) on the link; on
//! meso, the vehicle-seconds in the link's cells bound for the movement over the vehicles it
//! sent, less the same free-flow time. The assignment's charge is the arc's wait (a lone driver
//! arriving at random waiting at red, and any wait for a gap) and what BPR adds at the arc's
//! flow. Beside each, the share of the cycle the movement is open: a lone driver arriving at
//! random goes without stopping that share of the time. SEED, if set, draws the lens's routes
//! from another seed than the game's. A probe; output is evidence about the engine, never about
//! cities.
//!
//!     cargo run --release -p game --example red-probe

use std::collections::HashMap;

use game::{busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity};
use sim_core::assign;
use sim_core::network::LinkId;

/// What one movement cost the vehicles that took it on micro: crossings, seconds of delay summed,
/// and crossings that never stood.
#[derive(Default, Clone, Copy)]
struct Crossed {
    n: f64,
    delay: f64,
    unstopped: f64,
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let mut game = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    game.set_speed(game::LENS_MAX_SPEED);
    let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
    let bpr = macro_d.bpr.1;
    let flows = game.assignment().0.flows.clone();
    let arcs = assign::arcs_at(game.lens().meso(), &flows);
    let gm = game.lens().micro().graph().clone();
    let free_time: Vec<f64> = (0..gm.link_count()).map(|l| arcs.iter().find(|a| a.link.0 == l).unwrap().free_time).collect();
    // Each arc's movement index on meso, by (link, link it goes on to).
    let index: HashMap<(usize, usize), usize> = arcs.iter().enumerate().filter_map(|(i, a)| a.to.map(|to| ((a.link.0, to.0), i))).collect();
    let (warm, end) = (600.0, 2400.0);
    let mut on_micro = vec![Crossed::default(); arcs.len()];
    // Each micro vehicle's link, when it entered it, and whether it has stood on it.
    let mut where_: HashMap<u64, (usize, f64, bool)> = HashMap::new();
    // Meso's vehicle-seconds bound for each movement, and the vehicles it sent.
    let mut meso_vs = vec![0.0; arcs.len()];
    let mut meso_sent = vec![0.0; arcs.len()];
    let sent = |meso: &sim_core::meso::MesoSim, link: usize, m: usize| meso.log().movement_sent[link].get(m).copied().unwrap_or(0.0);
    let position = |meso: &sim_core::meso::MesoSim, link: usize, to: usize| meso.movements(LinkId(link)).iter().position(|m| m.to.0 == to);
    while game.lens().time() + 1e-9 < end {
        game.frame(1.0 / 60.0);
        let now = game.lens().time();
        let micro = game.lens().micro();
        let mut seen = HashMap::with_capacity(where_.len());
        for v in micro.vehicles() {
            let link = gm.lane(v.lane).link.0;
            let entry = match where_.get(&v.id) {
                Some(&(was, at, stood)) if was == link => (was, at, stood || v.v < 1.0),
                Some(&(was, at, stood)) => {
                    if at >= warm && now <= end {
                        if let Some(&i) = index.get(&(was, link)) {
                            let c = &mut on_micro[i];
                            c.n += 1.0;
                            c.delay += now - at - free_time[was];
                            c.unstopped += if stood { 0.0 } else { 1.0 };
                        }
                    }
                    (link, now, v.v < 1.0)
                }
                None => (link, now, v.v < 1.0),
            };
            seen.insert(v.id, entry);
        }
        where_ = seen;
        while meso.time() + 1e-9 < now {
            let t = meso.time();
            let was: Vec<f64> = arcs
                .iter()
                .map(|a| a.to.and_then(|to| position(&meso, a.link.0, to.0)).map_or(0.0, |m| sent(&meso, a.link.0, m)))
                .collect();
            meso.step();
            if t < warm {
                continue;
            }
            for (i, a) in arcs.iter().enumerate() {
                let Some(m) = a.to.and_then(|to| position(&meso, a.link.0, to.0)) else {
                    continue;
                };
                meso_sent[i] += sent(&meso, a.link.0, m) - was[i];
                meso_vs[i] += meso.movement_vehicles(a.link)[m] * meso.dt();
            }
        }
    }
    let lens_meso = game.lens().meso();
    println!("movement      | open  flow | charged: red+gap  BPR | micro: n  delay  unstopped | meso: n  delay");
    // Totals by kind: [gives way, signalled, no line], each charged, micro and meso delay summed
    // over micro's crossings, and micro's and meso's crossings.
    let mut kinds = [[0.0f64; 6]; 3];
    for (i, a) in arcs.iter().enumerate() {
        let Some(to) = a.to else {
            continue;
        };
        let m = lens_meso.movements(a.link).iter().find(|m| m.to == to).unwrap();
        let open = lens_meso.open_share(m);
        let charged = a.time(bpr, flows[i]) - a.free_time;
        let c = on_micro[i];
        let meso_delay = if meso_sent[i] > 0.0 { meso_vs[i] / meso_sent[i] - a.free_time } else { f64::NAN };
        let kind = if m.yields.is_some() {
            0
        } else if m.signal.is_some() {
            1
        } else {
            2
        };
        if c.n > 0.0 {
            println!(
                "{:>4} -> {:>4} | {open:.2} {:>5.0} | {:>6.1} {:>5.1} | {:>5.0} {:>6.1} {:>5.2} | {:>5.0} {:>6.1}",
                a.link.0,
                to.0,
                flows[i] * 3600.0,
                a.wait,
                charged - a.wait,
                c.n,
                c.delay / c.n,
                c.unstopped / c.n,
                meso_sent[i],
                meso_delay
            );
            let k = &mut kinds[kind];
            k[0] += charged * c.n;
            k[1] += c.delay;
            k[2] += if meso_delay.is_finite() { meso_delay * c.n } else { 0.0 };
            k[3] += c.n;
            k[4] += meso_sent[i];
            k[5] += open * c.n;
        }
    }
    for (name, k) in ["gives way", "signalled", "no line"].iter().zip(&kinds) {
        if k[3] > 0.0 {
            println!(
                "{name}: {:.0} micro crossings, {:.0} meso; per micro crossing, charged {:.1} s, micro {:.1}, meso {:.1}; open {:.2} of the cycle on the mean",
                k[3],
                k[4],
                k[0] / k[3],
                k[1] / k[3],
                k[2] / k[3],
                k[5] / k[3]
            );
        }
    }
    let (n, unstopped): (f64, f64) = on_micro.iter().fold((0.0, 0.0), |(n, u), c| (n + c.n, u + c.unstopped));
    println!("micro: {:.3} of crossings never stood", unstopped / n);
    Ok(())
}
