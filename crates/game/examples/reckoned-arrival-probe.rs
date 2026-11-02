//! When micro's left-turners named as waiting to give way in the permissive part of their green
//! reckon the first oncoming vehicle will reach the point, against when it does, on a link from a
//! gate to a signal or between signals, over route seeds, in the starter city from empty at the
//! busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from
//! 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use,
//! stepped as the link probe steps them. Each step a left-turner is named waiting in the permissive
//! part and not within a turn headway of the last to go, it is put by hindsight as the gaps-let-go
//! probe puts it, the stream too close, the spell ending within the critical gap or after it, or a
//! gap let go. As each step begins the probe reckons, as micro's drivers do, the first vehicle
//! bound across each lane the left lane gives way to: on that lane, or on a lane before it whose
//! route's next link is that lane's and which leads to it, at the soonest it could reach the lane's
//! end accelerating by the run's IDM set, and, while that lane's line is not green, no sooner than
//! it turns green if the vehicle has decided to stop there or can still; a vehicle's rear still on
//! the point is not seen, and a lane before is taken as leading to the lane given way to if it
//! leads to it at all. The reckoned lag is when that vehicle would reach the point less when the
//! left-turner would at the soonest reach its line, and the actual lag is when that vehicle crosses
//! the end of the lane given way to, as it comes on to the next link, less the same. It prints, for
//! each seed and on the mean over them, by the kind of link and what holds the left-turner by
//! hindsight, the seconds named a green, the mean reckoned and actual lag over those whose reckoned
//! vehicle crossed, the share whose reckoned lag is below the critical gap, the share whose vehicle
//! crossed more than 2 s after it was reckoned, and the share whose reckoned vehicle was on the
//! lane given way to rather than before it, behind another on its lane, below 2 m/s, named by
//! micro's log as held for walkers, or bound to turn right after it. A probe; output is evidence
//! about the engine, never about cities.
//!
//!     cargo run --release -p game --example reckoned-arrival-probe -- [minutes] [seeds]

use std::collections::HashMap;

use game::{
    busiest_hour, meso_city, Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::idm::IdmParams;
use sim_core::micro::{MicroSim, Route, StopDecision, StopLine};
use sim_core::network::{LaneGraph, LaneId, LinkId};
use sim_core::yielding::GapAcceptance;

const KINDS: [&str; 2] = ["from a gate", "between signals"];
const HOLDS: [&str; 4] = ["stream too close", "spell ending within the critical gap", "spell ending after it", "a gap let go"];
/// Below this speed, m/s, a micro vehicle counts as queued.
const QUEUED: f64 = 2.0;
/// A vehicle that crosses this many seconds after it was reckoned to counts as late.
const LATE: f64 = 2.0;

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
/// reaches v0, as micro's drivers reckon arrivals when giving way.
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
/// the lines of the movements it gives way to, by meso's, and micro's lane that gives way and
/// the lanes it gives way to.
struct Left {
    link: usize,
    to: LinkId,
    line: StopLine,
    kind: usize,
    gap: GapAcceptance,
    opposed: Vec<StopLine>,
    lanes: Vec<LaneId>,
}

impl Left {
    fn permissive(&self, t: f64) -> bool {
        open(&self.line, t) && self.opposed.iter().any(|o| open(o, t))
    }
}

/// The first vehicle bound across a lane given way to, as reckoned: its id, when it would reach
/// the point, the link it reaches it on, and whether it was on that lane, behind another, and
/// below the queued speed.
#[derive(Clone, Copy)]
struct Reckoned {
    id: u64,
    at: f64,
    link: LinkId,
    on_lane: bool,
    behind: bool,
    slow: bool,
    walkers: bool,
    right: bool,
}

/// The first vehicle bound across any of `lanes` at time `t`, as micro's drivers reckon it, with
/// `on` the vehicles on each lane, by index, and `before` the lanes that lead to each.
#[allow(clippy::too_many_arguments)]
fn reckon(
    m: &MicroSim,
    gr: &LaneGraph,
    (idm, stop): (&IdmParams, &StopDecision),
    on: &[Vec<usize>],
    before: &[Vec<LaneId>],
    lanes: &[LaneId],
    t: f64,
) -> Option<Reckoned> {
    let vs = m.vehicles();
    let mut best: Option<Reckoned> = None;
    for &o in lanes {
        let len = gr.lane_length(o);
        let line = m.stop_line(o).filter(|s| !s.is_green(t)).copied();
        let candidates = on[o.0].iter().map(|&i| (i, true)).chain(before[o.0].iter().flat_map(|p| on[p.0].iter().map(|&i| (i, false))));
        for (i, here) in candidates {
            let v = &vs[i];
            let d = if here {
                len - v.s
            } else {
                let next = match v.route() {
                    Route::Path(path) => path.get(v.leg() + 1).map(|&x| gr.lane(x).link),
                    Route::Follow => None,
                };
                if next != Some(gr.lane(o).link) || v.stopping_for() == Some(v.lane) {
                    continue;
                }
                gr.lane_length(v.lane) - v.s + len
            };
            let held = line.is_some() && (v.stopping_for() == Some(o) || stop.stopping_distance(v.v) <= d);
            let free = reach_time(idm, d, v.v);
            let at = t + if held { free.max(line.map_or(0.0, |s| s.until_green(t))) } else { free };
            if best.is_none_or(|b| at < b.at) {
                let behind = on[v.lane.0].iter().any(|&j| vs[j].s > v.s);
                let after = match v.route() {
                    Route::Path(path) => path.get(v.leg() + if here { 1 } else { 2 }).map(|&x| gr.lane(x).link),
                    Route::Follow => None,
                };
                best = Some(Reckoned {
                    id: v.id,
                    at,
                    link: gr.lane(o).link,
                    on_lane: here,
                    behind,
                    slow: v.v < QUEUED,
                    walkers: m.held_for_walkers().contains(&v.id),
                    right: after.is_some_and(|a| turn(gr, gr.lane(o).link, a) == 2),
                });
            }
        }
    }
    best
}

/// A step a left-turner was named waiting: its watched turn, when it would at the soonest reach
/// its line, what was reckoned, what holds it by hindsight, and when the reckoned vehicle crossed.
struct Named {
    w: usize,
    own_at: f64,
    reck: Reckoned,
    hold: Option<usize>,
    crossed: Option<f64>,
}

/// One seed's sums by kind of link and what holds the left-turner: greens, seconds named, and
/// over those, steps, steps whose vehicle crossed, reckoned and actual lag summed over those,
/// steps reckoned below the critical gap, crossing late, and the reckoned vehicle on the lane,
/// behind another, and slow.
#[derive(Default, Clone, Copy)]
struct Cell {
    seconds: f64,
    steps: f64,
    crossed: f64,
    reckoned: f64,
    actual: f64,
    short: f64,
    late: f64,
    on_lane: f64,
    behind: f64,
    slow: f64,
    walkers: f64,
    right: f64,
}

#[derive(Default, Clone, Copy)]
struct Row {
    greens: f64,
    cells: [Cell; 4],
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let minutes: f64 = args.next().map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let seeds: u64 = args.next().map_or(Ok(6), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let (idm, stop) = (micro_d.idm.1, micro_d.stop.1);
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
                let Some(lanes) = link.lanes.iter().find_map(|&a| {
                    g.lens()
                        .micro()
                        .yields_to(a)
                        .filter(|_| gr.successors(a).iter().any(|&b| gr.lane(b).link == mv.to))
                        .map(|y| y.0.to_vec())
                }) else {
                    continue;
                };
                let mut opposed = Vec::new();
                for &(a, b) in &y.to {
                    if let Some(s) = meso.movements(a).iter().find(|o| o.to == b).and_then(|o| o.signal) {
                        opposed.push(s);
                        oncoming_for.entry((a.0, b.0)).or_default().push(lefts.len());
                    }
                }
                lefts.push(Left { link: l, to: mv.to, line, kind: usize::from(!edge(link.from)), gap: y.gap, opposed, lanes });
            }
        }
        let mut before = vec![Vec::new(); gr.lane_count()];
        for a in 0..gr.lane_count() {
            for &b in gr.successors(LaneId(a)) {
                before[b.0].push(LaneId(a));
            }
        }
        let by_pair: HashMap<(usize, usize), usize> = lefts.iter().enumerate().map(|(w, x)| ((x.link, x.to.0), w)).collect();
        let mut rows = [Row::default(); 2];
        let mut was_open = vec![false; lefts.len()];
        let mut was_perm = vec![false; lefts.len()];
        let mut last_sent = vec![f64::NEG_INFINITY; lefts.len()];
        let mut named: Vec<Named> = Vec::new();
        // Named steps not yet put by what holds them, by watched turn, and not yet crossed, by
        // the reckoned vehicle.
        let mut pending: Vec<Vec<usize>> = vec![Vec::new(); lefts.len()];
        let mut awaiting: HashMap<u64, Vec<usize>> = HashMap::new();
        // As the step before ended: each vehicle's link, its route's next, metres to its lane's
        // end and speed; and each watched turn's reckoning.
        let mut was: HashMap<u64, (LinkId, Option<LinkId>, f64, f64)> = HashMap::new();
        let mut reckoned: Vec<Option<Reckoned>> = vec![None; lefts.len()];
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
                    if !perm[w] && was_perm[w] {
                        for i in pending[w].drain(..) {
                            named[i].hold = Some(if now - named[i].own_at < x.gap.critical_gap { 1 } else { 2 });
                        }
                    }
                }
                for &(id, _) in m.giving_way() {
                    let Some(&(l, next, left, v)) = was.get(&id) else { continue };
                    let Some(&w) = next.and_then(|to| by_pair.get(&(l.0, to.0))) else { continue };
                    if !perm[w] || start - last_sent[w] < lefts[w].gap.turn_headway {
                        continue;
                    }
                    let Some(reck) = reckoned[w] else { continue };
                    pending[w].push(named.len());
                    awaiting.entry(reck.id).or_default().push(named.len());
                    named.push(Named { w, own_at: start + reach_time(&idm, left, v), reck, hold: None, crossed: None });
                }
                let mut now_on = HashMap::new();
                for v in m.vehicles() {
                    let l = gr.lane(v.lane).link;
                    if let Some(&(from, planned, _, _)) = was.get(&v.id) {
                        if from != l {
                            if let Some(list) = awaiting.get_mut(&v.id) {
                                list.retain(|&i| {
                                    let on = named[i].reck.link == from;
                                    if on {
                                        named[i].crossed = Some(now);
                                    }
                                    !on
                                });
                            }
                        }
                        if let Some(planned) = planned.filter(|&p| from != l && p == l) {
                            if let Some(&w) = by_pair.get(&(from.0, planned.0)) {
                                last_sent[w] = now;
                            }
                            for &w in oncoming_for.get(&(from.0, planned.0)).into_iter().flatten() {
                                let x = &lefts[w];
                                for i in pending[w].drain(..) {
                                    named[i].hold = Some(if now - named[i].own_at < x.gap.critical_gap { 0 } else { 3 });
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
                awaiting.retain(|id, list| !list.is_empty() && now_on.contains_key(id));
                let mut on = vec![Vec::new(); gr.lane_count()];
                for (i, v) in m.vehicles().iter().enumerate() {
                    on[v.lane.0].push(i);
                }
                for (w, x) in lefts.iter().enumerate() {
                    reckoned[w] = if perm[w] { reckon(m, &gr, (&idm, &stop), &on, &before, &x.lanes, now) } else { None };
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
        for x in &named {
            let Some(h) = x.hold else { continue };
            let c = &mut rows[lefts[x.w].kind].cells[h];
            let reckoned = x.reck.at - x.own_at;
            c.seconds += MICRO_STEP;
            c.steps += 1.0;
            c.short += f64::from(u8::from(reckoned < lefts[x.w].gap.critical_gap));
            c.on_lane += f64::from(u8::from(x.reck.on_lane));
            c.behind += f64::from(u8::from(x.reck.behind));
            c.slow += f64::from(u8::from(x.reck.slow));
            c.walkers += f64::from(u8::from(x.reck.walkers));
            c.right += f64::from(u8::from(x.reck.right));
            if let Some(t) = x.crossed {
                c.crossed += 1.0;
                c.reckoned += reckoned;
                c.actual += t - x.own_at;
                c.late += f64::from(u8::from(t - x.reck.at > LATE));
            }
        }
        runs.push(rows);
    }
    let show = |c: &[Row; 2]| {
        for (k, kn) in KINDS.iter().enumerate() {
            let x = c[k];
            let gs = x.greens.max(1.0);
            println!("    {kn}: {:.0} greens", x.greens);
            for (h, hn) in HOLDS.iter().enumerate() {
                let e = x.cells[h];
                let (s, cr) = (e.steps.max(1.0), e.crossed.max(1.0));
                println!(
                    "      {hn}: {:.2} s; lag reckoned {:.2} s, actual {:.2} s; reckoned below the critical gap {:.3}, crossed late {:.3}, crossed {:.3}; on the lane {:.3}, behind another {:.3}, below 2 m/s {:.3}, held for walkers {:.3}, turning right {:.3}",
                    e.seconds / gs,
                    e.reckoned / cr,
                    e.actual / cr,
                    e.short / s,
                    e.late / cr,
                    e.crossed / s,
                    e.on_lane / s,
                    e.behind / s,
                    e.slow / s,
                    e.walkers / s,
                    e.right / s
                );
            }
        }
    };
    println!("{minutes} min; micro's left-turners named waiting in the permissive part, by what holds them by hindsight, and the first oncoming vehicle reckoned against when it crossed:");
    let r = runs.len() as f64;
    let mut mean = [Row::default(); 2];
    for (i, run) in runs.iter().enumerate() {
        println!("  seed {}:", i + 1);
        show(run);
        for k in 0..2 {
            mean[k].greens += run[k].greens / r;
            for h in 0..4 {
                let (a, b) = (&mut mean[k].cells[h], run[k].cells[h]);
                a.seconds += b.seconds / r;
                a.steps += b.steps / r;
                a.crossed += b.crossed / r;
                a.reckoned += b.reckoned / r;
                a.actual += b.actual / r;
                a.short += b.short / r;
                a.late += b.late / r;
                a.on_lane += b.on_lane / r;
                a.behind += b.behind / r;
                a.slow += b.slow / r;
                a.walkers += b.walkers / r;
                a.right += b.right / r;
            }
        }
    }
    println!("  mean:");
    show(&mean);
    Ok(())
}
