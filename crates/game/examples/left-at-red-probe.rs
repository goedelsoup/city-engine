//! Where micro's vehicles still bound for a movement are when its line turns red, on a link from a
//! gate to a signal or between signals, by the way the movement turns, and how each tier's
//! left-turners are sent on in the arrow and in the permissive green, over route seeds, in the
//! starter city from empty at the busiest hour over `minutes` of game time (default 60): for each
//! of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for
//! the crossings it has in use, stepped as the link probe steps them. As the reds-waited probe
//! counts them, a movement's line turns red when, green or amber, it is neither, and micro's
//! vehicles bound for it are those on its link whose route's next leg is on to the link it goes to.
//! Each such vehicle at a red is, in turn: off course, on a lane that does not lead to that link;
//! named by micro's log as waiting to give way at any step since the line last turned green, the
//! log naming none while its line is not green; queued, below 2 m/s; or still driving up. A left
//! turn is in its arrow while every line of the movements it gives way to, by meso's, is red, and
//! permissive while any is green or amber; each tier's left-turners sent on while their line is
//! open are counted by which, micro's as they cross on to the next link and meso's from its log. It
//! prints, for each seed and on the mean over them, by the kind of link and turn, micro's vehicles
//! at each red by where they are, and for left turns each tier's vehicles sent on in each green's
//! arrow and permissive part. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-at-red-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const PLACES: [&str; 4] = ["off course", "gave way in the green", "queued", "driving up"];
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

fn open(s: &StopLine, t: f64) -> bool {
    s.is_green(t) || s.is_amber(t)
}

/// One seed's run, by kind of link and turn: reds, micro's vehicles bound for the movement at
/// them by where they are, greens, and each tier's vehicles sent on in the arrow and permissive.
#[derive(Default, Clone, Copy)]
struct Row {
    reds: f64,
    at_red: [f64; 4],
    greens: f64,
    micro_sent: [f64; 2],
    meso_sent: [f64; 2],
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
        // Each signalled movement out of a link from a gate or between signals: its link, index,
        // the link it goes to, its line, kind, turn and the lines it gives way to.
        let mut watched = Vec::new();
        for l in 0..n {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                continue;
            }
            let k = usize::from(!edge(link.from));
            for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                if let Some(line) = mv.signal {
                    let opposed: Vec<StopLine> = mv.yields.as_ref().map_or(Vec::new(), |y| {
                        y.to.iter().filter_map(|&(a, b)| meso.movements(a).iter().find(|o| o.to == b).and_then(|o| o.signal)).collect()
                    });
                    watched.push((l, mi, mv.to, line, k, turn(&gr, LinkId(l), mv.to), opposed));
                }
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = watched.iter().enumerate().map(|(w, x)| ((x.0, x.2 .0), w)).collect();
        let mut rows = [[Row::default(); 3]; 2];
        let mut was_open = vec![false; watched.len()];
        // When each movement's line last turned green, and when micro's log last named each vehicle
        // waiting to give way.
        let mut opened = vec![0.0; watched.len()];
        let mut named: HashMap<u64, f64> = HashMap::new();
        // Each micro vehicle's link and the next its route took, on the step before.
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let mut meso_was = vec![0.0; watched.len()];
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let mut turned = vec![false; watched.len()];
                for (w, x) in watched.iter().enumerate() {
                    let o = open(&x.3, now);
                    turned[w] = was_open[w] && !o;
                    if turned[w] {
                        rows[x.4][x.5].reds += 1.0;
                    }
                    if o && !was_open[w] {
                        rows[x.4][x.5].greens += 1.0;
                        opened[w] = now;
                    }
                    was_open[w] = o;
                }
                for &(id, _) in m.giving_way() {
                    named.insert(id, now);
                }
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if let Some(&w) = by_pair.get(&(from.0, planned.0)).filter(|_| from != l && planned == l) {
                            let x = &watched[w];
                            if x.5 == 0 {
                                let permissive = x.6.iter().any(|s| open(s, now));
                                rows[x.4][x.5].micro_sent[usize::from(permissive)] += 1.0;
                            }
                        }
                    }
                    let next = match v.route() {
                        Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                        Route::Follow => None,
                    };
                    if let Some(&w) = next.and_then(|to| by_pair.get(&(l.0, to.0))) {
                        if turned[w] {
                            let to = watched[w].2;
                            let place = if !gr.successors(v.lane).iter().any(|&x| gr.lane(x).link == to) {
                                0
                            } else if named.get(&v.id).is_some_and(|&at| at >= opened[w]) {
                                1
                            } else if v.v < QUEUED {
                                2
                            } else {
                                3
                            };
                            rows[watched[w].4][watched[w].5].at_red[place] += 1.0;
                        }
                    }
                    now_on.insert(v.id, (l, next));
                }
                was = now_on;
                continue;
            }
            let m = g.lens().micro();
            for l in 0..n {
                for at_end in [false, true] {
                    meso.set_crossing_in_use(LinkId(l), at_end, m.crossing_walked(LinkId(l), at_end));
                }
            }
            meso.step();
            let now = meso.time();
            for (w, x) in watched.iter().enumerate() {
                if x.5 != 0 {
                    continue;
                }
                let s = meso.log().movement_sent[x.0][x.1];
                let permissive = x.6.iter().any(|o| open(o, now));
                rows[x.4][x.5].meso_sent[usize::from(permissive)] += s - meso_was[w];
                meso_was[w] = s;
            }
        }
        runs.push(rows);
    }
    let show = |c: &[[Row; 3]; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            for (r, rn) in TURNS.iter().enumerate() {
                let x = c[k][r];
                let reds = x.reds.max(1.0);
                let parts: Vec<String> = PLACES.iter().zip(x.at_red).map(|(pn, q)| format!("{pn} {:.3}", q / reds)).collect();
                println!(
                    "    {kn}, {rn}: {:.0} reds, at each {:.3} bound for it: {}",
                    x.reds,
                    x.at_red.iter().sum::<f64>() / reds,
                    parts.join(", ")
                );
                if r == 0 {
                    let gs = x.greens.max(1.0);
                    println!(
                        "      sent on in each of {:.0} greens: micro {:.3} in the arrow and {:.3} permissive, meso {:.3} and {:.3}",
                        x.greens,
                        x.micro_sent[0] / gs,
                        x.micro_sent[1] / gs,
                        x.meso_sent[0] / gs,
                        x.meso_sent[1] / gs
                    );
                }
            }
        }
    };
    println!("{minutes} min; micro's vehicles bound for a movement at each red of its line, by where they are, and left-turners sent on in each green:");
    let r = runs.len() as f64;
    let mut mean = [[Row::default(); 3]; 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            for t in 0..3 {
                let (a, b) = (&mut mean[k][t], run[k][t]);
                a.reds += b.reds / r;
                a.greens += b.greens / r;
                for q in 0..4 {
                    a.at_red[q] += b.at_red[q] / r;
                }
                for q in 0..2 {
                    a.micro_sent[q] += b.micro_sent[q] / r;
                    a.meso_sent[q] += b.meso_sent[q] / r;
                }
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
