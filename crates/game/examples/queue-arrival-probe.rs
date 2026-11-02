//! Where in its line's cycle each of micro's vehicles comes to the line or the queue before it, on
//! a link into a signal, against what a vehicle arriving at a uniform time would meet, by the way
//! it turns over the link's end, in the starter city from empty at the busiest hour over `minutes`
//! of game time (default 60), with walkers, as the link probe runs the lens. A vehicle's arrival is
//! the first step it stands, below 0.1 m/s, on the link, or the step it crosses on to the next link
//! if it never stands there. At its arrival the line its lane stops at gives the seconds until it
//! next turns green, 0 while green, and how far through the cycle it is, counted from the green's
//! start; a uniform arrival would meet a line not green for its red share of the cycle and wait
//! r²/2C on the mean, r being the seconds the line is not green and C the cycle. The seconds it
//! then stands while its line is not green are summed until it crosses on. It prints, for the
//! vehicles that cross on, by the kind of link and the turn, the share arriving while the line is
//! not green against the red share, the seconds to green at arrival against r²/2C, the seconds
//! standing at a line not green, and the share arriving in each tenth of the cycle from the green's
//! start, with the seconds those arriving in it stand at a line not green; and, of those arriving
//! while the line is green, the share whose lane's head, the vehicle nearest its end, is held by a
//! crossing in use over its next turn, waits to give way as micro's log names it, stands for
//! neither, or moves, with the seconds each stands at a line not green. A probe; output is evidence
//! about the engine, never about cities.
//!
//!     cargo run --release -p game --example queue-arrival-probe -- [minutes]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::{Route, StopLine};
use sim_core::network::{LaneGraph, LinkId};

const STOOD: f64 = 0.1;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const HELD: [&str; 4] = ["a crossing in use", "giving way", "standing, neither", "moving"];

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

/// A vehicle on a link into a signal: the link, its arrival's seconds to green, tenth of the
/// cycle, and the line's r²/2C and red share, once it has arrived, and its seconds standing at a
/// line not green.
struct On {
    link: LinkId,
    arrival: Option<(f64, usize, f64, f64)>,
    red: f64,
    held: Option<usize>,
}

/// The arrival a vehicle at `t` makes at `line`.
fn arrive(line: &StopLine, t: f64) -> (f64, usize, f64, f64) {
    let green = (line.green_end - line.green_start).rem_euclid(line.cycle);
    let r = line.cycle - green;
    let from_green = ((t - line.offset).rem_euclid(line.cycle) - line.green_start).rem_euclid(line.cycle);
    let tenth = ((from_green / line.cycle * 10.0) as usize).min(9);
    (line.until_green(t), tenth, r * r / (2.0 * line.cycle), r / line.cycle)
}

/// By kind and turn: vehicles, arrivals while not green, the red share, seconds to green, r²/2C,
/// seconds standing at a line not green, and arrivals and those seconds by tenth.
#[derive(Default, Clone, Copy)]
struct Tally {
    n: f64,
    not_green: f64,
    red_share: f64,
    to_green: f64,
    uniform: f64,
    stood: f64,
    tenths: [f64; 10],
    stood_by: [f64; 10],
    held: [f64; 4],
    held_stood: [f64; 4],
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
    let mut tally = [[Tally::default(); 3]; 2];
    let mut on: HashMap<u64, On> = HashMap::new();
    let mut last_line: HashMap<u64, StopLine> = HashMap::new();
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        let t = m.time();
        let giving: std::collections::HashSet<u64> = m.giving_way().iter().map(|x| x.0).collect();
        // Each lane's head, the vehicle nearest its end.
        let mut heads: HashMap<usize, &sim_core::micro::Vehicle> = HashMap::new();
        for v in m.vehicles() {
            let h = heads.entry(v.lane.0).or_insert(v);
            if v.s > h.s {
                *h = v;
            }
        }
        // What holds a lane's head on a green: a crossing over its next turn, giving way, or
        // neither, standing or moving.
        let holds = |lane: usize| {
            let h = heads[&lane];
            let l = gr.lane(h.lane).link;
            let to = match h.route() {
                Route::Path(p) => p.get(h.leg() + 1).map(|&x| gr.lane(x).link),
                Route::Follow => None,
            };
            if h.v >= STOOD {
                3
            } else if m.crossing_walked(l, true) || to.is_some_and(|to| m.crossing_walked(to, false)) {
                0
            } else if giving.contains(&h.id) {
                1
            } else {
                2
            }
        };
        let mut seen = HashMap::new();
        for v in m.vehicles() {
            let l = gr.lane(v.lane).link;
            seen.insert(v.id, ());
            // One leaving a link into a signal is tallied, its arrival the crossing if it never
            // stood.
            if let Some(o) = on.get(&v.id) {
                if o.link != l {
                    let o = on.remove(&v.id).unwrap();
                    let k = kind[o.link.0].unwrap();
                    let line = last_line.get(&v.id);
                    if let Some(a) = o.arrival.or_else(|| line.map(|x| arrive(x, t))) {
                        let x = &mut tally[k][turn(&gr, o.link, l)];
                        x.n += 1.0;
                        x.not_green += f64::from(u8::from(a.0 > 0.0));
                        x.to_green += a.0;
                        x.tenths[a.1] += 1.0;
                        x.uniform += a.2;
                        x.red_share += a.3;
                        x.stood += o.red;
                        x.stood_by[a.1] += o.red;
                        if let Some(h) = o.held {
                            x.held[h] += 1.0;
                            x.held_stood[h] += o.red;
                        }
                    }
                }
            }
            if kind[l.0].is_none() {
                continue;
            }
            let Some(line) = m.stop_line(v.lane) else { continue };
            last_line.insert(v.id, *line);
            let o = on.entry(v.id).or_insert(On { link: l, arrival: None, red: 0.0, held: None });
            if v.v < STOOD {
                if o.arrival.is_none() {
                    o.arrival = Some(arrive(line, t));
                    if line.is_green(t) {
                        o.held = Some(holds(v.lane.0));
                    }
                }
                if !line.is_green(t) {
                    o.red += MICRO_STEP;
                }
            }
        }
        on.retain(|id, _| seen.contains_key(id));
        last_line.retain(|id, _| seen.contains_key(id));
    }
    println!("{minutes} min; micro's vehicles crossing on from a link into a signal, at their arrival at the line or its queue:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let x = tally[k][r];
            if x.n < 1.0 {
                continue;
            }
            let tenths: Vec<String> = x.tenths.iter().map(|c| format!("{:.3}", c / x.n)).collect();
            println!(
                "  {kn}, {rn}: {:.0}; arriving not green {:.3} against a red share of {:.3}; {:.2} s to green against r²/2C {:.2}; standing at a line not green {:.2} s",
                x.n,
                x.not_green / x.n,
                x.red_share / x.n,
                x.to_green / x.n,
                x.uniform / x.n,
                x.stood / x.n
            );
            let by: Vec<String> = (0..10).map(|i| format!("{:.1}", x.stood_by[i] / x.tenths[i].max(1.0))).collect();
            println!("    by tenth of the cycle from the green's start: {}", tenths.join(" "));
            println!("    seconds standing at a line not green by that tenth: {}", by.join(" "));
            let held: Vec<String> = HELD
                .iter()
                .enumerate()
                .map(|(h, hn)| format!("{hn} {:.3}, {:.1} s", x.held[h] / x.n, x.held_stood[h] / x.held[h].max(1.0)))
                .collect();
            println!(
                "    arriving on a green, by what holds its lane's head, share and seconds standing at a line not green: {}",
                held.join("; ")
            );
        }
    }
    Ok(())
}
