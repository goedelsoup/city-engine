//! How many of its movement's greens each tier's vehicles wait through on a link into a signal,
//! in the starter city from empty at the busiest hour over `minutes` of game time (default 60):
//! the lens with walkers and meso alone held for the crossings it has in use, stepped as the link
//! probe steps them. For each signalled movement out of a link from a gate to a signal or between
//! signals, a vehicle waits through a green when the movement's line, green or amber, turns red
//! while the vehicle is on the link bound for it. Micro's vehicles are followed from when they
//! are first seen on the link bound for the movement, their next leg on to the link it goes to,
//! until they leave by it. Meso's are counted, not followed, so each movement's vehicles are
//! taken to leave in the order they came on: the n-th to come on, by the movement's vehicles
//! newly bound for it each step, is the n-th it sends on. It prints, by the kind of link and the
//! way the movement turns, the share of each tier's vehicles that waited through none, one, two,
//! or three or more greens, and their mean seconds on the link. Meso's vehicles still reaching
//! speed are bound for no movement and come on to it only once they have. A probe; output is
//! evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example greens-waited-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const WAITS: usize = 4;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];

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

/// The time a cumulative count, sampled as `(t, count)` and rising, first reaches `n`.
fn reaches(samples: &[(f64, f64)], n: f64) -> Option<f64> {
    let i = samples.partition_point(|s| s.1 < n);
    let &(t1, c1) = samples.get(i)?;
    let (t0, c0) = if i == 0 { (t1, 0.0) } else { samples[i - 1] };
    Some(if c1 > c0 { t0 + (t1 - t0) * (n - c0) / (c1 - c0) } else { t1 })
}

/// By link kind and turn: each tier's vehicles by greens waited through, and their seconds on the
/// link.
#[derive(Default)]
struct Tally {
    micro: [[[f64; WAITS]; 3]; 2],
    meso: [[[f64; WAITS]; 3]; 2],
    micro_secs: [[f64; 3]; 2],
    meso_secs: [[f64; 3]; 2],
}

impl Tally {
    fn add(waits: &mut [f64; WAITS], secs: &mut f64, ends: &[f64], came: f64, left: f64) {
        let w = ends.partition_point(|&e| e <= left) - ends.partition_point(|&e| e <= came);
        waits[w.min(WAITS - 1)] += 1.0;
        *secs += left - came;
    }
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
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
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each signalled movement out of a link from a gate or between signals: its link, index, the
    // link it goes to, its line, kind and turn.
    let mut watched = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        let k = usize::from(!edge(link.from));
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if let Some(line) = mv.signal {
                watched.push((l, mi, mv.to, line, k, turn(&gr, LinkId(l), mv.to)));
            }
        }
    }
    let by_pair: HashMap<(usize, usize), usize> = watched.iter().enumerate().map(|(w, x)| ((x.0, x.2 .0), w)).collect();
    let mut tally = Tally::default();
    // Each movement's times its line turned red, and was open the step before.
    let mut ends: Vec<Vec<f64>> = vec![Vec::new(); watched.len()];
    let mut was_open = vec![false; watched.len()];
    // Each micro vehicle's link, and the movement it is bound for and when it came on.
    let mut on: HashMap<u64, (LinkId, Option<(usize, f64)>)> = HashMap::new();
    let mut micro_left: Vec<(usize, f64, f64)> = Vec::new();
    // Each movement's meso vehicles come on and sent on, cumulative, after each step.
    let mut came: Vec<Vec<(f64, f64)>> = vec![Vec::new(); watched.len()];
    let mut sent: Vec<Vec<(f64, f64)>> = vec![Vec::new(); watched.len()];
    let mut total_came = vec![0.0; watched.len()];
    let mut was_sent = vec![0.0; watched.len()];
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mg = m.graph();
                let now = m.time();
                for (w, x) in watched.iter().enumerate() {
                    let open = x.3.is_green(now) || x.3.is_amber(now);
                    if was_open[w] && !open {
                        ends[w].push(now);
                    }
                    was_open[w] = open;
                }
                let mut next = HashMap::new();
                for v in m.vehicles() {
                    let l = mg.lane(v.lane).link;
                    let before = on.get(&v.id).copied();
                    if let Some((from, Some((w, at)))) = before {
                        if from != l && watched[w].2 == l {
                            micro_left.push((w, at, now));
                        }
                    }
                    let entry = match before {
                        Some((from, e)) if from == l => e,
                        _ => {
                            let to = match v.route() {
                                Route::Path(p) => p.get(v.leg() + 1).map(|&x| mg.lane(x).link),
                                Route::Follow => None,
                            };
                            to.and_then(|to| by_pair.get(&(l.0, to.0))).map(|&w| (w, now))
                        }
                    };
                    next.insert(v.id, (l, entry));
                }
                on = next;
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            let held: Vec<f64> = watched.iter().map(|&(l, mi, ..)| meso.movement_vehicles(LinkId(l))[mi]).collect();
            meso.step();
            let now = meso.time();
            for (w, &(l, mi, ..)) in watched.iter().enumerate() {
                let s = meso.log().movement_sent[l][mi];
                total_came[w] += meso.movement_vehicles(LinkId(l))[mi] - held[w] + s - was_sent[w];
                was_sent[w] = s;
                came[w].push((now, total_came[w]));
                sent[w].push((now, s));
            }
        }
    }
    for &(w, at, left) in &micro_left {
        let (k, r) = (watched[w].4, watched[w].5);
        Tally::add(&mut tally.micro[k][r], &mut tally.micro_secs[k][r], &ends[w], at, left);
    }
    for w in 0..watched.len() {
        let (k, r) = (watched[w].4, watched[w].5);
        let out = sent[w].last().map_or(0.0, |s| s.1);
        let mut i = 0.5;
        while i < out {
            if let (Some(at), Some(left)) = (reaches(&came[w], i), reaches(&sent[w], i)) {
                Tally::add(&mut tally.meso[k][r], &mut tally.meso_secs[k][r], &ends[w], at, left);
            }
            i += 1.0;
        }
    }
    println!("{minutes} min; each tier's vehicles by the movement's greens they waited through on the link, as shares, and their mean seconds on it:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let (mi, me): (f64, f64) = (tally.micro[k][r].iter().sum(), tally.meso[k][r].iter().sum());
            if mi < 1.0 || me < 1.0 {
                continue;
            }
            let row = |x: &[f64; WAITS], c: f64| x.iter().map(|v| format!("{:.3}", v / c)).collect::<Vec<_>>().join(" ");
            println!("  {kn}, {rn}:");
            println!("    micro {mi:.0}, {:.1} s: {}", tally.micro_secs[k][r] / mi, row(&tally.micro[k][r], mi));
            println!("    meso  {me:.0}, {:.1} s: {}", tally.meso_secs[k][r] / me, row(&tally.meso[k][r], me));
        }
    }
    Ok(())
}
