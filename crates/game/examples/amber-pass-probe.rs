//! What each tier sends on by a movement in its line's amber, against its green, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): the lens with
//! walkers and meso alone held for the crossings it has in use, stepped as the link probe steps
//! them. For each signalled movement out of a link from a gate to a signal or between signals,
//! micro's vehicles are counted as they cross from the link on to the link it goes to, by the state
//! of its line on that step, and meso's as its log adds them over a step, by the state of its line
//! as the step begins; a green with its amber runs from the line's turning green to its turning
//! red. It prints, by the kind of link and the way the movement turns, each tier's vehicles sent a
//! green while green, while amber and while red, the share of greens in which each sent any in the
//! amber, meso's step and the seconds of the amber meso's stop decision lets vehicles at the
//! curve's speed at capacity use. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example amber-pass-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::StopLine;
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const STATES: [&str; 3] = ["green", "amber", "red"];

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

/// A line's state at `t`: 0 green, 1 amber, 2 red.
fn state(line: &StopLine, t: f64) -> usize {
    if line.is_green(t) {
        0
    } else if line.is_amber(t) {
        1
    } else {
        2
    }
}

/// By link kind and turn, for one tier: greens, vehicles sent by the line's state, and greens
/// in which it sent any in the amber.
#[derive(Default, Clone, Copy)]
struct Row {
    greens: usize,
    sent: [f64; 3],
    amber_greens: usize,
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
    let fd = meso.flow_density();
    let at_capacity = fd.capacity() / fd.critical();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each signalled movement out of a link from a gate or between signals: its link, index, the
    // link it goes to, its line, kind and turn.
    let mut watched = Vec::new();
    let mut used = [[(0.0, 0usize); 3]; 2];
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        let k = usize::from(!edge(link.from));
        for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
            if let Some(line) = mv.signal {
                let r = turn(&gr, LinkId(l), mv.to);
                used[k][r].0 += meso.amber_used(&line, at_capacity);
                used[k][r].1 += 1;
                watched.push((l, mi, mv.to, line, k, r));
            }
        }
    }
    let by_pair: HashMap<(usize, usize), usize> = watched.iter().enumerate().map(|(w, x)| ((x.0, x.2 .0), w)).collect();
    let (mut micro_rows, mut meso_rows) = ([[Row::default(); 3]; 2], [[Row::default(); 3]; 2]);
    // Each tier's line state on its last step of each movement, and what it sent in the amber
    // of the current green.
    let (mut micro_was, mut meso_was) = (vec![2usize; watched.len()], vec![2usize; watched.len()]);
    let (mut micro_amber, mut meso_amber) = (vec![0.0; watched.len()], vec![0.0; watched.len()]);
    let mut was: HashMap<u64, LinkId> = HashMap::new();
    let end = minutes * 60.0 - 1e-9;
    while g.lens().time() < end || meso.time() < end {
        if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let now = m.time();
            let mut sent = vec![0.0; watched.len()];
            let mut on = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                on.insert(v.id, l);
                if let Some(&from) = was.get(&v.id) {
                    if from != l {
                        if let Some(&w) = by_pair.get(&(from.0, l.0)) {
                            sent[w] += 1.0;
                        }
                    }
                }
            }
            was = on;
            for (w, &(.., line, k, r)) in watched.iter().enumerate() {
                let s = state(&line, now);
                let row = &mut micro_rows[k][r];
                if s == 0 && micro_was[w] != 0 {
                    row.greens += 1;
                    micro_amber[w] = 0.0;
                }
                if s == 2 && micro_was[w] == 1 && micro_amber[w] > 0.0 {
                    row.amber_greens += 1;
                }
                row.sent[s] += sent[w];
                if s == 1 {
                    micro_amber[w] += sent[w];
                }
                micro_was[w] = s;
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
        let before: Vec<f64> = watched.iter().map(|&(l, mi, ..)| meso.log().movement_sent[l].get(mi).copied().unwrap_or(0.0)).collect();
        meso.step();
        for (w, &(l, mi, _, line, k, r)) in watched.iter().enumerate() {
            let s = state(&line, now);
            let sent = meso.log().movement_sent[l][mi] - before[w];
            let row = &mut meso_rows[k][r];
            if s == 0 && meso_was[w] != 0 {
                row.greens += 1;
                meso_amber[w] = 0.0;
            }
            if s == 2 && meso_was[w] == 1 && meso_amber[w] > 1e-9 {
                row.amber_greens += 1;
            }
            row.sent[s] += sent;
            if s == 1 {
                meso_amber[w] += sent;
            }
            meso_was[w] = s;
        }
    }
    println!(
        "{minutes} min; meso's step {:.2} s; each tier's vehicles a movement sends on a green by its line's state, and the share of greens it sent any in the amber:",
        meso.dt()
    );
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let (u, c) = used[k][r];
            if c == 0 {
                continue;
            }
            println!(
                "  {kn}, {rn}: {c} movements; meso's stop decision uses {:.2} s of the amber at the curve's speed at capacity",
                u / c as f64
            );
            for (name, x) in [("micro", micro_rows[k][r]), ("meso", meso_rows[k][r])] {
                let gs = x.greens.max(1) as f64;
                let by: Vec<String> = STATES.iter().zip(x.sent).map(|(s, v)| format!("{s} {:.3}", v / gs)).collect();
                println!(
                    "    {name}: {} greens; sent {}; amber used in {:.3} of greens",
                    x.greens,
                    by.join(", "),
                    x.amber_greens as f64 / gs
                );
            }
        }
    }
    Ok(())
}
