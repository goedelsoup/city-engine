//! How many reds of their movement's line micro's vehicles wait through on a link from a gate to a
//! signal or between signals, by the way the movement turns, over route seeds, and how many
//! vehicles each tier still has bound for a movement when its line turns red, in the starter city
//! from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds`
//! lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings
//! it has in use, stepped as the link probe steps them. As the greens-waited probe counts it, a
//! vehicle waits through a red when its movement's line, green or amber, turns red while the
//! vehicle is on the link bound for it, the movement it is bound for being the one to the next leg
//! its route took when it came on; it is counted when it leaves the link by that movement. At each
//! such turn to red, micro's vehicles on the link bound for the movement are counted, and meso's
//! held in the link's cells for it. It prints, for each seed and on the mean over them, by the kind
//! of link and turn, the shares of micro's vehicles that waited through none, one, two, and three
//! or more reds, their mean seconds on the link, and each tier's vehicles left bound for the
//! movement at each red, in all and on each of its lanes. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example reds-waited-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::Route;
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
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

/// The movement a micro vehicle is bound for, when it came on and the reds it has waited through.
type Bound = (usize, f64, usize);

/// One seed's run, by kind of link and turn: micro's vehicles left by reds waited through, their
/// seconds on the link, and each tier's vehicles left bound for the movement at its reds.
#[derive(Default, Clone, Copy)]
struct Row {
    waited: [f64; 4],
    seconds: f64,
    reds: f64,
    micro_left: f64,
    meso_left: f64,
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
    // Each kind and turn's movements and their lanes; the same each seed.
    let mut lanes: [[(f64, f64); 3]; 2] = [[(0.0, 0.0); 3]; 2];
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
        // the link it goes to, its line, kind and turn.
        let mut watched = Vec::new();
        lanes = [[(0.0, 0.0); 3]; 2];
        for l in 0..n {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                continue;
            }
            let k = usize::from(!edge(link.from));
            for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                if let Some(line) = mv.signal {
                    let r = turn(&gr, LinkId(l), mv.to);
                    watched.push((l, mi, mv.to, line, k, r));
                    lanes[k][r].0 += 1.0;
                    lanes[k][r].1 += mv.lanes as f64;
                }
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = watched.iter().enumerate().map(|(w, x)| ((x.0, x.2 .0), w)).collect();
        let mut rows = [[Row::default(); 3]; 2];
        // Whether each movement's line was open, at micro's last step and meso's.
        let (mut micro_open, mut meso_open) = (vec![false; watched.len()], vec![false; watched.len()]);
        // Each micro vehicle's link, and the movement it is bound for, when it came on and the
        // reds it has waited through.
        let mut on: HashMap<u64, (LinkId, Option<Bound>)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let mut turned = vec![false; watched.len()];
                for (w, x) in watched.iter().enumerate() {
                    let open = x.3.is_green(now) || x.3.is_amber(now);
                    turned[w] = micro_open[w] && !open;
                    if turned[w] {
                        rows[x.4][x.5].reds += 1.0;
                    }
                    micro_open[w] = open;
                }
                let mut next = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let before = on.get(&v.id).copied();
                    if let Some((from, Some((w, at, waited)))) = before {
                        if from != l && watched[w].2 == l {
                            let x = &mut rows[watched[w].4][watched[w].5];
                            x.waited[waited.min(3)] += 1.0;
                            x.seconds += now - at;
                        }
                    }
                    let entry = match before {
                        Some((from, e)) if from == l => e,
                        _ => {
                            let to = match v.route() {
                                Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                                Route::Follow => None,
                            };
                            to.and_then(|to| by_pair.get(&(l.0, to.0))).map(|&w| (w, now, 0))
                        }
                    };
                    let entry = entry.map(|(w, at, waited)| {
                        if turned[w] {
                            rows[watched[w].4][watched[w].5].micro_left += 1.0;
                            (w, at, waited + 1)
                        } else {
                            (w, at, waited)
                        }
                    });
                    next.insert(v.id, (l, entry));
                }
                on = next;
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
                let open = x.3.is_green(now) || x.3.is_amber(now);
                if meso_open[w] && !open {
                    rows[x.4][x.5].meso_left += meso.movement_vehicles(LinkId(x.0))[x.1];
                }
                meso_open[w] = open;
            }
        }
        runs.push(rows);
    }
    let show = |c: &[[Row; 3]; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            for (r, rn) in TURNS.iter().enumerate() {
                let x = c[k][r];
                let left: f64 = x.waited.iter().sum::<f64>().max(1.0);
                // A movement's lanes.
                let (reds, per) = (x.reds.max(1.0), lanes[k][r].1 / lanes[k][r].0.max(1.0));
                println!(
                    "    {kn}, {rn}: micro's {:.1} left after none {:.3}, one {:.3}, two {:.3}, three or more {:.3}, {:.2} s on the link; at each red micro has {:.2} left bound for it, meso {:.2}; on a lane {:.2} and {:.2}",
                    x.waited.iter().sum::<f64>(),
                    x.waited[0] / left,
                    x.waited[1] / left,
                    x.waited[2] / left,
                    x.waited[3] / left,
                    x.seconds / left,
                    x.micro_left / reds,
                    x.meso_left / reds,
                    x.micro_left / reds / per,
                    x.meso_left / reds / per
                );
            }
        }
    };
    println!("{minutes} min; micro's vehicles by the reds of their movement's line they waited through, and each tier's vehicles left bound for it at each red:");
    let r = runs.len() as f64;
    let mut mean = [[Row::default(); 3]; 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            for t in 0..3 {
                let (a, b) = (&mut mean[k][t], run[k][t]);
                for q in 0..4 {
                    a.waited[q] += b.waited[q] / r;
                }
                a.seconds += b.seconds / r;
                a.reds += b.reds / r;
                a.micro_left += b.micro_left / r;
                a.meso_left += b.meso_left / r;
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
