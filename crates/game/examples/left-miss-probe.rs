//! How micro's vehicles bound left between signals miss their turn on the game as it stands, in
//! the starter city from empty at the busiest hour over `minutes` of game time (default 60): for
//! each of `seeds` lens route seeds from 1 (default 8), the lens with walkers, as the level has it,
//! letting in and falling in as the game has them, and the whole city in view. A vehicle is
//! watched on each link between signals whose signalled movement to the link its route goes to
//! next is a left turn, as the link probe numbers them; it misses if it goes on to another link.
//! As it comes on to the link the probe notes how many lanes it is from the nearest lane of the
//! link that leads to that next link, and in that lane the queue: whether a vehicle of it overlaps
//! or lies behind the watched vehicle's front, and how far back from the lane's end its rearmost
//! vehicle's rear lies. As it leaves, it notes whether it stood, below 0.1 m/s, in its last 10 s
//! on the link, its speed, whether it changed lane on the link, whether it fell in on the link,
//! micro slowing it to fall in behind a vehicle in a lane nearer its course, and whether a vehicle
//! held back on the link to let it in. It prints, for each seed and on the mean over them, for the
//! vehicles sent and missed: their count by lanes off as they came on, and for those off course
//! the share with the queue reaching back to them, the queue's mean length, the share that stood
//! in their last 10 s, their mean speed leaving, the share that changed lane, the share that fell
//! in and the share let in for.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-miss-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const ENDS: [&str; 2] = ["sent", "missed"];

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
fn next_link(g: &LaneGraph, v: &Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
        Route::Follow => None,
    }
}

/// A watched vehicle: its link, the link it goes to, its lane as it came on, and its last step's
/// time standing began, speed and lane.
struct Seen {
    link: LinkId,
    to: LinkId,
    off: usize,
    reached: bool,
    queue: f64,
    first_lane: LaneId,
    fell: bool,
    held: bool,
    stood_at: Option<f64>,
    last: (f64, f64, LaneId),
}

/// By sent `[0]` or missed `[1]`: counts by lanes off as they came on; for those off course, the
/// queue reaching back to them, its summed length, those that stood in their last 10 s, their
/// summed speed leaving, those that changed lane, those that fell in, and those let in for.
#[derive(Default, Clone, Copy)]
struct Row {
    by_off: [[f64; 3]; 2],
    reached: [f64; 2],
    queue: [f64; 2],
    stood: [f64; 2],
    speed: [f64; 2],
    changed: [f64; 2],
    fell: [f64; 2],
    held: [f64; 2],
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(8), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let p = PedestrianDefaults::load(&root)?;
    let meso = meso_city(&city, &meso_d, &macro_d, peak);
    let gr = meso.graph().clone();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each signalled left turn between signals: its link and the link it goes to.
    let mut lefts = std::collections::HashSet::new();
    for l in 0..gr.link_count() {
        let link = gr.link(LinkId(l));
        if edge(link.from) || edge(link.to) {
            continue;
        }
        for mv in meso.movements(LinkId(l)) {
            if mv.signal.is_some() && turn(&gr, LinkId(l), mv.to) == 0 {
                lefts.insert((l, mv.to.0));
            }
        }
    }
    let mut runs: Vec<Row> = Vec::new();
    for seed in 1..=seeds {
        let mut r = Row::default();
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut was: HashMap<u64, LinkId> = HashMap::new();
        let mut seen: HashMap<u64, Seen> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let t = g.lens().time();
            let mut on_lane: HashMap<LaneId, Vec<&Vehicle>> = HashMap::new();
            for v in m.vehicles() {
                on_lane.entry(v.lane).or_default().push(v);
            }
            for &(id, _) in m.falling_in() {
                if let Some(s) = seen.get_mut(&id) {
                    s.fell = true;
                }
            }
            for &(_, id) in m.letting_in() {
                if let Some(s) = seen.get_mut(&id) {
                    s.held = true;
                }
            }
            let mut now_on = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                if let Some(s) = seen.get_mut(&v.id) {
                    if s.link == l {
                        if v.v < 0.1 {
                            s.stood_at = Some(t);
                        }
                        s.last = (t, v.v, v.lane);
                    } else {
                        let s = seen.remove(&v.id).expect("just found");
                        let e = usize::from(l != s.to);
                        r.by_off[e][s.off.min(2)] += 1.0;
                        if s.off > 0 {
                            r.reached[e] += f64::from(u8::from(s.reached));
                            r.queue[e] += s.queue;
                            r.stood[e] += f64::from(u8::from(s.stood_at.is_some_and(|x| s.last.0 - x <= 10.0)));
                            r.speed[e] += s.last.1;
                            r.changed[e] += f64::from(u8::from(s.last.2 != s.first_lane));
                            r.fell[e] += f64::from(u8::from(s.fell));
                            r.held[e] += f64::from(u8::from(s.held));
                        }
                    }
                }
                if !seen.contains_key(&v.id) && was.get(&v.id) != Some(&l) {
                    if let Some(to) = next_link(&gr, v).filter(|to| lefts.contains(&(l.0, to.0))) {
                        // The nearest lane of the link leading to `to`, and how far off the vehicle is.
                        let Some(need) = gr
                            .link(l)
                            .lanes
                            .iter()
                            .copied()
                            .filter(|&c| gr.successors(c).iter().any(|&x| gr.lane(x).link == to))
                            .min_by_key(|&c| gr.lane(c).index.abs_diff(gr.lane(v.lane).index))
                        else {
                            continue;
                        };
                        let off = gr.lane(need).index.abs_diff(gr.lane(v.lane).index);
                        let tail = on_lane.get(&need).and_then(|x| x.iter().map(|o| o.s - o.driver().length).min_by(f64::total_cmp));
                        seen.insert(
                            v.id,
                            Seen {
                                link: l,
                                to,
                                off,
                                reached: tail.is_some_and(|x| x < v.s),
                                queue: tail.map_or(0.0, |x| gr.lane_length(need) - x),
                                first_lane: v.lane,
                                fell: false,
                                held: false,
                                stood_at: None,
                                last: (t, v.v, v.lane),
                            },
                        );
                    }
                }
                now_on.insert(v.id, l);
            }
            was = now_on;
        }
        runs.push(r);
    }
    let show = |x: &Row| {
        for (e, en) in ENDS.iter().enumerate() {
            let o = (x.by_off[e][1] + x.by_off[e][2]).max(1e-9);
            println!(
                "   {en}: on course {:.2}, a lane off {:.2}, two off {:.2}; off course, the queue reaching back to them {:.3}, its length {:.1} m, stood in their last 10 s {:.3}, speed leaving {:.2} m/s, changed lane {:.3}, fell in {:.3}, let in for {:.3}",
                x.by_off[e][0],
                x.by_off[e][1],
                x.by_off[e][2],
                x.reached[e] / o,
                x.queue[e] / o,
                x.stood[e] / o,
                x.speed[e] / o,
                x.changed[e] / o,
                x.fell[e] / o,
                x.held[e] / o
            );
        }
    };
    println!(
        "{minutes} min; micro's vehicles bound left between signals with walkers, letting in and falling in, as they came on and left:"
    );
    let n = runs.len() as f64;
    let mut mean = Row::default();
    for (i, x) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(x);
        for e in 0..2 {
            for k in 0..3 {
                mean.by_off[e][k] += x.by_off[e][k] / n;
            }
            mean.reached[e] += x.reached[e] / n;
            mean.queue[e] += x.queue[e] / n;
            mean.stood[e] += x.stood[e] / n;
            mean.speed[e] += x.speed[e] / n;
            mean.changed[e] += x.changed[e] / n;
            mean.fell[e] += x.fell[e] / n;
            mean.held[e] += x.held[e] / n;
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
