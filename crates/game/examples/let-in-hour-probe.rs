//! How each tier's left turn accounts for its left-turners over the hour when micro's vehicles are
//! let in, on a link from a gate to a signal or between signals, over route seeds, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): for each of
//! `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers and meso alone
//! held for the crossings it has in use, stepped as the link probe steps them. The plans are the
//! trials off, and letting in, an off-by-default trial in which the nearest vehicle wholly behind
//! one refused a lane nearer its course holds back from its rear while it comfortably can. Left turns are
//! the left-amber-sends probe's. Micro's left-turners come on when first seen on the link with
//! their next leg on to the left turn's link, are sent when they go on to it, and are held if
//! still on the link so bound at the end; the rest came on bound for it and left the link some
//! other way. Meso's are sent as its movement's log has it and held as its vehicles on the link
//! bound for the movement at the end; it comes on to what it sends and holds, as the link starts
//! empty, less any still reaching speed and bound for none. Micro's log gives its missed turns,
//! lane changes, conflicts under 1 s of post-encroachment time, smallest gap and hardest braking.
//! It prints, for each seed and on the mean over them, by plan, those, and by the kind of link,
//! the left turns watched and, for each tier, a left turn's left-turners come on, sent, held at
//! the end and, for micro, gone otherwise.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example let-in-hour-probe -- [minutes] [seeds]

use std::collections::{HashMap, HashSet};

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const PLANS: [&str; 2] = ["trials off", "letting in"];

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

/// A left turn watched: its link, index, the link it goes to, and kind of link.
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    kind: usize,
}

/// By kind of link: left turns watched, and by tier left-turners come on, sent, held at the end,
/// and, for micro, gone otherwise; and over the run, kept in the row from a gate, micro's missed
/// turns, lane changes, conflicts under 1 s, smallest gap and hardest braking.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    came: [f64; 2],
    sent: [f64; 2],
    held: [f64; 2],
    other: f64,
    missed: f64,
    changes: f64,
    conflicts: f64,
    min_gap: f64,
    max_braking: f64,
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    a.other += b.other * f;
    a.missed += b.missed * f;
    a.changes += b.changes * f;
    a.conflicts += b.conflicts * f;
    a.min_gap += b.min_gap * f;
    a.max_braking += b.max_braking * f;
    for t in 0..2 {
        a.came[t] += b.came[t] * f;
        a.sent[t] += b.sent[t] * f;
        a.held[t] += b.held[t] * f;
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
        let mut by_plan = [[Row::default(); 2]; 2];
        for (plan, out) in by_plan.iter_mut().enumerate() {
            let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
            g.set_let_in(plan == 1);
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
            let mut lefts = Vec::new();
            for l in 0..n {
                let link = gr.link(LinkId(l));
                if edge(link.to) {
                    continue;
                }
                for (mi, mv) in meso.movements(LinkId(l)).iter().enumerate() {
                    if mv.signal.is_none() || turn(&gr, LinkId(l), mv.to) != 0 {
                        continue;
                    }
                    lefts.push(Left { link: l, mi, to: mv.to, kind: usize::from(!edge(link.from)) });
                }
            }
            let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
            let mut rows = [Row::default(); 2];
            for x in &lefts {
                rows[x.kind].lefts += 1.0;
            }
            // Micro's vehicles counted as come on, by the left turn they came on bound for.
            let mut came: HashSet<(u64, usize)> = HashSet::new();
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
                            if came.insert((v.id, w)) {
                                rows[lefts[w].kind].came[0] += 1.0;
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
            }
            for v in g.lens().micro().vehicles() {
                let l = gr.lane(v.lane).link;
                if let Some(&w) = next_link(&gr, v).and_then(|next| by_pair.get(&(l.0, next.0))) {
                    rows[lefts[w].kind].held[0] += 1.0;
                }
            }
            for x in &lefts {
                let r = &mut rows[x.kind];
                let (sent, held) = (meso.log().movement_sent[x.link][x.mi], meso.movement_vehicles(LinkId(x.link))[x.mi]);
                r.sent[1] += sent;
                r.held[1] += held;
                r.came[1] += sent + held;
            }
            for r in &mut rows {
                r.other = r.came[0] - r.sent[0] - r.held[0];
            }
            let log = g.lens().micro().log();
            let r = &mut rows[0];
            r.missed = log.missed as f64;
            r.changes = log.lane_changes as f64;
            r.conflicts = log.conflicts.iter().filter(|c| c.pet < 1.0).count() as f64;
            r.min_gap = log.min_gap;
            r.max_braking = log.max_braking;
            *out = rows;
        }
        runs.push(by_plan);
    }
    let show = |c: &[[Row; 2]; 2]| {
        for (pi, pn) in PLANS.iter().enumerate() {
            let o = c[pi][0];
            println!(
            "   {pn}: micro missed {:.1}, lane changes {:.1}, conflicts under 1 s {:.1}, smallest gap {:.2} m, hardest braking {:.2} m/s²",
            o.missed, o.changes, o.conflicts, o.min_gap, o.max_braking
        );
            for (k, kn) in KINDS.iter().enumerate() {
                let x = c[pi][k];
                let lefts = x.lefts.max(1.0);
                println!("    {kn}: {:.0} left turns", x.lefts);
                println!(
                    "      micro: came on {:.2}, sent {:.2}, held at the end {:.2}, gone otherwise {:.2}",
                    x.came[0] / lefts,
                    x.sent[0] / lefts,
                    x.held[0] / lefts,
                    x.other / lefts
                );
                println!(
                    "      meso: came on {:.2}, sent {:.2}, held at the end {:.2}",
                    x.came[1] / lefts,
                    x.sent[1] / lefts,
                    x.held[1] / lefts
                );
            }
        }
    };
    println!("{minutes} min; each tier's left-turners over the hour, a left turn:");
    let r = runs.len() as f64;
    let mut mean = [[Row::default(); 2]; 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for p in 0..2 {
            for k in 0..2 {
                add(&mut mean[p][k], &run[p][k], 1.0 / r);
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
