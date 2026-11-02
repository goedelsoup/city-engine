//! What holds micro's left-turners named as waiting to give way in the permissive part of their
//! green, on a link from a gate to a signal or between signals, over route seeds, in the starter
//! city from empty at the busiest hour over `minutes` of game time (default 60): for each of
//! `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the
//! crossings it has in use, stepped as the link probe steps them. A left turn is permissive as the
//! permissive-gap probe has it, and its oncoming vehicles are those of the movements it gives way
//! to, by meso's, counted as they cross on to the link they go to. Micro's log names a vehicle
//! waiting to give way as the step begins; each step a left-turner is named in the permissive part
//! is put, in turn: within a turn headway of the last left-turner to cross from its link, by the
//! step's start; or else, from when it would have reached the line at the soonest from where it
//! stood as the step began, as micro's drivers reckon their own arrival with the run's IDM set:
//! with an oncoming vehicle crossing within the critical gap of that, the stream too close; with
//! none crossing before the permissive spell ends, the spell ending within the critical gap or
//! after it; or with the next oncoming vehicle crossing at or beyond the critical gap, a gap it let
//! go by hindsight. Micro's drivers judge by when the first vehicle bound across would reach the
//! point at the soonest it could, which the next to cross need not be. Steps a left-turner is named
//! outside the permissive part while its line is green are counted too, and how many of its steps
//! named in the permissive part find it below 2 m/s. It prints, for each seed and on the mean over
//! them, by the kind of link, each green's permissive seconds and left-turners sent on in them, its
//! seconds with one named waiting by what holds it, its mean soonest reach of the line where not
//! within a turn headway, the mean lag of the gaps let go beyond it, the share of those seconds
//! below 2 m/s, and its seconds named waiting outside the permissive part. A probe; output is
//! evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example gaps-let-go-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::idm::IdmParams;
use sim_core::micro::{Route, StopLine};
use sim_core::network::{LaneGraph, LinkId};
use sim_core::yielding::GapAcceptance;

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const HOLDS: [&str; 5] = [
    "within a turn headway of the last to go",
    "stream too close",
    "spell ending within the critical gap",
    "spell ending after it",
    "a gap let go",
];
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

/// Seconds a vehicle at speed `v` takes to drive `d` metres accelerating at `p`'s a until it
/// reaches v0, as micro's drivers reckon their own arrival when giving way.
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

fn open(s: &StopLine, t: f64) -> bool {
    s.is_green(t) || s.is_amber(t)
}

/// A left turn watched: its link, the link it goes to, its line, kind of link, gap acceptance,
/// and the lines of the movements it gives way to.
struct Left {
    link: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    gap: GapAcceptance,
    opposed: Vec<StopLine>,
}

impl Left {
    fn permissive(&self, t: f64) -> bool {
        open(&self.line, t) && self.opposed.iter().any(|o| open(o, t))
    }
}

/// One seed's sums by kind of link: greens, permissive seconds, left-turners sent on in them,
/// seconds named waiting by what holds them, the lag summed over gaps let go, seconds below
/// the queued speed, and seconds named waiting outside the permissive part while the line is green.
#[derive(Default, Clone, Copy)]
struct Row {
    greens: f64,
    seconds: f64,
    sent: f64,
    held: [f64; 5],
    lag: f64,
    own: f64,
    slow: f64,
    outside: f64,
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
        let mut oncoming_for: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for l in 0..n {
            let link = gr.link(LinkId(l));
            if edge(link.to) {
                continue;
            }
            for mv in meso.movements(LinkId(l)) {
                let (Some(line), Some(y)) = (mv.signal, mv.yields.as_ref()) else { continue };
                if turn(&gr, LinkId(l), mv.to) != 0 {
                    continue;
                }
                let mut opposed = Vec::new();
                for &(a, b) in &y.to {
                    if let Some(s) = meso.movements(a).iter().find(|o| o.to == b).and_then(|o| o.signal) {
                        opposed.push(s);
                        oncoming_for.entry((a.0, b.0)).or_default().push(lefts.len());
                    }
                }
                lefts.push(Left { link: l, to: mv.to, line, kind: usize::from(!edge(link.from)), gap: y.gap, opposed });
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        let mut was_open = vec![false; lefts.len()];
        let mut was_perm = vec![false; lefts.len()];
        let mut last_sent = vec![f64::NEG_INFINITY; lefts.len()];
        // Steps' starts a left-turner was named waiting, and when it would have reached the line
        // at the soonest, not yet put by what held it.
        let mut pending: Vec<Vec<(f64, f64)>> = vec![Vec::new(); lefts.len()];
        let mut was: HashMap<u64, (LinkId, Option<LinkId>, f64, f64)> = HashMap::new();
        let end = minutes * 60.0 - 1e-9;
        while g.lens().time() < end || meso.time() < end {
            if g.lens().time() <= meso.time() + 1e-9 && g.lens().time() < end {
                g.frame(MICRO_STEP / LENS_MAX_SPEED);
                let m = g.lens().micro();
                let now = m.time();
                let start = now - MICRO_STEP;
                let mut perm = vec![false; lefts.len()];
                for (w, x) in lefts.iter().enumerate() {
                    let o = open(&x.line, now);
                    if o && !was_open[w] {
                        rows[x.kind].greens += 1.0;
                    }
                    was_open[w] = o;
                    perm[w] = x.permissive(now);
                    if perm[w] {
                        rows[x.kind].seconds += MICRO_STEP;
                    } else if was_perm[w] {
                        let r = &mut rows[x.kind];
                        for (_, at) in pending[w].drain(..) {
                            r.held[if now - at < x.gap.critical_gap { 2 } else { 3 }] += MICRO_STEP;
                        }
                    }
                }
                // Who the step named waiting, as each stood as it began.
                for &(id, _) in m.giving_way() {
                    let Some(&(l, next, left, v)) = was.get(&id) else { continue };
                    let Some(&w) = next.and_then(|to| by_pair.get(&(l.0, to.0))) else { continue };
                    let x = &lefts[w];
                    let r = &mut rows[x.kind];
                    if !perm[w] {
                        if open(&x.line, now) {
                            r.outside += MICRO_STEP;
                        }
                        continue;
                    }
                    if v < QUEUED {
                        r.slow += MICRO_STEP;
                    }
                    if start - last_sent[w] < x.gap.turn_headway {
                        r.held[0] += MICRO_STEP;
                    } else {
                        let own = reach_time(&micro_d.idm.1, left, v);
                        r.own += own * MICRO_STEP;
                        pending[w].push((start, start + own));
                    }
                }
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&(from, Some(planned), _, _)) = was.get(&v.id) {
                        if from != l && planned == l {
                            if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                                last_sent[w] = now;
                                if perm[w] {
                                    rows[lefts[w].kind].sent += 1.0;
                                }
                            }
                            for &w in oncoming_for.get(&(from.0, planned.0)).into_iter().flatten() {
                                let x = &lefts[w];
                                let r = &mut rows[x.kind];
                                for (_, at) in pending[w].drain(..) {
                                    let lag = now - at;
                                    if lag < x.gap.critical_gap {
                                        r.held[1] += MICRO_STEP;
                                    } else {
                                        r.held[4] += MICRO_STEP;
                                        r.lag += lag * MICRO_STEP;
                                    }
                                }
                            }
                        }
                    }
                    let next = match v.route() {
                        Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                        Route::Follow => None,
                    };
                    now_on.insert(v.id, (l, next, gr.lane_length(v.lane) - v.s, v.v));
                }
                was_perm = perm;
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
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let gs = x.greens.max(1.0);
            let named: f64 = x.held.iter().sum();
            let parts: Vec<String> = HOLDS.iter().zip(x.held).map(|(h, s)| format!("{h} {:.2}", s / gs)).collect();
            println!(
                "    {kn}: {:.0} greens, each permissive {:.2} s, sent on {:.3}; named waiting {:.2} s: {}",
                x.greens,
                x.seconds / gs,
                x.sent / gs,
                named / gs,
                parts.join(", ")
            );
            println!(
                "      soonest reach of the line {:.2} s on the mean where not within a turn headway; gaps let go lag {:.2} s beyond it on the mean; {:.3} of the seconds named below 2 m/s; named waiting outside it {:.2} s",
                x.own / (named - x.held[0]).max(1e-9),
                x.lag / x.held[4].max(1e-9),
                x.slow / named.max(1e-9),
                x.outside / gs
            );
        }
    };
    println!("{minutes} min; in each green's permissive part of a left turn, micro's seconds with a left-turner named waiting to give way, by what holds it:");
    let r = runs.len() as f64;
    let mut mean = [Row::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            let (a, b) = (&mut mean[k], run[k]);
            a.greens += b.greens / r;
            a.seconds += b.seconds / r;
            a.sent += b.sent / r;
            for h in 0..5 {
                a.held[h] += b.held[h] / r;
            }
            a.lag += b.lag / r;
            a.own += b.own / r;
            a.slow += b.slow / r;
            a.outside += b.outside / r;
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
