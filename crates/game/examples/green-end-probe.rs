//! Where each tier's vehicles bound for a movement are as its green ends, in the starter city
//! from empty at the busiest hour over `minutes` of game time (default 60): the lens with walkers
//! and meso alone held for the crossings it has in use, stepped as the link probe steps them. At
//! each green's end on a movement out of a link from a gate to a signal or between signals,
//! micro's vehicles on the link bound for it, their next leg on to the link it goes to, are read
//! on the lens's step the line stops showing green: those that cross on before the line is green
//! again, and of the rest, by their distance from their lane's end, within 20 m, within 100 m or
//! farther, standing or moving. Meso's bound for it are read as meso steps over the change, by
//! how far their cell's downstream end lies from the link's end on the same bins. It prints them,
//! by the kind of link and the way the movement turns, with the share of greens that end while a
//! crossing holds the movement. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example green-end-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route};
use sim_core::network::{LaneGraph, LinkId};

const STANDING: f64 = 0.1;
const NEAR: f64 = 20.0;
const MID: f64 = 100.0;
const BINS: [&str; 3] = ["within 20 m", "within 100 m", "farther"];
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

/// Micro's vehicles on `from` bound for `to`: id, distance from its lane's end, and whether
/// standing.
fn bound(m: &MicroSim, from: LinkId, to: LinkId) -> Vec<(u64, f64, bool)> {
    let g = m.graph();
    m.vehicles()
        .iter()
        .filter(|v| {
            g.lane(v.lane).link == from
                && match v.route() {
                    Route::Path(p) => p.get(v.leg() + 1).is_some_and(|&n| g.lane(n).link == to),
                    Route::Follow => false,
                }
        })
        .map(|v| (v.id, g.lane_length(v.lane) - v.s, v.v < STANDING))
        .collect()
}

/// The bin of a distance from a link's end: within 20 m, within 100 m, or farther.
fn bin(d: f64) -> usize {
    if d <= NEAR {
        0
    } else if d <= MID {
        1
    } else {
        2
    }
}

/// By link kind and turn: greens' ends, those while a crossing holds the movement, micro's bound
/// vehicles crossing on before the next green, and the rest by bin, standing (0) or moving (1);
/// meso's ends and bound vehicles by bin.
#[derive(Default)]
struct Tally {
    n: [[usize; 3]; 2],
    held: [[usize; 3]; 2],
    late: [[f64; 3]; 2],
    micro: [[[[f64; 2]; 3]; 3]; 2],
    meso_n: [[usize; 3]; 2],
    meso: [[[f64; 3]; 3]; 2],
}

/// The vehicles bound for a movement as its green ended that have not yet crossed on: the
/// movement, and each one's id, bin and whether it stood then.
struct Follow {
    w: usize,
    left: Vec<(u64, usize, bool)>,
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
    // Each signalled movement out of a link from a gate or between signals: its link, index,
    // kind and turn.
    let mut watched = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        let k = usize::from(!edge(link.from));
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if mv.signal.is_some() {
                watched.push((l, mi, k, turn(&gr, LinkId(l), mv.to)));
            }
        }
    }
    let mut tally = Tally::default();
    let mut micro_green: Vec<Option<bool>> = vec![None; watched.len()];
    let mut meso_green: Vec<Option<bool>> = vec![None; watched.len()];
    let mut follow: Vec<Follow> = Vec::new();
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let on: HashMap<u64, LinkId> = m.vehicles().iter().map(|v| (v.id, m.graph().lane(v.lane).link)).collect();
                for f in &mut follow {
                    let (l, _, k, r) = watched[f.w];
                    let before = f.left.len();
                    f.left.retain(|x| on.get(&x.0) == Some(&LinkId(l)));
                    tally.late[k][r] += (before - f.left.len()) as f64;
                }
                for (w, &(l, mi, k, r)) in watched.iter().enumerate() {
                    let mv = &meso.movements(LinkId(l))[mi];
                    let green = mv.signal.as_ref().is_some_and(|s| s.is_green(m.time()));
                    if micro_green[w] == Some(true) && !green {
                        tally.n[k][r] += 1;
                        tally.held[k][r] += usize::from(m.crossing_walked(LinkId(l), true) || m.crossing_walked(mv.to, false));
                        let left = bound(m, LinkId(l), mv.to).into_iter().map(|(id, d, stood)| (id, bin(d), stood)).collect();
                        follow.push(Follow { w, left });
                    }
                    if micro_green[w] == Some(false) && green {
                        // Those followed still on the link at the next green did not cross on.
                        if let Some(i) = follow.iter().position(|f| f.w == w) {
                            for (_, b, stood) in follow.swap_remove(i).left {
                                tally.micro[k][r][b][usize::from(!stood)] += 1.0;
                            }
                        }
                    }
                    micro_green[w] = Some(green);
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
            for (w, &(l, mi, k, r)) in watched.iter().enumerate() {
                let link = LinkId(l);
                let green = meso.movements(link)[mi].signal.as_ref().is_some_and(|s| s.is_green(now));
                if meso_green[w] == Some(true) && !green {
                    let cells = meso.densities(link).len();
                    let len = gr.lane_length(gr.link(link).lanes[0]);
                    tally.meso_n[k][r] += 1;
                    for c in 0..cells {
                        let d = len * (cells - 1 - c) as f64 / cells as f64;
                        tally.meso[k][r][bin(d + 1e-6)] += meso.cell_vehicles(link, c)[mi];
                    }
                }
                meso_green[w] = Some(green);
            }
            meso.step();
        }
    }
    println!("{minutes} min; each tier's vehicles on the link bound for a movement as its green ends, a green:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let ends = tally.n[k][r];
            if ends == 0 {
                continue;
            }
            let (c, mc) = (ends as f64, tally.meso_n[k][r].max(1) as f64);
            let micro: Vec<String> = BINS
                .iter()
                .enumerate()
                .map(|(b, bn)| format!("{bn} {:.2} standing and {:.2} moving", tally.micro[k][r][b][0] / c, tally.micro[k][r][b][1] / c))
                .collect();
            let meso: Vec<String> = BINS.iter().enumerate().map(|(b, bn)| format!("{bn} {:.2}", tally.meso[k][r][b] / mc)).collect();
            println!("  {kn}, {rn}: {ends} greens, {:.3} ending held by walkers", tally.held[k][r] as f64 / c);
            println!("    micro {:.2} crossing on before the next green, then {}", tally.late[k][r] / c, micro.join(", "));
            println!("    meso {}", meso.join(", "));
        }
    }
    Ok(())
}
