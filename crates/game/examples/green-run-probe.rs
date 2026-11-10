//! A right turn's greens one by one on both tiers, in the starter city from empty at the busiest
//! hour over `minutes` of game time (default 60): the lens with walkers and meso alone held for the
//! crossings it has in use, stepped as the link probe steps them. For each link given (default 5
//! and 15, the two the heavy-green probe finds most of the heavy right-turn greens from a gate out
//! of), its signalled right turn's greens end when its line, green or amber, turns red. For each
//! green it prints the time it ended; the seconds it was open, and of them those a crossing held
//! the turn, the one over the link's end or over the start of the link it goes to; and on each
//! tier the vehicles that came on to the link bound for the turn since the green before ended,
//! those sent on by it, and those left on the link bound for it as the green ended. Micro's come
//! on when first seen on the link bound for the turn, their next leg on to the link it goes to;
//! meso's are its vehicles newly bound for it each step. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example green-run-probe -- [minutes] [link...]

use std::collections::{HashMap, HashSet};

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

/// How a vehicle turns from `from` onto `to`, as the link probe numbers them: 0 left, 1 straight
/// on, 2 right.
fn turn(g: &LaneGraph, from: LinkId, to: LinkId) -> usize {
    let dir = |l: LinkId| {
        let (a, b) = (g.junction(g.link(l).from).position, g.junction(g.link(l).to).position);
        [b[0] - a[0], b[1] - a[1]]
    };
    let (d, e) = (dir(from), dir(to));
    let cross = d[0] * e[1] - d[1] * e[0];
    let dot = d[0] * e[0] + d[1] * e[1];
    if cross.abs() < 1e-6 * dot.abs() && dot > 0.0 {
        1
    } else if cross > 0.0 {
        0
    } else {
        2
    }
}

/// One green on micro: when it ended, its open and held seconds, and the vehicles that came on, were
/// sent and were left.
#[derive(Default, Clone, Copy)]
struct Green {
    at: f64,
    open: f64,
    held: f64,
    micro: [f64; 3],
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let mut links: Vec<usize> = args.map(|a| a.parse().map_err(|e| format!("{a}: {e}"))).collect::<Result<_, String>>()?;
    if links.is_empty() {
        links = vec![5, 15];
    }
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let mut g = Game::new(&city, micro_d, &meso_d, &macro_d);
    let p = PedestrianDefaults::load(&root)?;
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    g.set_walkers(&p)?;
    g.set_speed(LENS_MAX_SPEED);
    let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
    let n = meso.graph().link_count();
    let gr = meso.graph().clone();
    // Each link's signalled right turn: its link, index, the link it goes to and its line.
    let mut watched = Vec::new();
    for &l in &links {
        if l >= n {
            return Err(format!("no link {l}"));
        }
        let mv = meso.movements(LinkId(l)).iter().enumerate().find(|(_, mv)| mv.signal.is_some() && turn(&gr, LinkId(l), mv.to) == 2);
        let Some((mi, mv)) = mv else { return Err(format!("link {l} has no signalled right turn")) };
        watched.push((l, mi, mv.to, mv.signal.unwrap()));
    }
    let mut greens: Vec<Vec<Green>> = vec![Vec::new(); watched.len()];
    let mut cur = vec![Green::default(); watched.len()];
    let mut meso_cur = vec![[0.0; 3]; watched.len()];
    let mut meso_greens: Vec<Vec<[f64; 3]>> = vec![Vec::new(); watched.len()];
    let (mut micro_open, mut meso_open) = (vec![false; watched.len()], vec![false; watched.len()]);
    let mut was: HashMap<u64, LinkId> = HashMap::new();
    let mut bound_seen: Vec<HashSet<u64>> = vec![HashSet::new(); watched.len()];
    let mut was_sent = vec![0.0; watched.len()];
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mg = m.graph();
                let now = m.time();
                let mut bound = vec![0.0; watched.len()];
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = mg.lane(v.lane).link;
                    now_on.insert(v.id, l);
                    for (w, &(wl, _, to, _)) in watched.iter().enumerate() {
                        if was.get(&v.id).is_some_and(|&f| f.0 == wl) && l == to {
                            cur[w].micro[1] += 1.0;
                        }
                        if l.0 != wl {
                            continue;
                        }
                        let next = match v.route() {
                            Route::Path(p) => p.get(v.leg() + 1).map(|&x| mg.lane(x).link),
                            Route::Follow => None,
                        };
                        if next == Some(to) {
                            bound[w] += 1.0;
                            if bound_seen[w].insert(v.id) {
                                cur[w].micro[0] += 1.0;
                            }
                        }
                    }
                }
                was = now_on;
                for (w, &(l, _, to, line)) in watched.iter().enumerate() {
                    let open = line.is_green(now) || line.is_amber(now);
                    if open {
                        cur[w].open += MICRO_STEP;
                        if m.crossing_walked(LinkId(l), true) || m.crossing_walked(to, false) {
                            cur[w].held += MICRO_STEP;
                        }
                    } else if micro_open[w] {
                        cur[w].micro[2] = bound[w];
                        cur[w].at = now;
                        greens[w].push(cur[w]);
                        cur[w] = Green::default();
                    }
                    micro_open[w] = open;
                }
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            let now = meso.time();
            for (w, &(l, mi, _, line)) in watched.iter().enumerate() {
                let open = line.is_green(now) || line.is_amber(now);
                if meso_open[w] && !open {
                    meso_cur[w][2] = meso.movement_vehicles(LinkId(l))[mi];
                    meso_greens[w].push(meso_cur[w]);
                    meso_cur[w] = [0.0; 3];
                }
                meso_open[w] = open;
            }
            let held: Vec<f64> = watched.iter().map(|&(l, mi, ..)| meso.movement_vehicles(LinkId(l))[mi]).collect();
            meso.step();
            for (w, &(l, mi, ..)) in watched.iter().enumerate() {
                let s = meso.log().movement_sent[l][mi];
                meso_cur[w][0] += meso.movement_vehicles(LinkId(l))[mi] - held[w] + s - was_sent[w];
                meso_cur[w][1] += s - was_sent[w];
                was_sent[w] = s;
            }
        }
    }
    println!("{minutes} min; each right turn's greens: end, open s, held s; micro came, sent, left; meso came, sent, left");
    for (w, &(l, ..)) in watched.iter().enumerate() {
        println!("  link {l}:");
        for (i, gm) in greens[w].iter().enumerate() {
            let me = meso_greens[w].get(i).copied().unwrap_or([f64::NAN; 3]);
            println!(
                "    {:7.1} {:5.1} {:5.1}  micro {:3.0} {:3.0} {:3.0}  meso {:5.2} {:5.2} {:5.2}",
                gm.at, gm.open, gm.held, gm.micro[0], gm.micro[1], gm.micro[2], me[0], me[1], me[2]
            );
        }
    }
    Ok(())
}
