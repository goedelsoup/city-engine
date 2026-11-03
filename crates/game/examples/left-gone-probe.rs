//! Where micro's left-turners that leave their link some other way go, on a link from a gate to a
//! signal or between signals, over route seeds, in the starter city from empty at the busiest
//! hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1
//! (default 6), the lens with walkers and meso alone held for the crossings it has in use,
//! stepped as the link probe steps them, with micro's yield-on-amber trials off. Left turns and
//! left-turners are the left-hour-account probe's. A left-turner is followed until it leaves the
//! link: sent if on to the left turn's link; else, if on to another link, by the turn it took
//! instead and whether the lane it crossed from leads on to the left turn's link; else gone from
//! the run. A left-turner whose next leg changes while still on the link is counted as planned
//! afresh there. It prints, for each seed and on the mean over them, by the kind of link, the left
//! turns watched and, a left turn, the left-turners come on, sent, held at the end bound for it or
//! for another, taken straight on or right from a lane leading left or not, gone from the run, and
//! planned afresh on the link.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-gone-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, Vehicle};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];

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

/// A left turn watched: its link, the link it goes to, and kind of link.
struct Left {
    link: usize,
    to: LinkId,
    kind: usize,
}

/// By kind of link, a left turn's left-turners: come on, sent, held at the end bound for it and
/// for another, taken instead straight on and right from a lane leading left `[.][0]` or not
/// `[.][1]`, gone from the run, and planned afresh on the link.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    came: f64,
    sent: f64,
    held: f64,
    held_other: f64,
    straight: [f64; 2],
    right: [f64; 2],
    gone: f64,
    afresh: f64,
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    a.came += b.came * f;
    a.sent += b.sent * f;
    a.held += b.held * f;
    a.held_other += b.held_other * f;
    a.gone += b.gone * f;
    a.afresh += b.afresh * f;
    for i in 0..2 {
        a.straight[i] += b.straight[i] * f;
        a.right[i] += b.right[i] * f;
    }
}

/// A left-turner followed: the left turn, its lane when last seen, and whether it was planned
/// afresh.
struct Follow {
    w: usize,
    lane: LaneId,
    afresh: bool,
}

/// Whether `lane` leads on to a lane of `to`.
fn leads(g: &LaneGraph, lane: LaneId, to: LinkId) -> bool {
    g.successors(lane).iter().any(|&s| g.lane(s).link == to)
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
        let mut lefts = Vec::new();
        for l in 0..n {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                continue;
            }
            for mv in meso.movements(LinkId(l)) {
                if mv.signal.is_none() || turn(&gr, LinkId(l), mv.to) != 0 {
                    continue;
                }
                lefts.push(Left { link: l, to: mv.to, kind: usize::from(!edge(link.from)) });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        for x in &lefts {
            rows[x.kind].lefts += 1.0;
        }
        // Left-turners still on the link they came on bound left, and those already counted.
        let mut on: HashMap<u64, Follow> = HashMap::new();
        let mut seen: std::collections::HashSet<(u64, usize)> = std::collections::HashSet::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now: HashMap<u64, &Vehicle> = m.vehicles().iter().map(|v| (v.id, v)).collect();
                on.retain(|id, f| {
                    let x = &lefts[f.w];
                    let r = &mut rows[x.kind];
                    let Some(v) = now.get(id) else {
                        r.gone += 1.0;
                        return false;
                    };
                    let l = gr.lane(v.lane).link;
                    if l.0 == x.link {
                        if !f.afresh && next_link(&gr, v) != Some(x.to) {
                            f.afresh = true;
                            r.afresh += 1.0;
                        }
                        f.lane = v.lane;
                        return true;
                    }
                    if l == x.to {
                        r.sent += 1.0;
                    } else {
                        let i = usize::from(!leads(&gr, f.lane, x.to));
                        if turn(&gr, LinkId(x.link), l) == 1 {
                            r.straight[i] += 1.0;
                        } else {
                            r.right[i] += 1.0;
                        }
                    }
                    false
                });
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&w) = next_link(&gr, v).and_then(|next| by_pair.get(&(l.0, next.0))) {
                        if seen.insert((v.id, w)) {
                            rows[lefts[w].kind].came += 1.0;
                            on.insert(v.id, Follow { w, lane: v.lane, afresh: false });
                        }
                    }
                }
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
        for f in on.values() {
            let r = &mut rows[lefts[f.w].kind];
            if f.afresh {
                r.held_other += 1.0;
            } else {
                r.held += 1.0;
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let d = x.lefts.max(1.0);
            println!("    {kn}: {:.0} left turns", x.lefts);
            println!(
                "      came on {:.2}, sent {:.2}, held at the end bound for it {:.2}, for another {:.2}, gone from the run {:.2}",
                x.came / d,
                x.sent / d,
                x.held / d,
                x.held_other / d,
                x.gone / d
            );
            println!(
                "      taken instead straight on from a lane leading left {:.2}, not {:.2}; right from a lane leading left {:.2}, not {:.2}",
                x.straight[0] / d,
                x.straight[1] / d,
                x.right[0] / d,
                x.right[1] / d
            );
            println!("      planned afresh on the link {:.2}", x.afresh / d);
        }
    };
    println!("{minutes} min; where micro's left-turners go, a left turn:");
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
