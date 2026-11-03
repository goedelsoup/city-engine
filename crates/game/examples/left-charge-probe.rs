//! How long each tier's left-turners spend on the link to their left turn, standing and moving,
//! and for meso also charged beyond the line on the link they turn on to, on a link from a gate to
//! a signal or between signals, over route seeds, in the starter city
//! from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds`
//! lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the
//! crossings it has in use, stepped as the link probe steps them. A left turn is a movement with a
//! signal from a link whose end is not at the city's edge on to the link to its left. Micro's
//! left-turners are the vehicles on the link bound for the link the left turn goes to, as their
//! routes have them, standing below 0.1 m/s and moving otherwise, summed over each of its steps
//! times the step, and counted sent as they cross on to that link; meso's are the left movement's
//! vehicles in the link's cells, standing in the cells back from the line while each is past the
//! critical density and moving in the rest, summed over each of its steps times the step, and
//! sent from its log; meso's charged are those it holds reaching speed on the link turned on to,
//! not yet in its cells, that crossed on to it from the left turn's link, summed the same way:
//! the time it charges for a start, slowing or giving way taken beyond the line. Over the run, a tier's vehicle-seconds of left-turners over its sends is,
//! by Little's law, the mean time a left-turner spends on the link, less what the stock on the
//! link at the end leaves uncounted. It prints, for each seed and on the mean over them, by the
//! kind of link, the left turns watched and, for each tier, its sends, its left-turners on a link
//! on the mean over time standing, moving and charged, and the seconds each send spent standing,
//! moving and charged.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-charge-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const TIERS: [&str; 2] = ["micro", "meso"];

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

/// A left turn watched: its link, index, the link it goes to and kind of link.
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    kind: usize,
}

/// By tier: left turns watched, sends, and vehicle-seconds of left-turners standing, moving and
/// charged beyond the line (meso's alone).
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    sent: [f64; 2],
    standing: [f64; 2],
    moving: [f64; 2],
    charged: [f64; 2],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    for t in 0..2 {
        a.sent[t] += b.sent[t] * f;
        a.standing[t] += b.standing[t] * f;
        a.moving[t] += b.moving[t] * f;
        a.charged[t] += b.charged[t] * f;
    }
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
        let critical = meso.flow_density().critical();
        let gr = meso.graph().clone();
        let n = gr.link_count();
        let edge = |j| {
            let q = gr.junction(j).position;
            q[0].min(q[1]) < city.grid.edge - 1e-6
                || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
        };
        let mut lefts = Vec::new();
        for l in 0..n {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                continue;
            }
            for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                if mv.signal.is_some() && turn(&gr, LinkId(l), mv.to) == 0 {
                    lefts.push(Left { link: l, mi, to: mv.to, kind: usize::from(!edge(link.from)) });
                }
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        for x in &lefts {
            rows[x.kind].lefts += 1.0;
        }
        let mut meso_was = vec![0.0; lefts.len()];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    let next = next_link(&gr, v);
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && planned == l {
                            if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                                rows[lefts[w].kind].sent[0] += 1.0;
                            }
                        }
                    }
                    if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                        let r = &mut rows[lefts[w].kind];
                        if v.v < 0.1 {
                            r.standing[0] += MICRO_STEP;
                        } else {
                            r.moving[0] += MICRO_STEP;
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
            let dt = meso.dt();
            for (w, x) in lefts.iter().enumerate() {
                let sent = meso.log().movement_sent[x.link][x.mi];
                let r = &mut rows[x.kind];
                r.sent[1] += sent - meso_was[w];
                meso_was[w] = sent;
                let link = LinkId(x.link);
                r.charged[1] += meso.starting_from(x.to, link) * dt;
                let k = meso.densities(link);
                let mut queue = true;
                for c in (0..k.len()).rev() {
                    queue &= k[c] > critical;
                    let here = meso.cell_vehicles(link, c)[x.mi] * dt;
                    if queue {
                        r.standing[1] += here;
                    } else {
                        r.moving[1] += here;
                    }
                }
            }
        }
        runs.push(rows);
    }
    let seconds = minutes * 60.0;
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            println!("    {kn}: {:.0} left turns", x.lefts);
            for (t, tn) in TIERS.iter().enumerate() {
                let on = x.lefts.max(1.0) * seconds;
                let sent = x.sent[t].max(1e-9);
                println!(
                    "      {tn}: sent {:.1}; on a link on the mean standing {:.3}, moving {:.3}, charged {:.3}; seconds a send standing {:.2}, moving {:.2}, charged {:.2}, all {:.2}",
                    x.sent[t],
                    x.standing[t] / on,
                    x.moving[t] / on,
                    x.charged[t] / on,
                    x.standing[t] / sent,
                    x.moving[t] / sent,
                    x.charged[t] / sent,
                    (x.standing[t] + x.moving[t] + x.charged[t]) / sent
                );
            }
        }
    };
    println!("{minutes} min; each tier's left-turners on the link to their left turn, standing, moving and charged beyond the line:");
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
