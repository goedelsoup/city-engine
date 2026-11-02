//! What micro's first left-turner is doing through the last seconds of its arrow, and each tier's
//! left-turners sent on by the seconds left in it, on a link from a gate to a signal or between
//! signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of
//! game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with
//! walkers and meso alone held for the crossings it has in use, stepped as the link probe steps
//! them. A left turn's parts are as the left-when probe has them: the arrow while its own line is
//! green and no line of the movements it gives way to, by meso's, is green or amber; permissive
//! while its own line is green and one of them is; amber while its own line is amber; and red while
//! it is red. Each step of micro's arrow the first left-turner is the vehicle bound for the link
//! the left turn goes to, as its route has it, on a lane of the link that leads on to it, nearest
//! its lane's end; it is named, as micro's log has it, giving way or held for walkers; or else
//! moving, at or above 0.1 m/s, and able to reach its lane's end before the arrow ends, at the
//! soonest by the run's IDM set as micro's drivers reckon it, or not; or standing; or there is
//! none. Each tier's left-turners sent on in the arrow are counted, micro's as they cross on to the
//! link they go to, one crossing on the step the arrow ends counted as going in it, and meso's from
//! its log. Each step's count is put by the seconds then left in the arrow, found when it ends, in
//! whole seconds up to 6 and beyond; only arrows followed from their start to their end are
//! counted. It prints the left turn's critical gap and meso's step, and, for each seed and on the
//! mean over them, by the kind of link, each arrow's seconds in each span of seconds left, the
//! share of them the first left-turner was in each state and its mean distance from its lane's end
//! in each, and each tier's left-turners sent on in the span. A probe; output is evidence about the
//! engine, never about cities.
//!
//!     cargo run --release -p game --example arrow-end-probe -- [minutes] [seeds]

use std::collections::{HashMap, HashSet};

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::idm::IdmParams;
use sim_core::micro::{Route, StopLine, Vehicle};
use sim_core::network::{LaneGraph, LinkId};

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const STOOD: f64 = 0.1;
const SPANS: usize = 7;
const SPAN_NAMES: [&str; SPANS] = ["0-1 s left", "1-2 s", "2-3 s", "3-4 s", "4-5 s", "5-6 s", "6 s or more"];
const STATES: [&str; 6] =
    ["giving way", "held for walkers", "moving, reaching the line in time", "moving, not in time", "standing", "none"];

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

/// The link a micro vehicle goes on to next, if it follows a path.
fn next_link(g: &LaneGraph, v: &Vehicle) -> Option<LinkId> {
    match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).map(|&x| g.lane(x).link),
        Route::Follow => None,
    }
}

/// Seconds a vehicle at `v` takes to drive `d` metres, accelerating at `p`'s a until it reaches
/// v0, as micro's drivers reckon it.
fn reach_time(p: &IdmParams, d: f64, v: f64) -> f64 {
    let (a, v0) = (p.a, p.v0.max(v));
    let t1 = (v0 - v) / a;
    let d1 = v * t1 + 0.5 * a * t1 * t1;
    if d <= d1 {
        (-v + (v * v + 2.0 * a * d).sqrt()) / a
    } else {
        t1 + (d - d1) / v0
    }
}

/// The span of seconds left that `left` falls in.
fn span(left: f64) -> usize {
    (left.max(0.0).floor() as usize).min(SPANS - 1)
}

/// A left turn watched: its link, index, the link it goes to, its line, kind of link, and the
/// lines of the movements it gives way to.
struct Left {
    link: usize,
    mi: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    opposed: Vec<StopLine>,
}

impl Left {
    /// The part of its line's cycle at `t`: 0 arrow, 1 permissive, 2 amber, 3 red.
    fn part(&self, t: f64) -> usize {
        if self.line.is_green(t) {
            usize::from(self.opposed.iter().any(|o| open(o, t)))
        } else if self.line.is_amber(t) {
            2
        } else {
            3
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Row {
    arrows: f64,
    seconds: [f64; SPANS],
    state: [[f64; 6]; SPANS],
    distance: [[f64; 6]; SPANS],
    micro_sent: [f64; SPANS],
    meso_arrows: f64,
    meso_sent: [f64; SPANS],
}

/// Adds `b`, scaled by `f`, to `a`.
fn add(a: &mut Row, b: &Row, f: f64) {
    a.arrows += b.arrows * f;
    a.meso_arrows += b.meso_arrows * f;
    for i in 0..SPANS {
        a.seconds[i] += b.seconds[i] * f;
        a.micro_sent[i] += b.micro_sent[i] * f;
        a.meso_sent[i] += b.meso_sent[i] * f;
        for k in 0..6 {
            a.state[i][k] += b.state[i][k] * f;
            a.distance[i][k] += b.distance[i][k] * f;
        }
    }
}

/// What one arrow's steps saw, kept until it ends: each step's time, the first left-turner's
/// state and distance if any, and sends.
#[derive(Default)]
struct Steps {
    seen: Vec<(f64, usize, f64)>,
    sent: Vec<(f64, f64)>,
}

impl Steps {
    /// Puts what was kept by the seconds left in the arrow, which ended at `end`.
    fn put(&self, end: f64, row: &mut Row, micro: bool) {
        for &(t, k, d) in &self.seen {
            let i = span(end - t);
            row.seconds[i] += MICRO_STEP;
            row.state[i][k] += MICRO_STEP;
            row.distance[i][k] += d * MICRO_STEP;
        }
        for &(t, n) in &self.sent {
            let i = span(end - t);
            if micro {
                row.micro_sent[i] += n;
            } else {
                row.meso_sent[i] += n;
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
    let gap = micro_d.left_turn.1;
    let mut meso_dt = 0.0;
    let mut runs = Vec::new();
    for seed in 1..=seeds {
        let mut g = Game::with_seed(&city, micro_d.clone(), &meso_d, &macro_d, seed);
        g.set_walkers(&p)?;
        g.set_speed(LENS_MAX_SPEED);
        let mut meso = meso_city(&city, &meso_d, &macro_d, peak);
        meso_dt = meso.dt();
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
                let (Some(line), Some(y)) = (mv.signal, mv.yields.as_ref()) else { continue };
                if turn(&gr, LinkId(l), mv.to) != 0 {
                    continue;
                }
                let opposed =
                    y.to.iter().filter_map(|&(a, b)| meso.movements(a).iter().find(|o| o.to == b).and_then(|o| o.signal)).collect();
                lefts.push(Left { link: l, mi, to: mv.to, line, kind: usize::from(!edge(link.from)), opposed });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        let mut micro_part = vec![None; lefts.len()];
        let mut meso_part = vec![None; lefts.len()];
        let mut arrow: Vec<Option<Steps>> = (0..lefts.len()).map(|_| None).collect();
        let mut meso_arrow: Vec<Option<Steps>> = (0..lefts.len()).map(|_| None).collect();
        let mut meso_was = vec![0.0; lefts.len()];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let part: Vec<usize> = lefts.iter().map(|x| x.part(now)).collect();
                let giving: HashSet<u64> = m.giving_way().iter().map(|g| g.0).collect();
                let walkers: HashSet<u64> = m.held_for_walkers().iter().copied().collect();
                let mut now_on = HashMap::new();
                // Each left turn's first left-turner on a lane leading on: its distance and index.
                let mut first: Vec<Option<(f64, usize)>> = vec![None; lefts.len()];
                for (i, v) in m.vehicles().iter().enumerate() {
                    let l = gr.lane(v.lane).link;
                    let next = next_link(&gr, v);
                    if let Some(&(from, Some(planned))) = was.get(&v.id) {
                        if from != l && planned == l {
                            if let Some(a) = by_pair.get(&(from.0, planned.0)).and_then(|&w| arrow[w].as_mut()) {
                                a.sent.push((now, 1.0));
                            }
                        }
                    }
                    if let Some(&w) = next.and_then(|next| by_pair.get(&(l.0, next.0))) {
                        if gr.successors(v.lane).iter().any(|&x| gr.lane(x).link == lefts[w].to) {
                            let d = gr.lane_length(v.lane) - v.s;
                            if first[w].is_none_or(|f| d < f.0) {
                                first[w] = Some((d, i));
                            }
                        }
                    }
                    now_on.insert(v.id, (l, next));
                }
                for (w, x) in lefts.iter().enumerate() {
                    let changed = micro_part[w].is_some_and(|k| k != part[w]);
                    if changed && part[w] == 0 {
                        arrow[w] = Some(Steps::default());
                    } else if changed && micro_part[w] == Some(0) {
                        if let Some(a) = arrow[w].take() {
                            let r = &mut rows[x.kind];
                            r.arrows += 1.0;
                            a.put(now, r, true);
                        }
                    }
                    if part[w] == 0 {
                        if let Some(a) = arrow[w].as_mut() {
                            let (k, d) = match first[w] {
                                None => (5, 0.0),
                                Some((d, i)) => {
                                    let v = &m.vehicles()[i];
                                    let left = x.opposed.iter().map(|o| o.until_green(now)).fold(f64::INFINITY, f64::min);
                                    let k = if giving.contains(&v.id) {
                                        0
                                    } else if walkers.contains(&v.id) {
                                        1
                                    } else if v.v >= STOOD {
                                        if reach_time(m.idm(), d, v.v) <= left {
                                            2
                                        } else {
                                            3
                                        }
                                    } else {
                                        4
                                    };
                                    (k, d)
                                }
                            };
                            a.seen.push((now, k, d));
                        }
                    }
                    micro_part[w] = Some(part[w]);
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
            for (w, x) in lefts.iter().enumerate() {
                let k = x.part(now);
                let sent = meso.log().movement_sent[x.link][x.mi];
                let changed = meso_part[w].is_some_and(|j| j != k);
                if changed && k == 0 {
                    meso_arrow[w] = Some(Steps::default());
                } else if let Some(a) = meso_arrow[w].as_mut() {
                    a.sent.push((now, sent - meso_was[w]));
                    if changed {
                        let r = &mut rows[x.kind];
                        r.meso_arrows += 1.0;
                        a.put(now, r, false);
                        meso_arrow[w] = None;
                    }
                }
                meso_was[w] = sent;
                meso_part[w] = Some(k);
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let (a, ma) = (x.arrows.max(1.0), x.meso_arrows.max(1.0));
            println!(
                "    {kn}: {:.0} micro arrows, {:.0} meso; each, left-turners sent on in it micro {:.3}, meso {:.3}",
                x.arrows,
                x.meso_arrows,
                x.micro_sent.iter().sum::<f64>() / a,
                x.meso_sent.iter().sum::<f64>() / ma
            );
            for (i, sn) in SPAN_NAMES.iter().enumerate() {
                let s = x.seconds[i].max(1e-9);
                let shares: Vec<String> = STATES[..5]
                    .iter()
                    .enumerate()
                    .map(|(k, n)| format!("{n} {:.2} at {:.1} m", x.state[i][k] / s, x.distance[i][k] / x.state[i][k].max(1e-9)))
                    .collect();
                println!(
                    "      {sn}: {:.2} s; first left-turner {}, none {:.2}; sent on micro {:.3}, meso {:.3}",
                    x.seconds[i] / a,
                    shares.join(", "),
                    x.state[i][5] / s,
                    x.micro_sent[i] / a,
                    x.meso_sent[i] / ma
                );
            }
        }
    };
    println!(
        "{minutes} min; the left turn's critical gap {:.2} s and turn headway {:.2} s; meso's step {:.2} s; each arrow followed, micro's first left-turner by the seconds left in it, and each tier's left-turners sent on in each span:",
        gap.critical_gap, gap.turn_headway, meso_dt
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
