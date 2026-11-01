//! Where micro's vehicles spend their time on the links into a signal, by the way they turn next,
//! in the starter city from empty at the busiest hour over `minutes` of game time (default 60),
//! with walkers, as the link probe runs the lens. Each step, each vehicle on a link from a gate to
//! a signal or between signals is counted as moving, at or above 0.1 m/s, while the line its lane
//! stops at is green or while it is not; or standing: while that line is not green; while it is
//! green and a crossing holds the vehicle's next turn, the one over its link's end or over the
//! start of the link it goes on to; or while its way is open. A vehicle standing with its way open
//! is further named by what is just ahead of it on its lane: a standing vehicle, a moving one, or
//! none; and by whether its lane leads on to the link it goes to. It prints each, by the kind of
//! link and the turn, in seconds for each vehicle leaving the link by that turn. A probe; output
//! is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example turner-time-probe -- [minutes]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const STOOD: f64 = 0.1;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const WHY: [&str; 10] = [
    "moving while the line is green",
    "standing at a line not green",
    "standing for walkers",
    "open, behind a standing vehicle",
    "open, behind a moving vehicle",
    "open, with none ahead",
    "open, behind a standing vehicle, off course",
    "open, behind a moving vehicle, off course",
    "open, with none ahead, off course",
    "moving while the line is not green",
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
    let gr = g.lens().micro().graph().clone();
    let n = gr.link_count();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let kind: Vec<Option<usize>> = (0..n)
        .map(|l| {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                None
            } else if edge(link.from) {
                Some(0)
            } else {
                Some(1)
            }
        })
        .collect();
    let mut secs = [[[0.0; 10]; 3]; 2];
    let mut left = [[0.0; 3]; 2];
    let mut was: HashMap<u64, LinkId> = HashMap::new();
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        let t = m.time();
        // The vehicles on each lane, by position, for what is just ahead of each.
        let mut on: HashMap<usize, Vec<(f64, f64)>> = HashMap::new();
        for v in m.vehicles() {
            on.entry(v.lane.0).or_default().push((v.s, v.v));
        }
        let mut now = HashMap::new();
        for v in m.vehicles() {
            let l = gr.lane(v.lane).link;
            now.insert(v.id, l);
            if let Some(&from) = was.get(&v.id) {
                if from != l {
                    if let Some(k) = kind[from.0] {
                        left[k][turn(&gr, from, l)] += 1.0;
                    }
                }
            }
            let Some(k) = kind[l.0] else { continue };
            let Route::Path(p) = v.route() else { continue };
            let Some(to) = p.get(v.leg() + 1).map(|&x| gr.lane(x).link) else { continue };
            let r = turn(&gr, l, to);
            let red = m.stop_line(v.lane).is_some_and(|s| !s.is_green(t));
            let why = if v.v >= STOOD && red {
                9
            } else if v.v >= STOOD {
                0
            } else if red {
                1
            } else if m.crossing_walked(l, true) || m.crossing_walked(to, false) {
                2
            } else {
                let ahead = on[&v.lane.0].iter().filter(|x| x.0 > v.s).min_by(|a, b| a.0.total_cmp(&b.0));
                let a = match ahead {
                    Some(x) if x.1 < STOOD => 3,
                    Some(_) => 4,
                    None => 5,
                };
                let course = gr.successors(v.lane).iter().any(|&x| gr.lane(x).link == to);
                if course {
                    a
                } else {
                    a + 3
                }
            };
            secs[k][r][why] += MICRO_STEP;
        }
        was = now;
    }
    println!("{minutes} min; micro's seconds on the links into a signal for each vehicle leaving by each turn:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let out = left[k][r];
            if out < 1.0 {
                continue;
            }
            let all: f64 = secs[k][r].iter().sum();
            let row: Vec<String> = WHY.iter().enumerate().map(|(w, wn)| format!("{wn} {:.2}", secs[k][r][w] / out)).collect();
            println!("  {kn}, {rn}: {out:.0} leaving, {:.2} s each: {}", all / out, row.join(", "));
        }
    }
    Ok(())
}
