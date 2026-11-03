//! Which lane micro's left-turners spend their time on the link to their left turn in, on a link
//! from a gate to a signal or between signals, over route seeds, in the starter city from empty at
//! the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds
//! from 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and
//! their sends are the left-trials probe's. A link into a signal has a kerb lane, an inner lane and
//! the pocket, the lane the left turn leaves from; a vehicle carries on to it from the inner lane
//! of the link before, straight on, and comes on to the link's kerb or inner lane by a turn or from
//! a gate. Each step, each left-turner's vehicle-seconds are summed by the lane it is in, standing
//! below 0.1 m/s and moving otherwise; and each send is counted by the lane its left-turner was
//! first seen in on the link, with, for those first seen outside the pocket, the seconds from then
//! to its first step in the pocket. It prints, for each seed and on the mean over them, by the kind
//! of link, the left turns watched and sends, the seconds a send standing and moving in each lane,
//! the sends by the lane each came on in, and the mean seconds those that came on outside the
//! pocket took to reach it.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-lane-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const LANES: [&str; 3] = ["kerb lane", "inner lane", "pocket"];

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

/// By kind of link: left turns watched, sends, vehicle-seconds of left-turners standing and
/// moving by lane, sends by the lane each came on in, and the seconds those that came on
/// outside the pocket took to reach it.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    sent: f64,
    standing: [f64; 3],
    moving: [f64; 3],
    came_on: [f64; 3],
    to_pocket: f64,
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    a.sent += b.sent * f;
    for i in 0..3 {
        a.standing[i] += b.standing[i] * f;
        a.moving[i] += b.moving[i] * f;
        a.came_on[i] += b.came_on[i] * f;
    }
    a.to_pocket += b.to_pocket * f;
}

/// A left-turner on its link: the lane it came on in, when, and when it first stood in the pocket.
struct Seen {
    link: LinkId,
    lane: usize,
    at: f64,
    pocket: Option<f64>,
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(6), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let peak = busiest_hour(&city, &macro_d);
    city.demand.starts_at = peak as f64;
    let p = PedestrianDefaults::load(&root)?;
    let meso = meso_city(&city, &meso_d, &macro_d, peak);
    let gr = meso.graph().clone();
    let n = gr.link_count();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    // Each left turn: its link and the link it goes to, by kind of link.
    let mut lefts = HashMap::new();
    for l in 0..n {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            continue;
        }
        for mv in meso.movements(LinkId(l)) {
            if mv.signal.is_some() && turn(&gr, LinkId(l), mv.to) == 0 {
                lefts.insert((l, mv.to.0), usize::from(!edge(link.from)));
            }
        }
    }
    let mut runs: Vec<[Row; 2]> = Vec::new();
    for seed in 1..=seeds {
        let mut rows = [Row::default(); 2];
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        for &k in lefts.values() {
            rows[k].lefts += 1.0;
        }
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let mut seen: HashMap<u64, Seen> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let t = m.time();
            let mut now_on = HashMap::new();
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                let next = next_link(&gr, v);
                if let Some(&(from, Some(planned))) = was.get(&v.id) {
                    if from != l && planned == l {
                        if let Some(&k) = lefts.get(&(from.0, planned.0)) {
                            rows[k].sent += 1.0;
                            if let Some(s) = seen.get(&v.id).filter(|s| s.link == from) {
                                rows[k].came_on[s.lane] += 1.0;
                                if s.lane != 2 {
                                    rows[k].to_pocket += s.pocket.unwrap_or(t) - s.at;
                                }
                            }
                        }
                    }
                }
                if let Some(&k) = next.and_then(|next| lefts.get(&(l.0, next.0))) {
                    let lane = gr.link(l).lanes.iter().position(|&x| x == v.lane).expect("a lane of its link");
                    let s = seen.entry(v.id).or_insert(Seen { link: l, lane, at: t, pocket: None });
                    if s.link != l {
                        *s = Seen { link: l, lane, at: t, pocket: None };
                    }
                    if lane == 2 && s.pocket.is_none() {
                        s.pocket = Some(t);
                    }
                    if v.v < 0.1 {
                        rows[k].standing[lane] += MICRO_STEP;
                    } else {
                        rows[k].moving[lane] += MICRO_STEP;
                    }
                }
                now_on.insert(v.id, (l, next));
            }
            was = now_on;
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let r = c[k];
            let sent = r.sent.max(1e-9);
            println!("    {kn}, {:.0} left turns: sent {:.1}", r.lefts, r.sent);
            for (i, ln) in LANES.iter().enumerate() {
                println!(
                    "      {ln}: seconds a send standing {:.2}, moving {:.2}; sends that came on in it {:.1}",
                    r.standing[i] / sent,
                    r.moving[i] / sent,
                    r.came_on[i]
                );
            }
            let outside = (r.came_on[0] + r.came_on[1]).max(1e-9);
            println!("      mean seconds from coming on outside the pocket to reaching it {:.2}", r.to_pocket / outside);
        }
    };
    println!("{minutes} min; micro's left-turners on the link to their left turn, by lane:");
    let r = runs.len() as f64;
    let mut mean = [Row::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            add(&mut mean[k], &run[k], 1.0 / r);
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
