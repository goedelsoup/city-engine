//! What is just ahead of micro's vehicles that are still on their way to a line as its green
//! ends, in the starter city from empty at the busiest hour over `minutes` of game time (default
//! 60), with walkers, as the link probe runs the lens. At each green's end on a movement out of a
//! link from a gate to a signal or between signals, micro's vehicles on the link bound for it,
//! their next leg on to the link it goes to, more than 20 m from their lane's end are read, and
//! those still on the link at the next green are counted: by their speed then, and by the
//! vehicle just ahead of each on its lane, none, or one standing or moving, bound for the same
//! link or another, with the gap to it. It prints them by the kind of link and the way the
//! movement turns, a green. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example behind-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const STANDING: f64 = 0.1;
const NEAR: f64 = 20.0;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const AHEAD: [&str; 5] = [
    "none ahead",
    "behind one standing bound the same way",
    "behind one standing bound elsewhere",
    "behind one moving bound the same way",
    "behind one moving bound elsewhere",
];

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

/// The link a vehicle goes on to next, if its route says.
fn next(g: &LaneGraph, v: &Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&n| g.lane(n).link),
        Route::Follow => None,
    }
}

/// Micro's vehicles on `from` bound for `to` more than NEAR from their lane's end: id, speed,
/// what is just ahead, and the gap to it.
fn behind(m: &MicroSim, from: LinkId, to: LinkId) -> Vec<(u64, f64, usize, f64)> {
    let g = m.graph();
    let vs = m.vehicles();
    vs.iter()
        .filter(|v| g.lane(v.lane).link == from && next(g, v) == Some(to) && g.lane_length(v.lane) - v.s > NEAR)
        .map(|v| {
            let ahead = vs.iter().filter(|a| a.lane == v.lane && a.s > v.s).min_by(|a, b| a.s.total_cmp(&b.s));
            let (kind, gap) = match ahead {
                None => (0, 0.0),
                Some(a) => {
                    let same = next(g, a) == Some(to);
                    let k = match (a.v < STANDING, same) {
                        (true, true) => 1,
                        (true, false) => 2,
                        (false, true) => 3,
                        (false, false) => 4,
                    };
                    (k, a.s - v.s)
                }
            };
            (v.id, v.v, kind, gap)
        })
        .collect()
}

/// By link kind and turn: greens' ends; and by what is ahead, the vehicles still on the link at
/// the next green, their speeds and their gaps.
#[derive(Default)]
struct Tally {
    n: [[usize; 3]; 2],
    count: [[[f64; 5]; 3]; 2],
    speed: [[[f64; 5]; 3]; 2],
    gap: [[[f64; 5]; 3]; 2],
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
    g.set_walkers(&PedestrianDefaults::load(&root)?)?;
    g.set_speed(LENS_MAX_SPEED);
    // Meso is built only for its movements and their lines, which the lens's signals share.
    let meso = meso_city(&city, &meso_d, &macro_d, peak);
    let n = meso.graph().link_count();
    let gr = meso.graph().clone();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let mut watched = Vec::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        let k = usize::from(!edge(link.from));
        for mv in meso.movements(LinkId(l)) {
            if let Some(line) = mv.signal {
                watched.push((l, mv.to, line, k, turn(&gr, LinkId(l), mv.to)));
            }
        }
    }
    let mut tally = Tally::default();
    let mut was: Vec<Option<bool>> = vec![None; watched.len()];
    let mut follow: HashMap<usize, Vec<(u64, f64, usize, f64)>> = HashMap::new();
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        for (w, (l, to, line, k, r)) in watched.iter().enumerate() {
            let green = line.is_green(m.time());
            if was[w] == Some(true) && !green {
                tally.n[*k][*r] += 1;
                follow.insert(w, behind(m, LinkId(*l), *to));
            }
            if was[w] == Some(false) && green {
                if let Some(f) = follow.remove(&w) {
                    let still: HashMap<u64, LinkId> = m.vehicles().iter().map(|v| (v.id, m.graph().lane(v.lane).link)).collect();
                    for (id, v, a, gap) in f {
                        if still.get(&id) == Some(&LinkId(*l)) {
                            tally.count[*k][*r][a] += 1.0;
                            tally.speed[*k][*r][a] += v;
                            tally.gap[*k][*r][a] += gap;
                        }
                    }
                }
            }
            was[w] = Some(green);
        }
    }
    println!("{minutes} min; micro's vehicles bound for a movement more than {NEAR} m from the line as its green ends and still on the link at the next, a green, with their mean speed then and gap to the one ahead:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let ends = tally.n[k][r];
            if ends == 0 {
                continue;
            }
            let all: f64 = tally.count[k][r].iter().sum();
            let row: Vec<String> = AHEAD
                .iter()
                .enumerate()
                .filter(|&(a, _)| tally.count[k][r][a] > 0.0)
                .map(|(a, an)| {
                    let c = tally.count[k][r][a];
                    let gap = if a == 0 { String::new() } else { format!(", {:.1} m", tally.gap[k][r][a] / c) };
                    format!("{an} {:.3} at {:.2} m/s{gap}", c / ends as f64, tally.speed[k][r][a] / c)
                })
                .collect();
            println!("  {kn}, {rn}: {ends} greens, {:.3} in all: {}", all / ends as f64, row.join("; "));
        }
    }
    Ok(())
}
