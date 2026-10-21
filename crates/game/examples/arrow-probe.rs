//! Runs the starter city on the lens, the whole city in view, and on meso alone, from its
//! busiest hour, and follows each left arrow cycle by cycle over minutes 10 to 40. On micro,
//! where each vehicle's route is drawn when it spawns: the vehicles arriving on the approach
//! bound for the arrow in each cycle, with their mean and variance, those that take it, by
//! count, and those on the approach bound for it when it turns green and when its amber ends.
//! On meso, where the turning shares split the flow: the vehicles of the arrow's movement at
//! those two moments. SEED, if set, draws the lens's routes from another seed than the game's.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example arrow-probe

use game::{meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, StarterCity};
use sim_core::micro::Route;
use sim_core::network::LinkId;
use std::collections::{BTreeMap, HashMap};

/// One arrow: the approach, its movement and the link that goes to, and when the arrow is
/// green and when its amber ends, in the cycle.
struct Arrow {
    link: usize,
    movement: usize,
    to: usize,
    cycle: f64,
    offset: f64,
    green_start: f64,
    amber_end: f64,
}

/// Each cycle's figures, from the arrow's green to the next: micro's arrivals and vehicles
/// served, and micro's and meso's vehicles for the arrow at its green and at its amber's end.
#[derive(Default, Clone)]
struct Cycle {
    arrived: f64,
    served: f64,
    at_green: (f64, f64),
    at_amber_end: (f64, f64),
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let profile = &macro_d.demand.1;
    let peak = (0..24).max_by(|&a, &b| profile.share(a).total_cmp(&profile.share(b))).unwrap();
    city.demand.starts_at = peak as f64;
    let mut game = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro_d, &meso_d, &macro_d, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro_d, &meso_d, &macro_d),
    };
    game.set_speed(game::LENS_MAX_SPEED);
    let mut meso = meso_city(&city, &meso_d, &macro_d);
    let gm = game.lens().micro().graph().clone();
    // A movement green for less than 15 s of the cycle is an arrow.
    let mut arrows = Vec::new();
    for l in 0..gm.link_count() {
        for (m, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if let Some(s) = mv.signal.filter(|s| (s.green_end - s.green_start).rem_euclid(s.cycle) < 15.0) {
                let (cycle, offset, green_start, amber_end) = (s.cycle, s.offset, s.green_start, s.green_end + s.amber);
                arrows.push(Arrow { link: l, movement: m, to: mv.to.0, cycle, offset, green_start, amber_end });
            }
        }
    }
    let (warm, end) = (600.0, 2400.0);
    // The link after `link` on a micro vehicle's route.
    let next = |route: &Route, link: usize| match route {
        Route::Path(p) => p.iter().map(|&x| gm.lane(x).link.0).skip_while(|&x| x != link).find(|&x| x != link),
        _ => None,
    };
    let mut on: HashMap<u64, usize> = HashMap::new();
    let mut current: Vec<Cycle> = vec![Cycle::default(); arrows.len()];
    let mut done: Vec<Vec<Cycle>> = arrows.iter().map(|_| Vec::new()).collect();
    while game.lens().time() + 1e-9 < end {
        let before = game.lens().time();
        game.frame(1.0 / 60.0);
        let now = game.lens().time();
        while meso.time() + 1e-9 < now {
            meso.step();
        }
        for v in game.lens().micro().vehicles() {
            let l = gm.lane(v.lane).link.0;
            let was = on.insert(v.id, l);
            if was == Some(l) {
                continue;
            }
            for (i, a) in arrows.iter().enumerate() {
                if l == a.link && next(v.route(), l) == Some(a.to) {
                    current[i].arrived += 1.0;
                }
                if was == Some(a.link) && l == a.to {
                    current[i].served += 1.0;
                }
            }
        }
        for (i, a) in arrows.iter().enumerate() {
            // Whether the moment `at` in the cycle fell within this frame.
            let crossed = |at: f64| ((now - a.offset - at) / a.cycle).floor() > ((before - a.offset - at) / a.cycle).floor();
            let micro_bound = || {
                let ok = |v: &&sim_core::micro::Vehicle| gm.lane(v.lane).link.0 == a.link && next(v.route(), a.link) == Some(a.to);
                game.lens().micro().vehicles().iter().filter(ok).count() as f64
            };
            let meso_bound = meso.movement_vehicles(LinkId(a.link))[a.movement];
            if crossed(a.amber_end) {
                current[i].at_amber_end = (micro_bound(), meso_bound);
            }
            if crossed(a.green_start) {
                if before >= warm {
                    done[i].push(current[i].clone());
                }
                current[i] = Cycle { at_green: (micro_bound(), meso_bound), ..Cycle::default() };
            }
        }
    }
    println!("per cycle, minutes 10-40; micro: arrived (variance), served, for the arrow at its green and at its amber's end | meso: at its green and at its amber's end");
    let mut all = [0.0; 6];
    for (a, cs) in arrows.iter().zip(&done) {
        // The first cycle recorded began before the warm-up ended and is cut short.
        let cs = &cs[1.min(cs.len())..];
        let n = cs.len().max(1) as f64;
        let mean = |f: &dyn Fn(&Cycle) -> f64| cs.iter().map(f).sum::<f64>() / n;
        let arrived = mean(&|c| c.arrived);
        let var = mean(&|c| (c.arrived - arrived).powi(2));
        let mut served: BTreeMap<usize, usize> = BTreeMap::new();
        for c in cs {
            *served.entry(c.served as usize).or_default() += 1;
        }
        let row = [
            arrived,
            mean(&|c| c.served),
            mean(&|c| c.at_green.0),
            mean(&|c| c.at_amber_end.0),
            mean(&|c| c.at_green.1),
            mean(&|c| c.at_amber_end.1),
        ];
        println!(
            "link {:>2} to {:>2}, {:.0} cycles | micro {:5.2} ({:4.2}) {:5.2} {:5.2} {:5.2} | meso {:5.2} {:5.2} | micro served {}",
            a.link,
            a.to,
            n,
            row[0],
            var,
            row[1],
            row[2],
            row[3],
            row[4],
            row[5],
            served.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(" ")
        );
        for (s, x) in all.iter_mut().zip(row) {
            *s += x;
        }
    }
    println!(
        "all arrows | micro arrived {:.2}, served {:.2}, at green {:.2}, at amber's end {:.2} | meso at green {:.2}, at amber's end {:.2}",
        all[0], all[1], all[2], all[3], all[4], all[5]
    );
    Ok(())
}
