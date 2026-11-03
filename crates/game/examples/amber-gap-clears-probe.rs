//! When the gap of micro's left-turner standing at the head of its left turn clears, once the
//! amber of its own line has come on, permissive with both crossings free, with micro's
//! yield-on-amber trials off, on a link from a gate to a signal or between signals, over route
//! seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default
//! 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, micro
//! alone. Left turns, their states, the ambers watched and their heads are the amber-head-window
//! probe's. For each amber whose head stands below 2 m/s as it comes on, it follows that head
//! while it is still the head and notes the seconds since the green's end at which both its yield
//! margins are first clear: within the stop decision's δ, from δ to 3 s, from 3 s to the amber's
//! end, in the all-red after it, or not by the all-red's end; or the head is gone first. It
//! prints, for each seed and on the mean over them, by the kind of link, the left turns watched,
//! the ambers with a standing head a left turn, the head's mean distance to its line, and the
//! share of those ambers in each class.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example amber-gap-clears-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const WHEN: [&str; 6] = ["within δ", "δ to 3 s", "3 s to the amber's end", "in the all-red", "not by the all-red's end", "head gone first"];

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

fn open(s: &StopLine, t: f64) -> bool {
    s.is_green(t) || s.is_amber(t)
}

/// A left turn watched: its link, the link it goes to, its line, kind of link, and the
/// lines of the movements it gives way to.
struct Left {
    link: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    opposed: Vec<StopLine>,
}

impl Left {
    /// The state of the left turn at `t`, by `walked(link, at_end)` for its crossings.
    fn state(&self, t: f64, walked: impl Fn(LinkId, bool) -> bool) -> usize {
        if !open(&self.line, t) {
            0
        } else if !self.opposed.iter().any(|o| open(o, t)) {
            1
        } else if walked(LinkId(self.link), true) || walked(self.to, false) {
            2
        } else if self.line.is_amber(t) {
            4
        } else {
            3
        }
    }
}

/// By kind of link: left turns watched, and the ambers with a standing head, its distance to
/// its line summed, and those ambers by when its gap first clears.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    ambers: f64,
    dist: f64,
    when: [f64; 6],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    a.ambers += b.ambers * f;
    a.dist += b.dist * f;
    for c in 0..6 {
        a.when[c] += b.when[c] * f;
    }
}

fn clear_at(m: &MicroSim, v: &Vehicle, dist: f64) -> bool {
    match (m.yield_margins(v.lane, dist, v.v), m.yields_to(v.lane)) {
        (Some((gap, headway)), Some((_, ga))) => gap >= ga.critical_gap && headway >= ga.turn_headway,
        _ => false,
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
    let stop = meso_d.amber.1;
    let (amber, all_red) = (city.signals.amber, city.signals.all_red);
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
        let meso = meso_city(&city, &meso_d, &macro_d, peak);
        let gr = meso.graph().clone();
        let n = gr.link_count();
        let edge = |j| {
            let q = gr.junction(j).position;
            q[0].min(q[1]) < city.grid.edge - 1e-6
                || q[0].max(q[1]) > city.grid.edge + (city.grid.columns.max(city.grid.rows) - 1) as f64 * city.grid.block + 1e-6
        };
        let mut lefts = Vec::new();
        let mut cells = Vec::new();
        for l in 0..n {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                continue;
            }
            for mv in meso.movements(LinkId(l)) {
                let Some(line) = mv.signal else { continue };
                if turn(&gr, LinkId(l), mv.to) != 0 {
                    continue;
                }
                let opposed = mv.yields.as_ref().map_or(Vec::new(), |y| {
                    y.to.iter().filter_map(|&(a, b)| meso.movements(a).iter().find(|o| o.to == b)?.signal).collect()
                });
                let kind = usize::from(!edge(link.from));
                lefts.push(Left { link: l, to: mv.to, line, kind, opposed });
                cells.push(meso.cell_length(LinkId(l)));
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        for x in &lefts {
            rows[x.kind].lefts += 1.0;
        }
        let mut amber_was = vec![false; lefts.len()];
        // For each left turn, the standing head being followed.
        let mut followed: Vec<Option<u64>> = vec![None; lefts.len()];
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let now = m.time();
            let mut head: Vec<Option<(f64, &Vehicle)>> = vec![None; lefts.len()];
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                if let Some(&w) = next_link(&gr, v).and_then(|next| by_pair.get(&(l.0, next.0))) {
                    let dist = gr.lane_length(v.lane) - v.s;
                    if dist < cells[w] && head[w].is_none_or(|(d, _)| dist < d) {
                        head[w] = Some((dist, v));
                    }
                }
            }
            for (w, x) in lefts.iter().enumerate() {
                let r = &mut rows[x.kind];
                let is_amber = x.line.is_amber(now);
                if is_amber && !amber_was[w] && x.state(now, |l, e| m.crossing_walked(l, e)) == 4 {
                    if let Some((dist, v)) = head[w].filter(|(_, v)| v.v < 2.0) {
                        r.ambers += 1.0;
                        r.dist += dist;
                        followed[w] = Some(v.id);
                    }
                }
                amber_was[w] = is_amber;
                let Some(id) = followed[w] else { continue };
                let since = x.line.since_green_end(now);
                let class = match head[w] {
                    _ if x.line.is_green(now) || since >= amber + all_red => Some(4),
                    Some((dist, v)) if v.id == id => clear_at(m, v, dist).then_some({
                        if since < stop.reaction {
                            0
                        } else if since < 3.0 {
                            1
                        } else if since < amber {
                            2
                        } else {
                            3
                        }
                    }),
                    _ => Some(5),
                };
                if let Some(c) = class {
                    r.when[c] += 1.0;
                    followed[w] = None;
                }
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let a = x.ambers.max(1e-9);
            println!(
                "    {kn}: {:.0} left turns, ambers with a standing head a left turn {:.2}, its distance to its line {:.2} m",
                x.lefts,
                x.ambers / x.lefts.max(1.0),
                x.dist / a
            );
            for (c, cn) in WHEN.iter().enumerate() {
                println!("      {cn}: {:.3}", x.when[c] / a);
            }
        }
    };
    println!(
        "{minutes} min; when micro's standing left-turn head's gap first clears after its own amber comes on; δ {:.2} s, amber {amber} s, all-red {all_red} s:",
        stop.reaction
    );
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
