//! The headways at which micro's queues cross their lines, by the way each vehicle turns, in the
//! starter city from empty at the busiest hour over `minutes` of game time (default 60), with no
//! walkers and with them, as the link probe runs the lens, against meso's curve's capacity. At
//! each green's start on a lane into a signal, the vehicles standing on that lane are its queue,
//! in order from the line. Each queued vehicle that crosses the line on that green after the one
//! queued just ahead of it gives a headway, the seconds between their crossings, taken from the
//! fourth in the queue on, as saturation headways are. With walkers, a queue is followed only
//! until a crossing over its link's end, or over the start of the link a queued vehicle goes on
//! to, is in use. It prints the headways' count and mean, by the kind of link, from a gate to a
//! signal and between signals, and by the way the later vehicle turns, and the vehicles a lane a
//! second they come to. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example saturation-probe -- [minutes]

use std::collections::HashMap;

use game::{busiest_hour, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::{MicroSim, Route};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const STOOD: f64 = 0.1;
/// The first queue position whose headway counts.
const FROM: usize = 4;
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

/// A lane's queue at its green's start: its vehicles in order from the line, with the link each
/// goes on to and when each crossed, and whether it is still followed.
struct Queue {
    ids: Vec<u64>,
    to: Vec<Option<LinkId>>,
    crossed: Vec<Option<f64>>,
    followed: bool,
}

/// Saturation headways, by link kind and the later vehicle's turn: count and sum.
#[derive(Default)]
struct Tally {
    n: [[usize; 3]; 2],
    sum: [[f64; 3]; 2],
    seen: usize,
}

struct Watch {
    lanes: Vec<(LaneId, usize)>,
    was_green: HashMap<usize, bool>,
    queues: HashMap<usize, Queue>,
    tally: Tally,
}

impl Watch {
    fn new(m: &MicroSim, kind: &[Option<usize>]) -> Self {
        let g = m.graph();
        let lanes = (0..g.lane_count())
            .map(LaneId)
            .filter(|&l| m.stop_line(l).is_some())
            .filter_map(|l| kind[g.lane(l).link.0].map(|k| (l, k)))
            .collect();
        Watch { lanes, was_green: HashMap::new(), queues: HashMap::new(), tally: Tally::default() }
    }

    fn step(&mut self, m: &MicroSim) {
        let (g, t) = (m.graph(), m.time());
        let log = &m.log().crossings;
        for c in &log[self.tally.seen..] {
            let Some(q) = self.queues.get_mut(&c.lane.0) else { continue };
            if !q.followed {
                continue;
            }
            let Some(p) = q.ids.iter().position(|&id| id == c.vehicle) else { continue };
            q.crossed[p] = Some(c.t);
            let link = g.lane(c.lane).link;
            let k = self.lanes.iter().find(|x| x.0 == c.lane).map(|x| x.1);
            if let (true, Some(k), Some(to), Some(Some(before))) = (p + 1 >= FROM, k, q.to[p], q.crossed.get(p.wrapping_sub(1))) {
                let r = turn(g, link, to);
                self.tally.n[k][r] += 1;
                self.tally.sum[k][r] += c.t - before;
            }
        }
        self.tally.seen = log.len();
        for &(lane, _) in &self.lanes {
            let line = m.stop_line(lane).unwrap();
            let green = line.is_green(t);
            let link = g.lane(lane).link;
            if green && !self.was_green.get(&lane.0).copied().unwrap_or(true) {
                let mut stood: Vec<_> = m.vehicles().iter().filter(|v| v.lane == lane && v.v < STOOD).collect();
                stood.sort_by(|a, b| b.s.total_cmp(&a.s));
                let to = stood
                    .iter()
                    .map(|v| match v.route() {
                        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
                        Route::Follow => None,
                    })
                    .collect();
                self.queues.insert(
                    lane.0,
                    Queue { ids: stood.iter().map(|v| v.id).collect(), to, crossed: vec![None; stood.len()], followed: true },
                );
            }
            if !green {
                self.queues.remove(&lane.0);
            } else if let Some(q) = self.queues.get_mut(&lane.0) {
                if m.crossing_walked(link, true) || q.to.iter().flatten().any(|&to| m.crossing_walked(to, false)) {
                    q.followed = false;
                }
            }
            self.was_green.insert(lane.0, green);
        }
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
    let mut alone = Game::new(&city, micro_d.clone(), &meso_d, &macro_d);
    let mut with = Game::new(&city, micro_d, &meso_d, &macro_d);
    with.set_walkers(&PedestrianDefaults::load(&root)?)?;
    alone.set_speed(LENS_MAX_SPEED);
    with.set_speed(LENS_MAX_SPEED);
    let gr = alone.lens().micro().graph().clone();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let kind: Vec<Option<usize>> = (0..gr.link_count())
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
    let (mut wa, mut ww) = (Watch::new(alone.lens().micro(), &kind), Watch::new(with.lens().micro(), &kind));
    while alone.lens().time() < minutes * 60.0 - 1e-9 {
        alone.frame(MICRO_STEP / LENS_MAX_SPEED);
        with.frame(MICRO_STEP / LENS_MAX_SPEED);
        wa.step(alone.lens().micro());
        ww.step(with.lens().micro());
    }
    let cap = meso_d.flow_density.1.capacity();
    println!("{minutes} min; meso's capacity {cap:.4} veh/s a lane, a headway of {:.3} s", 1.0 / cap);
    for (name, w) in [("with no walkers", &wa), ("with walkers", &ww)] {
        println!("micro {name}, saturation headways from the {FROM}th queued on:");
        for (k, kn) in KINDS.iter().enumerate() {
            let row: Vec<String> = TURNS
                .iter()
                .enumerate()
                .filter(|&(r, _)| w.tally.n[k][r] > 0)
                .map(|(r, rn)| {
                    let h = w.tally.sum[k][r] / w.tally.n[k][r] as f64;
                    format!("{rn} {} at {h:.3} s, {:.4} veh/s", w.tally.n[k][r], 1.0 / h)
                })
                .collect();
            println!("  {kn}: {}", row.join("; "));
        }
    }
    Ok(())
}
