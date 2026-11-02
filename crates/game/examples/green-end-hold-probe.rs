//! What each tier loses of a movement's green to what holds it as the green ends, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): the lens with
//! walkers and meso alone held for the crossings it has in use, stepped as the link probe steps
//! them. For each signalled movement out of a link from a gate to a signal or between signals, a
//! green ends when its line, green or amber, turns red, and is named by what held the movement on
//! micro's last step of it while green, before any amber: a crossing in use over its turn, the one
//! over its link's end or over the start of the link it goes to; else a vehicle bound for it
//! waiting at its lane's end to give way, as micro's log names it; else neither. Each green's
//! seconds a crossing held the movement are summed, as are each tier's vehicles it sent on in the
//! green, micro's as they cross on to the link it goes to and meso's from its log, and each tier's
//! vehicles left on the link bound for it as the green ends, micro's by their next leg and meso's
//! as meso steps over the green's end. Beside them it prints what meso's lanes for the movement
//! pass at the curve's capacity over the seconds held. It prints these by the kind of link, the way
//! the movement turns and what held it at the green's end. Meso gives a movement giving way Drew's
//! capacity for a lane giving way while what it gives way to is open. A probe; output is evidence
//! about the engine, never about cities.
//!
//!     cargo run --release -p game --example green-end-hold-probe -- [minutes]

use std::collections::{HashMap, HashSet};

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const HELD: [&str; 3] = ["a crossing in use", "giving way", "neither"];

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

/// The link a micro vehicle goes on to next, if it follows a path.
fn next_link(g: &LaneGraph, v: &sim_core::micro::Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
        Route::Follow => None,
    }
}

/// By link kind, turn and what held the movement as its green ended: greens, seconds held by a
/// crossing, each tier's sent and left, and what meso's lanes pass at capacity over the seconds
/// held. Meso's greens are counted apart, since it steps over a green's end later than micro.
#[derive(Default, Clone, Copy)]
struct Row {
    greens: usize,
    held: f64,
    micro_sent: f64,
    micro_left: f64,
    meso_greens: usize,
    meso_sent: f64,
    meso_left: f64,
    meso_lost: f64,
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
    let cap = meso.flow_density().capacity();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each signalled movement out of a link from a gate or between signals: its link, index, the
    // link it goes to, its line, kind, turn, meso's lanes for it and whether it gives way.
    let mut watched = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        let k = usize::from(!edge(link.from));
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if let Some(line) = mv.signal {
                watched.push((l, mi, mv.to, line, k, turn(&gr, LinkId(l), mv.to), mv.lanes, mv.yields.is_some()));
            }
        }
    }
    let by_pair: HashMap<(usize, usize), usize> = watched.iter().enumerate().map(|(w, x)| ((x.0, x.2 .0), w)).collect();
    let mut rows = [[[Row::default(); 3]; 3]; 2];
    let mut yielding = [[(0usize, 0usize); 3]; 2];
    for x in &watched {
        let e = &mut yielding[x.4][x.5];
        e.0 += usize::from(x.7);
        e.1 += 1;
    }
    let (mut micro_open, mut meso_open) = (vec![false; watched.len()], vec![false; watched.len()]);
    // On micro's current green of each movement: seconds a crossing held it, vehicles sent and
    // what held it on the last step; and what held its last ended green, with the seconds held.
    let mut green = vec![(0.0, 0.0, 2usize); watched.len()];
    let mut ended: Vec<Option<(usize, f64)>> = vec![None; watched.len()];
    let mut meso_from = vec![0.0; watched.len()];
    let mut was: HashMap<u64, LinkId> = HashMap::new();
    let end = minutes * 60.0 - 1e-9;
    while g.lens().time() < end || meso.time() < end {
        if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let now = m.time();
            let giving: HashSet<u64> = m.giving_way().iter().map(|x| x.0).collect();
            let mut on = HashMap::new();
            let mut gives = vec![false; watched.len()];
            let mut left = vec![0.0; watched.len()];
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                on.insert(v.id, l);
                if let Some(&from) = was.get(&v.id) {
                    if from != l {
                        if let Some(&w) = by_pair.get(&(from.0, l.0)) {
                            green[w].1 += 1.0;
                        }
                    }
                }
                if let Some(&w) = next_link(&gr, v).and_then(|to| by_pair.get(&(l.0, to.0))) {
                    left[w] += 1.0;
                    gives[w] |= giving.contains(&v.id);
                }
            }
            was = on;
            for (w, &(l, _, to, line, k, r, ..)) in watched.iter().enumerate() {
                let open = line.is_green(now) || line.is_amber(now);
                if open {
                    let walked = m.crossing_walked(LinkId(l), true) || m.crossing_walked(to, false);
                    if walked {
                        green[w].0 += MICRO_STEP;
                    }
                    if line.is_green(now) {
                        green[w].2 = if walked {
                            0
                        } else if gives[w] {
                            1
                        } else {
                            2
                        };
                    }
                } else if micro_open[w] {
                    let (held, sent, why) = green[w];
                    let row = &mut rows[k][r][why];
                    row.greens += 1;
                    row.held += held;
                    row.micro_sent += sent;
                    row.micro_left += left[w];
                    ended[w] = Some((why, held));
                    green[w] = (0.0, 0.0, 2);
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
        for (w, &(l, mi, _, line, k, r, lanes, _)) in watched.iter().enumerate() {
            let open = line.is_green(now) || line.is_amber(now);
            let sent = meso.log().movement_sent[l].get(mi).copied().unwrap_or(0.0);
            if open && !meso_open[w] {
                meso_from[w] = sent;
            } else if meso_open[w] && !open {
                if let Some((why, held)) = ended[w] {
                    let row = &mut rows[k][r][why];
                    row.meso_greens += 1;
                    row.meso_sent += sent - meso_from[w];
                    row.meso_left += meso.movement_vehicles(LinkId(l))[mi];
                    row.meso_lost += cap * lanes as f64 * held;
                }
            }
            meso_open[w] = open;
        }
        meso.step();
    }
    println!("{minutes} min; a movement's green by what held it on micro's last step of it while green, each tier's vehicles sent and left a green, and what meso's lanes pass at capacity over the seconds a crossing held it:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let (y, all) = yielding[k][r];
            println!("  {kn}, {rn}: {all} movements, {y} giving way on meso");
            for (h, hn) in HELD.iter().enumerate() {
                let x = rows[k][r][h];
                if x.greens == 0 {
                    continue;
                }
                let (c, e) = (x.greens as f64, x.meso_greens.max(1) as f64);
                println!(
                    "    {hn}: {} greens, held {:.2} s; sent micro {:.3}, meso {:.3}; left micro {:.3}, meso {:.3}; meso's lanes over the seconds held {:.3}",
                    x.greens,
                    x.held / c,
                    x.micro_sent / c,
                    x.meso_sent / e,
                    x.micro_left / c,
                    x.meso_left / e,
                    x.meso_lost / e
                );
            }
        }
    }
    Ok(())
}
