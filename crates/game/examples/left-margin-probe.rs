//! What micro's left-turners on the link to their left turn wait for while they give way, at the
//! line or approaching it, by the state of the left turn's signal, on a link from a gate to a signal or between
//! signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of
//! game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with
//! walkers, as the link probe runs it. Left turns and their states are the left-head probe's, by
//! micro's own crossings. On each step, each left-turner micro's log names giving way, on the link
//! and bound for the link the left turn goes to, at the line, within 8 m of its lane's end, or
//! approaching it, farther back and able to stop short of it, is asked what it judges
//! (`MicroSim::yield_margins`): the seconds after it would reach the point that the first vehicle
//! bound across does, against the critical gap, and the seconds after the last to cross its lane's
//! end that it would, against the turn headway. Its step is counted, times the step, as waiting on
//! the gap alone, on the headway alone, on both, or on neither; and its time waiting on the gap by
//! the gap in hand, below 0 s (the vehicle across arriving first), 0 to 2 s, 2 s to the critical
//! gap, and none bound across; approaching, also its speed times the step. It prints, for each
//! seed and on the mean over them, by the kind of link, the left turns watched, the critical gap
//! and turn headway, and, by state and place, the seconds of the state a left turn, the seconds
//! a left turn left-turners gave way on each, and on the gap by the gap in hand, and the mean
//! speed of those approaching. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example left-margin-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::micro::{Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};
use sim_core::yielding::GapAcceptance;

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const STATES: [&str; 4] = ["red", "arrow", "permissive, crossing in use", "permissive, crossings free"];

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

/// A left turn watched: its link, the link it goes to, its line, kind of link, and the lines of
/// the movements it gives way to.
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
        } else {
            3
        }
    }
}

const WAITS: [&str; 4] = ["the gap alone", "the headway alone", "both", "neither"];
const GAPS: [&str; 4] = ["below 0 s", "0 to 2 s", "2 s to the critical gap", "none bound across"];

const PLACES: [&str; 2] = ["at the line", "approaching"];

/// By kind of link: left turns watched, seconds of each state over them, and, by place,
/// vehicle-seconds giving way by state and what it waits on, and on the gap by the gap in hand,
/// and the metres approaching ones drove while giving way.
#[derive(Default, Clone, Copy)]
struct Row {
    lefts: f64,
    seconds: [f64; 4],
    waits: [[[f64; 4]; 4]; 2],
    gaps: [[[f64; 4]; 4]; 2],
    metres: [f64; 4],
}

fn add(a: &mut Row, b: &Row, f: f64) {
    a.lefts += b.lefts * f;
    for s in 0..4 {
        a.seconds[s] += b.seconds[s] * f;
        a.metres[s] += b.metres[s] * f;
        for p in 0..2 {
            for w in 0..4 {
                a.waits[p][s][w] += b.waits[p][s][w] * f;
                a.gaps[p][s][w] += b.gaps[p][s][w] * f;
            }
        }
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
    let mut seen: Option<GapAcceptance> = None;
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
                lefts.push(Left { link: l, to: mv.to, line, kind, opposed });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        for x in &lefts {
            rows[x.kind].lefts += 1.0;
        }
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end {
            g.frame(MICRO_STEP / LENS_MAX_SPEED);
            let m = g.lens().micro();
            let now = m.time();
            let states: Vec<usize> = lefts.iter().map(|x| x.state(now, |l, e| m.crossing_walked(l, e))).collect();
            for (x, &s) in lefts.iter().zip(&states) {
                rows[x.kind].seconds[s] += MICRO_STEP;
            }
            let by_id: HashMap<u64, &Vehicle> = m.vehicles().iter().map(|v| (v.id, v)).collect();
            for &(id, _) in m.giving_way() {
                let Some(v) = by_id.get(&id) else { continue };
                let l = gr.lane(v.lane).link;
                let Some(&w) = next_link(&gr, v).and_then(|next| by_pair.get(&(l.0, next.0))) else { continue };
                let d = gr.lane_length(v.lane) - v.s;
                let Some((gap_in_hand, since_last)) = m.yield_margins(v.lane, d, v.v) else { continue };
                let p = usize::from(d >= 8.0);
                let Some((_, gap)) = m.yields_to(v.lane) else { continue };
                seen = Some(gap);
                let (short_gap, short_headway) = (gap_in_hand < gap.critical_gap, since_last < gap.turn_headway);
                let wait = match (short_gap, short_headway) {
                    (true, false) => 0,
                    (false, true) => 1,
                    (true, true) => 2,
                    (false, false) => 3,
                };
                let s = states[w];
                let r = &mut rows[lefts[w].kind];
                r.waits[p][s][wait] += MICRO_STEP;
                if p == 1 {
                    r.metres[s] += v.v * MICRO_STEP;
                }
                if short_gap {
                    let b = if gap_in_hand < 0.0 {
                        0
                    } else if gap_in_hand < 2.0 {
                        1
                    } else {
                        2
                    };
                    r.gaps[p][s][b] += MICRO_STEP;
                } else if gap_in_hand.is_infinite() {
                    r.gaps[p][s][3] += MICRO_STEP;
                }
            }
        }
        runs.push(rows);
    }
    if let Some(gap) = seen {
        println!("critical gap {:.2} s, turn headway {:.2} s", gap.critical_gap, gap.turn_headway);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let on = x.lefts.max(1.0);
            println!("    {kn}: {:.0} left turns", x.lefts);
            for (s, sn) in STATES.iter().enumerate() {
                println!("      {sn}, {:.0} s a left turn:", x.seconds[s] / on);
                for (p, pn) in PLACES.iter().enumerate() {
                    let w = x.waits[p][s].map(|v| v / on);
                    let gp = x.gaps[p][s].map(|v| v / on);
                    let all = w.iter().sum::<f64>();
                    println!(
                        "        {pn}: giving way {all:.1} s; on {} {:.1}, {} {:.1}, {} {:.1}, {} {:.1}",
                        WAITS[0], w[0], WAITS[1], w[1], WAITS[2], w[2], WAITS[3], w[3]
                    );
                    println!(
                        "          on the gap, in hand {} {:.1}, {} {:.1}, {} {:.1}; met with {} {:.1}",
                        GAPS[0], gp[0], GAPS[1], gp[1], GAPS[2], gp[2], GAPS[3], gp[3]
                    );
                    if p == 1 {
                        println!("          at {:.1} m/s on the mean", x.metres[s] / on / all.max(1e-9));
                    }
                }
            }
        }
    };
    println!("{minutes} min; what micro's left-turner giving way at the head waits on, by the left turn's signal:");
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
