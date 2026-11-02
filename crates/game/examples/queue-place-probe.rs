//! Where micro's vehicles queue on a link from a gate to a signal or between signals, by the way
//! they turn off it, over route seeds, in the starter city from empty at the busiest hour over
//! `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6),
//! the lens with walkers and meso alone held for the crossings it has in use, stepped as the link
//! probe steps them. A vehicle is queued on a step while its speed is below 2 m/s, as the queue-
//! time probe counts it, and its queued seconds are summed by the way it turns off its link, by the
//! next leg its route takes, into where it is: off course, on a lane that does not lead to its next
//! link; on course at a line that is red; on course and named by micro's log as waiting to give
//! way; on course and named as held for walkers; or on course with its line green or amber and none
//! of these, behind others. Each is over the vehicles sent on by that turn, counted as the turn-
//! time probe counts them. It prints, for each seed and on the mean over them, the seconds each by
//! the kind of link and turn and where they were queued. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example queue-place-probe -- [minutes] [seeds]

use std::collections::{HashMap, HashSet};

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const PLACES: [&str; 5] = ["off course", "at red", "giving way", "held for walkers", "behind others"];
/// Below this speed, m/s, a micro vehicle counts as queued.
const QUEUED: f64 = 2.0;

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

/// One seed's run, by kind of link and turn: queued seconds by place, and vehicles sent on.
#[derive(Default, Clone, Copy)]
struct Row {
    queued: [f64; 5],
    sent: f64,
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
    if !p.meso_holds {
        return Err("meso-walker-holds does not hand meso the crossings".into());
    }
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
        let gr = meso.graph().clone();
        let n = gr.link_count();
        let edge = |j| {
            let q = gr.junction(j).position;
            q[0].min(q[1]) < city.grid.edge - 1e-6
                || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
        };
        // Each link's kind: 0 from a gate to a signal, 1 between signals, 2 to a gate.
        let kind: Vec<usize> = (0..n)
            .map(|l| {
                let link = gr.link(LinkId(l));
                if edge(link.to) {
                    2
                } else {
                    usize::from(!edge(link.from))
                }
            })
            .collect();
        let mut rows = [[Row::default(); 3]; 2];
        // Each vehicle's link and the next its route took, on the step before.
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let t = m.time();
                let giving: HashSet<u64> = m.giving_way().iter().map(|&(id, _)| id).collect();
                let held: HashSet<u64> = m.held_for_walkers().iter().copied().collect();
                let mut now = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && kind[from.0] < 2 {
                            rows[kind[from.0]][turn(&gr, from, planned)].sent += 1.0;
                        }
                    }
                    let next = match v.route() {
                        Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                        Route::Follow => None,
                    };
                    if let Some(to) = next.filter(|_| kind[l.0] < 2 && v.v < QUEUED) {
                        let on = gr.successors(v.lane).iter().any(|&x| gr.lane(x).link == to);
                        let place = if !on {
                            0
                        } else if m.stop_line(v.lane).is_some_and(|s| s.is_red(t)) {
                            1
                        } else if giving.contains(&v.id) {
                            2
                        } else if held.contains(&v.id) {
                            3
                        } else {
                            4
                        };
                        rows[kind[l.0]][turn(&gr, l, to)].queued[place] += MICRO_STEP;
                    }
                    now.insert(v.id, (l, next));
                }
                was = now;
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            meso.step();
        }
        runs.push(rows);
    }
    let show = |c: &[[Row; 3]; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            for (r, rn) in TURNS.iter().enumerate() {
                let x = c[k][r];
                let d = x.sent.max(1.0);
                let parts: Vec<String> = PLACES.iter().zip(x.queued).map(|(pn, q)| format!("{pn} {:.2}", q / d)).collect();
                println!(
                    "    {kn}, {rn}: queued {:.2} s each over {:.1} sent on; {}",
                    x.queued.iter().sum::<f64>() / d,
                    x.sent,
                    parts.join(", ")
                );
            }
        }
    };
    println!(
        "{minutes} min; micro's queued seconds each on links of each kind by the way its vehicles turn off them, by where they queued:"
    );
    let r = runs.len() as f64;
    let mut mean = [[Row::default(); 3]; 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            for t in 0..3 {
                mean[k][t].sent += run[k][t].sent / r;
                for q in 0..5 {
                    mean[k][t].queued[q] += run[k][t].queued[q] / r;
                }
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
