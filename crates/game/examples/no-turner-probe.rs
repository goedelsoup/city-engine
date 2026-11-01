//! What micro has on a movement's link when walkers clear and no head stands at the line bound
//! for it, against what meso holds there, in the starter city from empty at the busiest hour over
//! `minutes` of game time (default 60): the lens with walkers and meso alone held for the
//! crossings they have in use, stepped as the link probe steps them. Each time a crossing's
//! walkers clear, every movement it held whose line is green and that no other crossing still
//! holds is a release. On the lens's step its walkers cleared, micro's vehicles on the link bound
//! for the movement, its next leg on to the link the movement goes to, are read, and the one
//! nearest its lane's end names the release: none on the link; a head standing within 10 m of the
//! end of a lane leading on to it, micro's restart; one standing farther back, behind a vehicle
//! bound elsewhere or with none ahead; one moving, within 30 m of its lane's end, within 100 m, or
//! farther; or one on a lane that does not lead on to it. For each, by the kind of link, from a
//! gate to a signal and between signals, and by the way the movement turns, it prints the
//! releases, micro's vehicles on the link bound for the movement, and meso's on the link and in
//! its last cell bound for it as meso steps over the release. A probe; output is evidence about
//! the engine, never about cities.
//!
//!     cargo run --release -p game --example no-turner-probe -- [minutes]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route};
use sim_core::network::{LaneGraph, LinkId};

const STANDING: f64 = 0.1;
const NEAR: f64 = 10.0;
const KINDS: [&str; 2] = ["from a gate to a signal", "between signals"];
const TURNS: [&str; 3] = ["left", "straight on", "right"];
const STATES: [&str; 8] = [
    "none on the link",
    "a head standing at the line",
    "standing farther back behind one bound elsewhere",
    "standing farther back with none ahead",
    "moving within 30 m of the end",
    "moving within 100 m",
    "moving farther back",
    "on a lane not leading on to it",
];

/// By link kind, turn and state: releases, and micro's and meso's vehicles on the link bound for
/// the movement, and meso's in its last cell.
#[derive(Default)]
struct Tally {
    n: [[[usize; 8]; 3]; 2],
    micro: [[[f64; 8]; 3]; 2],
    meso: [[[f64; 8]; 3]; 2],
    meso_last: [[[f64; 8]; 3]; 2],
    meso_n: [[[usize; 8]; 3]; 2],
}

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

/// The state of the movement from `from` on to `to` on micro, and its vehicles on `from` bound
/// for it.
fn state(m: &MicroSim, from: LinkId, to: LinkId) -> (usize, usize) {
    let g = m.graph();
    let bound = |v: &sim_core::micro::Vehicle| match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).is_some_and(|&n| g.lane(n).link == to),
        Route::Follow => false,
    };
    let on: Vec<_> = m.vehicles().iter().filter(|v| g.lane(v.lane).link == from && bound(v)).collect();
    let Some(head) = on.iter().max_by(|a, b| (a.s - g.lane_length(a.lane)).total_cmp(&(b.s - g.lane_length(b.lane)))) else {
        return (0, 0);
    };
    let left = g.lane_length(head.lane) - head.s;
    let s = if !g.successors(head.lane).iter().any(|&n| g.lane(n).link == to) {
        7
    } else if head.v < STANDING {
        let ahead = m.vehicles().iter().filter(|v| v.lane == head.lane && v.s > head.s).min_by(|a, b| a.s.total_cmp(&b.s));
        if left <= NEAR && ahead.is_none() {
            1
        } else if ahead.is_some() {
            2
        } else {
            3
        }
    } else if left <= 30.0 {
        4
    } else if left <= 100.0 {
        5
    } else {
        6
    };
    (s, on.len())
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
    let movements: Vec<Vec<_>> = (0..n).map(|i| meso.movements(LinkId(i)).to_vec()).collect();
    let edge = |j| {
        let q = gr.junction(j).position;
        q[0].min(q[1]) < city.grid.edge - 1e-6
            || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
    };
    let kind = |l: usize| -> Option<usize> {
        let link = gr.link(LinkId(l));
        if edge(link.to) {
            None
        } else if edge(link.from) {
            Some(0)
        } else {
            Some(1)
        }
    };
    let into: Vec<Vec<(usize, usize)>> = (0..n)
        .map(|j| {
            (0..n)
                .flat_map(|i| movements[i].iter().enumerate().filter(|(_, mv)| mv.to.0 == j).map(move |(m, _)| (i, m)).collect::<Vec<_>>())
                .collect()
        })
        .collect();
    let released = |l: usize, at_end: bool| -> Vec<(usize, usize)> {
        if at_end {
            (0..movements[l].len()).map(|m| (l, m)).collect()
        } else {
            into[l].clone()
        }
    };
    // Whether a release counts: its line green, from a gate or between signals, and no crossing
    // still holding it; with its kind and turn.
    let counts = |i: usize, mi: usize, t: f64, walked: &dyn Fn(LinkId, bool) -> bool| -> Option<(usize, usize)> {
        let mv = &movements[i][mi];
        let (k, line) = (kind(i)?, mv.signal?);
        (line.is_green(t) && !walked(LinkId(i), true) && !walked(mv.to, false)).then(|| (k, turn(&gr, LinkId(i), mv.to)))
    };
    let mut tally = Tally::default();
    let (mut micro_was, mut meso_was) = (vec![[false; 2]; n], vec![[false; 2]; n]);
    let mut state_at: HashMap<(usize, usize), usize> = HashMap::new();
    for minute in 1..=minutes as usize {
        let t = minute as f64 * 60.0;
        while g.lens().time() + 1e-9 < t || meso.time() + 1e-9 < t {
            if g.lens().time() + 1e-9 < t && g.lens().time() <= meso.time() + 1e-9 {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                for (l, was) in micro_was.iter_mut().enumerate() {
                    for at_end in [false, true] {
                        let walked = m.crossing_walked(LinkId(l), at_end);
                        if was[usize::from(at_end)] && !walked {
                            for (i, mi) in released(l, at_end) {
                                let Some((k, r)) = counts(i, mi, m.time(), &|l, e| m.crossing_walked(l, e)) else { continue };
                                let (s, on) = state(m, LinkId(i), movements[i][mi].to);
                                tally.n[k][r][s] += 1;
                                tally.micro[k][r][s] += on as f64;
                                state_at.insert((i, mi), s);
                            }
                        }
                        was[usize::from(at_end)] = walked;
                    }
                }
                continue;
            }
            let m = g.lens().micro();
            let now = meso.time();
            let mut fresh = Vec::new();
            for (l, was) in meso_was.iter_mut().enumerate() {
                for at_end in [false, true] {
                    let walked = m.crossing_walked(LinkId(l), at_end);
                    meso.set_crossing_in_use(LinkId(l), at_end, walked);
                    if was[usize::from(at_end)] && !walked {
                        fresh.extend(released(l, at_end));
                    }
                    was[usize::from(at_end)] = walked;
                }
            }
            fresh.sort_unstable();
            fresh.dedup();
            for (i, mi) in fresh {
                let Some((k, r)) = counts(i, mi, now, &|l, e| meso.crossing_walked(l, e)) else { continue };
                let Some(&s) = state_at.get(&(i, mi)) else { continue };
                let link = LinkId(i);
                let last = meso.cell_vehicles(link, meso.densities(link).len() - 1);
                tally.meso_n[k][r][s] += 1;
                tally.meso[k][r][s] += meso.movement_vehicles(link)[mi];
                tally.meso_last[k][r][s] += last.get(mi).copied().unwrap_or(0.0);
            }
            meso.step();
        }
    }
    println!("{minutes} min; releases on a green by micro's vehicles bound for the movement, then micro's on the link bound for it, and meso's on the link and in its last cell, a release:");
    for (k, kn) in KINDS.iter().enumerate() {
        for (r, rn) in TURNS.iter().enumerate() {
            let all: usize = tally.n[k][r].iter().sum();
            if all < 20 {
                continue;
            }
            println!("  {kn}, {rn}: {all}");
            for (s, sn) in STATES.iter().enumerate() {
                let (c, mc) = (tally.n[k][r][s], tally.meso_n[k][r][s].max(1) as f64);
                if c == 0 {
                    continue;
                }
                println!(
                    "    {sn}: {c}; micro {:.2}, meso {:.2} and {:.2} in its last cell",
                    tally.micro[k][r][s] / c as f64,
                    tally.meso[k][r][s] / mc,
                    tally.meso_last[k][r][s] / mc
                );
            }
        }
    }
    Ok(())
}
