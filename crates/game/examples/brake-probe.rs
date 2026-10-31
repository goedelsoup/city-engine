//! How hard micro's vehicles in the starter city brake over its first `minutes` of game time
//! (default 10), on the game's defaults at the lens's top speed. A vehicle's braking in a step is
//! the speed it lost over the step's length, read from its speed the step before; micro's log
//! keeps the hardest acceleration the IDM asked for, which a vehicle that comes to a stop in the
//! step does not wholly apply, and that is printed beside it. Steps braking above the IDM set's
//! comfortable deceleration b are counted; a step is hard when the braking is above the
//! deceleration of the game's stop decision, the most a driver deciding to stop at an amber is
//! taken to use. Each hard step is put in the first of these
//! that held: a vehicle changed lane on to its lane ahead of it within the last second, it changed
//! lane itself within the last second, micro held it for walkers, it was giving way, it had
//! decided to stop at a line, its leader was within its s0, or none of those. With each, how many
//! came to a stand in the step, its median speed the step before, and the hardest. Those
//! stopping at a line are split again by whether that line is on its own lane, whether a vehicle
//! is ahead of it there and whether micro held that one for walkers, and whether the line is
//! amber; and those with none ahead at an amber on their own lane by when they decided to stop:
//! before the line was last green, at the first step of this amber micro could read, or later in
//! it, with how many decided as they changed lane on to the line's lane, which sets micro's
//! decision without asking whether the vehicle can stop, their speed and, for those that decided
//! on the line's own lane, their distance to the
//! line then over the stop decision's x_c at their speed. Micro reads a line at the time a step
//! starts, so a decision on the amber's first step shows two steps after the line was last green.
//! Those with none ahead at an amber on their own lane are split too by whether micro held the
//! vehicle for walkers since its line last turned green, or else it gave way since then while a
//! crossing it would drive over was in use, or else it gave way with none in use, or neither.
//! Those are split as well by whether the vehicle was within the IDM set's s0 of its line the
//! step before, with the median distance then, how many came to a stand in the step, which a
//! vehicle does by losing all its speed within the step's length, and the hardest of those that
//! did not, and, over those that did not, how far their braking was from the deceleration the
//! IDM set asks at their speed the step before toward a standing obstacle at their distance to
//! the line then: the median and the largest gap between the two, m/s². Those within s0 are
//! split again by what held them since the line turned green, as above, and whether that hold
//! lasted to the last step the line was green, and how long before that step the vehicle was last
//! held and how far into the amber it braked so hard, and how long before that step it last had a
//! vehicle ahead on its lane and was last at a stand, and what was ahead of it then: a hold for
//! walkers, giving way with a crossing in use or with none, a vehicle on its lane, a vehicle on the next lane, that lane outside
//! micro, or none of those. The next lane is the one its route takes from its lane, or, where
//! the route goes nowhere from it, the lane's first successor, which is where micro looks. Last,
//! how long before its own line's last green step the lines of the lanes its lane gives way to
//! last were green, the latest of them, with how many gave way to none or to lanes with no line,
//! and its distance to its line at its last stand, for those that stood last on the line's lane. Last, the vehicle-steps at which a vehicle kept a decision to stop at a line while that line
//! was green, past the step it turned green: how many, at how many of them the line was on a lane ahead and a vehicle was ahead
//! on its own lane, the vehicles that did, the longest a decision lasted through a green, and
//! how many of those vehicles still kept it when the line was next not green.
//! START, if set, starts the city at that hour of
//! the day rather than the game's, NOWALK, if set, runs it without walkers, and SEED, if set,
//! draws the lens's routes from another seed than the game's.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example brake-probe -- [minutes]

use std::collections::{BTreeMap, HashMap, HashSet};

use sim_core::micro::Route;
use sim_core::network::LaneId;

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};

/// How long after a lane change a vehicle's braking is put down to it, s.
const AFTER_CHANGE: f64 = 1.0;

const WHY: [&str; 7] = [
    "a vehicle changed on to its lane ahead of it",
    "it changed lane",
    "held for walkers",
    "giving way",
    "stopping at a line",
    "its leader within s0",
    "none of those",
];

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    if let Ok(x) = std::env::var("START") {
        city.demand.starts_at = x.parse().map_err(|_| format!("not an hour: {x}"))?;
    }
    let (micro, meso, macro_) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let (b, hard_at, stop, s0, idm) = (micro.idm.1.b, micro.stop.1.deceleration, micro.stop.1, micro.idm.1.s0, micro.idm.1);
    let mut g = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro, &meso, &macro_, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro, &meso, &macro_),
    };
    if std::env::var("NOWALK").is_err() {
        g.set_walkers(&PedestrianDefaults::load(&root)?)?;
    }
    g.set_speed(LENS_MAX_SPEED);
    // Each vehicle's speed the step before.
    let mut speed: HashMap<u64, f64> = HashMap::new();
    // Each vehicle's lane and place on it the step before.
    let mut place: HashMap<u64, (LaneId, f64)> = HashMap::new();
    // The hard steps with none ahead at an amber on their own lane, by whether the vehicle was
    // within s0 of the line the step before: how many, their braking, their speed the step
    // before, and their distance to the line then.
    type Near = (usize, Vec<f64>, Vec<f64>, Vec<f64>);
    let mut near: BTreeMap<bool, Near> = BTreeMap::new();
    // Those within s0, by what held them since the line turned green and whether the hold lasted
    // to the line's last green step: how many, their braking, their speed the step before, how
    // long before the line's last green step they were last held, and how far into the amber.
    // Then how long before the line's last green step they last had a vehicle ahead on their lane
    // and were last at a stand, each never if not since they came into micro.
    // And what was ahead of them at that last stand, by index into the list printed.
    // And how long before the line's last green step the lanes it gives way to last had green:
    // NaN where it gives way to none, infinite where none of those lanes has a line.
    // And its distance to the line at that last stand, NaN where it stood last on another lane.
    type Released = (usize, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<usize>, Vec<f64>, Vec<f64>);
    let (mut last_led, mut last_stood): (HashMap<u64, f64>, HashMap<u64, f64>) = (HashMap::new(), HashMap::new());
    let mut stood_by: HashMap<u64, usize> = HashMap::new();
    let mut stood_at: HashMap<u64, (LaneId, f64)> = HashMap::new();
    let mut near_why: BTreeMap<(usize, bool), Released> = BTreeMap::new();
    // When each vehicle last changed lane, and when one last changed on to its lane ahead of it.
    let (mut changed, mut cut): (HashMap<u64, f64>, HashMap<u64, f64>) = (HashMap::new(), HashMap::new());
    let (mut steps, mut over_b, mut hardest) = (0usize, 0usize, 0.0f64);
    // By why: hard steps, of which came to a stand, their braking, and their speed the step before.
    let mut by: BTreeMap<usize, (usize, usize, Vec<f64>, Vec<f64>)> = BTreeMap::new();
    // The hard steps stopping at a line, by what was ahead and whether the line was amber: how
    // many, their braking, and their speed the step before.
    type Steps = (usize, Vec<f64>, Vec<f64>);
    let mut at_line: BTreeMap<(&str, bool), Steps> = BTreeMap::new();
    // When each lane's line was last green, and when it last turned green.
    let (mut last_green, mut green_from): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    // When micro last held each vehicle for walkers, and when it last gave way with a crossing in
    // use and with none.
    let (mut last_held, mut last_gave): (HashMap<u64, f64>, [HashMap<u64, f64>; 2]) = (HashMap::new(), Default::default());
    // The hard steps with none ahead at an amber on their own lane, by whether the vehicle was held
    // for walkers since the line turned green, or else gave way with a crossing in use, or else
    // with none, or neither: how many, their
    // braking, and their speed the step before.
    let mut since_green: BTreeMap<usize, Steps> = BTreeMap::new();
    // Each vehicle that has decided to stop: the line, when, whether as it changed lane, its speed
    // then, and its distance to the line
    // over x_c at that speed if the line was on its lane.
    let mut decided: HashMap<u64, (LaneId, f64, bool, f64, Option<f64>)> = HashMap::new();
    // The hard steps with none ahead at an amber on their own lane, by when the vehicle decided:
    // how many, their braking, their speed the step before, their speed as they decided, and
    // their distance over x_c as they decided where the line was on their lane, and how many
    // decided as they changed lane.
    type Lone = (usize, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, usize);
    let mut lone: BTreeMap<usize, Lone> = BTreeMap::new();
    // Each vehicle keeping a decision to stop at a line while it is green, past the step it turned: the line, and since when.
    let mut through: HashMap<u64, (LaneId, f64)> = HashMap::new();
    // Steps so kept, of which the line was on a lane ahead, of which a vehicle was ahead on its
    // lane; the vehicles that did; the longest kept through a green; those still keeping it after.
    let (mut kept, mut kept_ahead, mut kept_behind, mut keepers, mut longest, mut carried) =
        (0usize, 0usize, 0usize, 0usize, 0.0f64, 0usize);
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        let before = g.lens().micro().time();
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        assert!(m.time() - before <= MICRO_STEP * 1.5, "a frame ran more than one step; the probe reads only the last");
        let t = m.time();
        for &(id, _, to, _) in m.changed_lanes() {
            changed.insert(id, t);
            let Some(v) = m.vehicle(id) else { continue };
            // The new follower: the nearest behind it on the lane it changed on to.
            let behind = m.vehicles().iter().filter(|w| w.lane == to && w.id != id && w.s < v.s).max_by(|a, b| a.s.total_cmp(&b.s));
            if let Some(w) = behind {
                cut.insert(w.id, t);
            }
        }
        let gr = m.graph();
        last_green.resize(gr.lane_count(), f64::NEG_INFINITY);
        green_from.resize(gr.lane_count(), f64::NEG_INFINITY);
        for (i, at) in last_green.iter_mut().enumerate() {
            if m.stop_line(LaneId(i)).is_some_and(|x| x.is_green(t)) {
                if *at < t - 1.5 * m.dt() {
                    green_from[i] = t;
                }
                *at = t;
            }
        }
        let changed_now: HashSet<u64> = m.changed_lanes().iter().map(|c| c.0).collect();
        for v in m.vehicles() {
            match v.stopping_for() {
                None => {
                    decided.remove(&v.id);
                }
                Some(l) if decided.get(&v.id).is_none_or(|d| d.0 != l) => {
                    let over = (l == v.lane).then(|| (gr.lane_length(l) - v.s) / stop.stopping_distance(v.v));
                    decided.insert(v.id, (l, t, changed_now.contains(&v.id), v.v, over));
                }
                Some(_) => {}
            }
            match v.stopping_for() {
                // Micro reads a line at the step's start, so it releases a decision the step after
                // the line turns green.
                Some(l) if m.stop_line(l).is_some_and(|x| x.is_green(t)) && green_from[l.0] < t - 1e-9 => {
                    kept += 1;
                    if l != v.lane {
                        kept_ahead += 1;
                        kept_behind += usize::from(m.vehicles().iter().any(|w| w.lane == v.lane && w.s > v.s));
                    }
                    let &mut (_, from) = through.entry(v.id).or_insert_with(|| {
                        keepers += 1;
                        (l, t)
                    });
                    longest = longest.max(t - from);
                }
                now => {
                    if let Some((l, _)) = through.remove(&v.id) {
                        carried += usize::from(now == Some(l));
                    }
                }
            }
        }
        through.retain(|id, _| m.vehicle(*id).is_some());
        let held: HashSet<u64> = m.held_for_walkers().iter().copied().collect();
        let giving: HashSet<u64> = m.giving_way().iter().map(|&(id, _)| id).collect();
        let close: HashSet<u64> = m.close_gaps().iter().map(|&(id, _, _)| id).collect();
        for &id in &held {
            last_held.insert(id, t);
        }
        for &(id, walked) in m.giving_way() {
            last_gave[usize::from(!walked)].insert(id, t);
        }
        let mut front: HashMap<LaneId, f64> = HashMap::new();
        for v in m.vehicles() {
            let f = front.entry(v.lane).or_insert(f64::NEG_INFINITY);
            *f = f.max(v.s);
        }
        for v in m.vehicles() {
            if v.s < front[&v.lane] {
                last_led.insert(v.id, t);
            }
            if v.v == 0.0 {
                last_stood.insert(v.id, t);
                let succ = gr.successors(v.lane);
                let next = match v.route() {
                    Route::Path(p) => p.get(v.leg() + 1).filter(|n| succ.contains(n)).or(succ.first()).copied(),
                    Route::Follow => succ.first().copied(),
                };
                let by = if held.contains(&v.id) {
                    0
                } else if let Some(&(_, walked)) = m.giving_way().iter().find(|g| g.0 == v.id) {
                    if walked {
                        1
                    } else {
                        2
                    }
                } else if v.s < front[&v.lane] {
                    3
                } else if next.is_some_and(|n| front.contains_key(&n)) {
                    4
                } else if next.is_some_and(|n| m.is_outside(n)) {
                    5
                } else {
                    6
                };
                stood_by.insert(v.id, by);
                stood_at.insert(v.id, (v.lane, gr.lane_length(v.lane) - v.s));
            }
        }
        let within = |at: Option<&f64>| at.is_some_and(|&at| t - at <= AFTER_CHANGE + 1e-9);
        for v in m.vehicles() {
            if let Some(&was) = speed.get(&v.id) {
                steps += 1;
                let d = (was - v.v) / m.dt();
                hardest = hardest.max(d);
                over_b += usize::from(d > b);
                if d > hard_at {
                    let why = [
                        within(cut.get(&v.id)),
                        within(changed.get(&v.id)),
                        held.contains(&v.id),
                        giving.contains(&v.id),
                        v.stopping_for().is_some(),
                        close.contains(&v.id),
                        true,
                    ]
                    .iter()
                    .position(|&x| x)
                    .unwrap_or(6);
                    let e = by.entry(why).or_default();
                    e.0 += 1;
                    e.1 += usize::from(v.v == 0.0);
                    e.2.push(d);
                    e.3.push(was);
                    if let Some(l) = v.stopping_for().filter(|_| why == 4) {
                        let leader = m.vehicles().iter().filter(|w| w.lane == v.lane && w.s > v.s).min_by(|a, b| a.s.total_cmp(&b.s));
                        let ahead = match leader {
                            _ if l != v.lane => "its line on a lane ahead",
                            None => "none ahead on its lane",
                            Some(w) if held.contains(&w.id) => "one ahead on its lane held for walkers",
                            Some(_) => "one ahead on its lane not held for walkers",
                        };
                        let amber = m.stop_line(l).is_some_and(|x| x.is_amber(t));
                        let e = at_line.entry((ahead, amber)).or_default();
                        e.0 += 1;
                        e.1.push(d);
                        e.2.push(was);
                        if amber && leader.is_none() && l == v.lane {
                            let from = green_from[l.0];
                            let since = |at: Option<&f64>| at.is_some_and(|&at| at >= from);
                            let holds = [last_held.get(&v.id), last_gave[0].get(&v.id), last_gave[1].get(&v.id), None];
                            let why = holds.iter().position(|&at| since(at)).unwrap_or(3);
                            let e = since_green.entry(why).or_default();
                            e.0 += 1;
                            e.1.push(d);
                            e.2.push(was);
                            if let Some(&(_, s)) = place.get(&v.id).filter(|p| p.0 == l) {
                                let gap = gr.lane_length(l) - s;
                                let e = near.entry(gap <= s0).or_default();
                                e.0 += 1;
                                e.1.push(d);
                                e.2.push(was);
                                e.3.push(gap);
                                if gap <= s0 {
                                    let to_end = holds[why].is_some_and(|&at| at >= last_green[l.0] - 1e-9);
                                    let e = near_why.entry((why, to_end)).or_default();
                                    e.0 += 1;
                                    e.1.push(d);
                                    e.2.push(was);
                                    e.3.push(holds[why].map_or(f64::NAN, |&at| last_green[l.0] - at));
                                    e.4.push(t - last_green[l.0]);
                                    e.5.push(last_led.get(&v.id).map_or(f64::NAN, |&at| last_green[l.0] - at));
                                    e.6.push(last_stood.get(&v.id).map_or(f64::NAN, |&at| last_green[l.0] - at));
                                    e.7.push(stood_by.get(&v.id).copied().unwrap_or(7));
                                    e.9.push(stood_at.get(&v.id).filter(|x| x.0 == l).map_or(f64::NAN, |x| x.1));
                                    e.8.push(m.yields_to(l).map_or(f64::NAN, |(to, _)| {
                                        let lined: Vec<f64> =
                                            to.iter().filter(|o| m.stop_line(**o).is_some()).map(|o| last_green[o.0]).collect();
                                        if lined.is_empty() {
                                            f64::INFINITY
                                        } else {
                                            last_green[l.0] - lined.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                                        }
                                    }));
                                }
                            }
                        }
                        if let Some(&(_, at, change, speed, over)) = decided.get(&v.id).filter(|_| amber && leader.is_none() && l == v.lane)
                        {
                            let when = match at - last_green[l.0] {
                                x if x < 0.0 => 0,
                                x if x <= 2.0 * m.dt() + 1e-9 => 1,
                                _ => 2,
                            };
                            let e = lone.entry(when).or_default();
                            e.0 += 1;
                            e.1.push(d);
                            e.2.push(was);
                            e.3.push(speed);
                            e.4.extend(over);
                            e.5 += usize::from(change);
                        }
                    }
                }
            }
        }
        speed = m.vehicles().iter().map(|v| (v.id, v.v)).collect();
        place = m.vehicles().iter().map(|v| (v.id, (v.lane, v.s))).collect();
    }
    let log = g.lens().micro().log();
    let hard: usize = by.values().map(|e| e.0).sum();
    println!(
        "{minutes} min: {steps} vehicle-steps; braking above b = {b} m/s² in {over_b}, above the stop decision's {hard_at} m/s² in {hard}; the hardest braking {hardest:.2} m/s², the hardest the IDM asked for {:.2} m/s²",
        log.max_braking
    );
    for (why, (n, stood, mut d, mut v)) in by {
        d.sort_by(f64::total_cmp);
        v.sort_by(f64::total_cmp);
        println!(
            "  {}: {n}, of which came to a stand {stood}; speed before median {:.2} m/s; braking median {:.2}, most {:.2} m/s²",
            WHY[why],
            v[v.len() / 2],
            d[d.len() / 2],
            d[d.len() - 1]
        );
    }
    for ((ahead, amber), (n, mut d, mut v)) in at_line {
        d.sort_by(f64::total_cmp);
        v.sort_by(f64::total_cmp);
        println!(
            "    stopping at a line, {ahead}, the line {}: {n}; speed before median {:.2} m/s; braking median {:.2}, most {:.2} m/s²",
            if amber { "amber" } else { "not amber" },
            v[v.len() / 2],
            d[d.len() / 2],
            d[d.len() - 1]
        );
    }
    for (when, (n, d, was, speed, mut over, change)) in lone {
        let hardest = (0..n).max_by(|&i, &j| d[i].total_cmp(&d[j])).unwrap_or(0);
        let median = |mut x: Vec<f64>| {
            x.sort_by(f64::total_cmp);
            x.get(x.len() / 2).map_or(f64::NAN, |&x| x)
        };
        over.sort_by(f64::total_cmp);
        println!(
            "      none ahead at an amber on its lane, deciding {}: {n}, as it changed lane {change}; speed as it decided median {:.2} m/s; on the line's lane as it decided {}, distance over x_c then median {:.2}, least {:.2}; braking median {:.2}, most {:.2} m/s², at a speed before of {:.2} m/s",
            ["before the line was last green", "at the amber's first step", "later in the amber"][when],
            median(speed.clone()),
            over.len(),
            over.get(over.len() / 2).map_or(f64::NAN, |&x| x),
            over.first().map_or(f64::NAN, |&x| x),
            median(d.clone()),
            d[hardest],
            was[hardest]
        );
    }
    for (why, (n, d, was)) in since_green {
        let hardest = (0..n).max_by(|&i, &j| d[i].total_cmp(&d[j])).unwrap_or(0);
        let (mut sd, mut sw) = (d.clone(), was.clone());
        sd.sort_by(f64::total_cmp);
        sw.sort_by(f64::total_cmp);
        println!(
            "      none ahead at an amber on its lane, {} since the line turned green: {n}; speed before median {:.2} m/s; braking median {:.2}, most {:.2} m/s², at a speed before of {:.2} m/s",
            ["held for walkers", "giving way with a crossing in use", "giving way with none in use", "neither held nor giving way"][why],
            sw[n / 2],
            sd[n / 2],
            d[hardest],
            was[hardest]
        );
    }
    let dt = g.lens().micro().dt();
    for (within, (n, d, was, gap)) in near {
        let hardest = (0..n).max_by(|&i, &j| d[i].total_cmp(&d[j])).unwrap_or(0);
        // A vehicle that came to a stand lost its whole speed the step before over the step.
        let stood = |i: usize| (was[i] - d[i] * dt).abs() < 1e-9;
        let moving = (0..n).filter(|&i| !stood(i)).map(|i| d[i]).fold(f64::NAN, f64::max);
        // How far each braking that did not end at a stand is from the IDM set's toward the line.
        let mut off: Vec<f64> =
            (0..n).filter(|&i| !stood(i)).map(|i| (d[i] + idm.acceleration(was[i], gap[i].max(1e-3), 0.0)).abs()).collect();
        off.sort_by(f64::total_cmp);
        let median = |mut x: Vec<f64>| {
            x.sort_by(f64::total_cmp);
            x[x.len() / 2]
        };
        println!(
            "      none ahead at an amber on its lane, {} s0 = {s0} m of the line the step before: {n}, of which came to a stand {}; distance then median {:.2} m; speed before median {:.2} m/s; braking median {:.2}, most {:.2} m/s², at a speed before of {:.2} m/s, {}; the most of those that did not come to a stand {moving:.2} m/s², from the IDM set's toward the line by a median of {:.4} and at most {:.4} m/s²",
            if within { "within" } else { "beyond" },
            (0..n).filter(|&i| stood(i)).count(),
            median(gap.clone()),
            median(was.clone()),
            median(d.clone()),
            d[hardest],
            was[hardest],
            if stood(hardest) { "coming to a stand" } else { "not coming to a stand" },
            off.get(off.len() / 2).copied().unwrap_or(f64::NAN),
            off.last().copied().unwrap_or(f64::NAN)
        );
    }
    for ((why, to_end), (n, d, was, held, into, led, stood, by, to, at)) in near_why {
        let hardest = (0..n).max_by(|&i, &j| d[i].total_cmp(&d[j])).unwrap_or(0);
        println!(
            "        within s0, {} since the line turned green{}: {n}; braking most {:.2} m/s², at a speed before of {:.2} m/s",
            ["held for walkers", "giving way with a crossing in use", "giving way with none in use", "neither held nor giving way"][why],
            match (why, to_end) {
                (3, _) => "",
                (_, true) => ", to its last green step",
                _ => ", not to its last green step",
            },
            d[hardest],
            was[hardest]
        );
        let spread = |mut x: Vec<f64>| {
            x.sort_by(f64::total_cmp);
            format!("a median of {:.2} s, least {:.2}, most {:.2}", x[x.len() / 2], x[0], x[x.len() - 1])
        };
        println!(
            "          {}braking that hard into the amber by {}",
            if why < 3 { format!("last held before the line's last green step by {}; ", spread(held)) } else { String::new() },
            spread(into)
        );
        let since = |x: Vec<f64>| {
            let never = x.iter().filter(|a| a.is_nan()).count();
            let x: Vec<f64> = x.into_iter().filter(|a| !a.is_nan()).collect();
            format!("{}, never {never}", if x.is_empty() { "none".to_owned() } else { spread(x) })
        };
        println!(
            "          last with a vehicle ahead on its lane before the line's last green step by {}; last at a stand before it by {}",
            since(led),
            since(stood)
        );
        let count = |k: usize| by.iter().filter(|&&x| x == k).count();
        println!(
            "          at its last stand: held for walkers {}, giving way with a crossing in use {}, with none in use {}, behind a vehicle on its lane {}, behind a vehicle on the next lane {}, the next lane outside micro {}, none of those {}, never at a stand {}",
            count(0),
            count(1),
            count(2),
            count(3),
            count(4),
            count(5),
            count(6),
            count(7)
        );
        let none = to.iter().filter(|x| x.is_nan()).count();
        let unlined = to.iter().filter(|x| x.is_infinite()).count();
        let to: Vec<f64> = to.into_iter().filter(|x| x.is_finite()).collect();
        println!(
            "          the lanes its lane gives way to last green before its own line's last green step by {}; giving way to none {none}, to lanes with no line {unlined}",
            if to.is_empty() { "none".to_owned() } else { spread(to) }
        );
        let elsewhere = at.iter().filter(|x| x.is_nan()).count();
        let mut at: Vec<f64> = at.into_iter().filter(|x| !x.is_nan()).collect();
        at.sort_by(f64::total_cmp);
        println!(
            "          at its last stand on its line's lane, {} of them, short of the line by {}; not on that lane or never at a stand {elsewhere}",
            at.len(),
            if at.is_empty() {
                "none".to_owned()
            } else {
                format!("a median of {:.3} m, least {:.3}, most {:.3}", at[at.len() / 2], at[0], at[at.len() - 1])
            }
        );
    }
    println!(
        "  a decision to stop kept while its line was green past the step it turned: {kept} vehicle-steps, of which the line on a lane ahead {kept_ahead}, of which a vehicle ahead on its lane {kept_behind}; {keepers} vehicles, the longest kept through a green {longest:.2} s, still kept when the line was next not green by {carried}"
    );
    Ok(())
}
