//! What ends micro's left-turner's spells standing at the head of its left turn with its gap clear,
//! and how it moves off in them, in the permissive part of its green with both crossings free, on a
//! link from a gate to a signal or between signals, over route seeds, in the starter city from
//! empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens
//! route seeds from 1 (default 6), the lens with walkers. Left turns, their states, a left turn's
//! head and its gap clear are the left-clear-head probe's, and so is a spell, the run of steps one
//! left-turner spends within 8 m of its line below 2 m/s with its gap clear. A spell ends as the
//! left-turner reaches 2 m/s, as its gap or headway closes, as the part ends, or otherwise. Over
//! its steps the probe takes the left-turner's speed gained a second, and the share of them micro
//! has it on its free start. It prints, for each seed and on the mean over them, by the kind of
//! link, the spells a left turn, their mean length, the share of them ending each way and their
//! mean length so, the speed gained a second, and the share of steps on a free start. A probe;
//! output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-spell-end-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{MicroSim, Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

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

fn open(s: &StopLine, t: f64) -> bool {
    s.is_green(t) || s.is_amber(t)
}

/// A left turn watched: its link, the link it goes to, its line, kind of link, its cell
/// length, and the lines of the movements it gives way to.
struct Left {
    link: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    cell: f64,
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
        } else {
            3
        }
    }
}

/// How a spell ends: the left-turner moving off, its gap or headway closing, the part ending,
/// or otherwise.
const ENDS: [&str; 4] = ["moves off", "gap or headway closes", "part ends", "otherwise"];

/// Spells of one start, green or amber: by how they end the spells and their seconds, and over
/// their steps the seconds, the speed gained, and the seconds on a free start.
#[derive(Default, Clone, Copy)]
struct Spells {
    spells: [f64; 4],
    spell_seconds: [f64; 4],
    steps: f64,
    gained: f64,
    free: f64,
}

/// By kind of link: left turns watched and spells begun on green and on amber.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    by: [Spells; 2],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    for (x, y) in a.by.iter_mut().zip(&b.by) {
        for e in 0..4 {
            x.spells[e] += y.spells[e] * f;
            x.spell_seconds[e] += y.spell_seconds[e] * f;
        }
        x.steps += y.steps * f;
        x.gained += y.gained * f;
        x.free += y.free * f;
    }
}

/// Whether neither the gap nor the headway is short for `v`, `dist` short of its lane's end.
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
                lefts.push(Left { link: l, to: mv.to, line, kind, cell: meso.cell_length(LinkId(l)), opposed });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        for x in &lefts {
            rows[x.kind].lefts += 1.0;
        }
        // For each left turn, the left-turner in a spell, its seconds so far, its speed as the
        // step began, and whether the spell began on amber.
        let mut spell: Vec<Option<(u64, f64, f64, usize)>> = vec![None; lefts.len()];
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let mut head: Vec<Option<(f64, &Vehicle)>> = vec![None; lefts.len()];
            for v in m.vehicles() {
                let l = gr.lane(v.lane).link;
                if let Some(&w) = next_link(&gr, v).and_then(|next| by_pair.get(&(l.0, next.0))) {
                    let dist = gr.lane_length(v.lane) - v.s;
                    if dist < lefts[w].cell && head[w].is_none_or(|(d, _)| dist < d) {
                        head[w] = Some((dist, v));
                    }
                }
            }
            let now = m.time();
            for (w, x) in lefts.iter().enumerate() {
                let row = &mut rows[x.kind];
                let part = x.state(now, |l, e| m.crossing_walked(l, e)) == 3;
                if let Some((id, t, v0, b)) = spell[w] {
                    let r = &mut row.by[b];
                    let same = m.vehicle(id);
                    let ended = match same {
                        _ if !part => Some(2),
                        Some(v) if v.v >= 2.0 => Some(0),
                        Some(v) if !clear_at(m, v, gr.lane_length(v.lane) - v.s) => Some(1),
                        Some(v) if head[w].is_some_and(|(_, h)| h.id == id) && gr.lane_length(v.lane) - v.s < 8.0 => None,
                        _ => Some(3),
                    };
                    if let Some(v) = same {
                        r.gained += v.v - v0;
                    }
                    match ended {
                        Some(e) => {
                            r.spells[e] += 1.0;
                            r.spell_seconds[e] += t;
                            spell[w] = None;
                        }
                        None => spell[w] = Some((id, t, same.map_or(v0, |v| v.v), b)),
                    }
                }
                if spell[w].is_none() && part {
                    if let Some((_, v)) = head[w].filter(|&(d, v)| d < 8.0 && v.v < 2.0 && clear_at(m, v, d)) {
                        spell[w] = Some((v.id, 0.0, v.v, usize::from(x.line.is_amber(now))));
                    }
                }
                if let Some((id, t, v0, b)) = spell[w] {
                    spell[w] = Some((id, t + MICRO_STEP, v0, b));
                    let r = &mut row.by[b];
                    r.steps += MICRO_STEP;
                    if m.is_free_starting(id) {
                        r.free += MICRO_STEP;
                    }
                }
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            println!("    {kn}: {:.0} left turns", c[k].lefts);
            for (b, bn) in ["begun on green", "begun on amber"].iter().enumerate() {
                let x = c[k].by[b];
                let all: f64 = x.spells.iter().sum();
                let seconds: f64 = x.spell_seconds.iter().sum();
                println!(
                    "      {bn}: spells a left turn {:.1}, mean {:.2} s; speed gained a second {:.2} m/s; share of steps on a free start {:.3}",
                    all / c[k].lefts.max(1.0),
                    seconds / all.max(1e-9),
                    x.gained / x.steps.max(1e-9),
                    x.free / x.steps.max(1e-9)
                );
                for (e, en) in ENDS.iter().enumerate() {
                    println!(
                        "        {en}: share {:.3}, mean {:.2} s",
                        x.spells[e] / all.max(1e-9),
                        x.spell_seconds[e] / x.spells[e].max(1e-9)
                    );
                }
            }
        }
    };
    println!("{minutes} min; what ends micro's left-turner's spells standing at its line with its gap clear:");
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
