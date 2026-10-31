//! Why micro's vehicles in the starter city miss their turns, over its first `minutes` of game
//! time (default 10), on the game's defaults at the lens's top speed. A vehicle misses its turn
//! when it crosses from a link on to one its route did not take next. A lane is on course as
//! micro finds it: it leads to the route's next lane, or to a lane of that lane's link that
//! leads on to the link after. First, the vehicles that came on to a link off course, by
//! whether they came on by a left turn and whether they missed. Then the misses: by how each
//! came on to the link it missed from, the turn it missed and how many lanes off it came on; by
//! whether it stood there while off course, and whether any stood on the nearest lane on course
//! and that lane's line; and by why it was off course, read from the link before, with the steps
//! micro kept it from a lane nearer its course, by why, there and on the link before. Last, each
//! miss's record on the link it missed from and the link before: where it was first off course
//! and by how many lanes, when its plan changed, its changes for its route, why it was kept, and
//! its speed as it crossed its line. Beside the count of misses, how many shared a signal cycle
//! with another on the same link, against what independent misses would, and the same for each
//! kind by whether it stood. START, if set, starts the city at that hour of the day
//! rather than the game's, NOWALK, if set, runs it without walkers, as the turns probe does, and
//! SEED, if set, draws the lens's routes from another seed than the game's.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example miss-probe -- [minutes]

use std::collections::{BTreeMap, HashMap};

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::{Kept, MicroSim, Route, Vehicle};
use sim_core::network::{LaneGraph, LaneId, LinkId};

const KEPT: [&str; 6] = [
    "a neighbour had moved",
    "no room",
    "own braking",
    "the new follower's braking",
    "braking across the junction",
    "incentive not above 0",
];

/// A vehicle's time on one link.
#[derive(Clone)]
struct OnLink {
    link: LinkId,
    since: f64,
    /// Whether it came on to micro on this link.
    new: bool,
    /// The link its route took next as last seen, its lane there, and the link after.
    next: Option<LinkId>,
    lane: Option<LaneId>,
    after: Option<LinkId>,
    /// Each change of those two on this link: when, and metres short of the link's end.
    replanned: Vec<(f64, f64)>,
    /// Where it was first off course as last planned: when, metres short of the end, and lanes
    /// away; reset when the plan changes.
    off: Option<(f64, f64, usize)>,
    /// Whether it came on to this link off course.
    came_off: bool,
    /// Steps on which micro kept it from a lane nearer its course, by why.
    kept: [usize; 6],
    for_route: usize,
    /// Its speed and metres short of the end, last seen.
    last: (f64, f64),
    /// While off course, the most that stood at once on the nearest lane on course, and whether
    /// its line was green then.
    beside: Option<(usize, bool)>,
    /// Whether it stood while off course.
    stood: bool,
    /// Whether it came on to this link by a left turn.
    left: bool,
    /// Its record on the link before.
    before: Option<Box<OnLink>>,
}

/// The lane `v`'s route takes next and the link after that, if it has a path that goes on.
fn plan(g: &LaneGraph, v: &Vehicle) -> (Option<LaneId>, Option<LinkId>) {
    match v.route() {
        Route::Path(p) => (p.get(v.leg() + 1).copied(), p.get(v.leg() + 2).map(|&l| g.lane(l).link)),
        Route::Follow => (None, None),
    }
}

/// Whether `l` is on course, as micro finds it: it leads to the route's next lane, or to a lane
/// of that lane's link that leads on to the link after, if the route goes on that far.
fn on_course(g: &LaneGraph, l: LaneId, next: LaneId, after: Option<LinkId>) -> bool {
    let leads_on = |s: LaneId| after.is_none_or(|a| g.successors(s).iter().any(|&m| g.lane(m).link == a));
    g.successors(l).contains(&next) || g.successors(l).iter().any(|&s| g.lane(s).link == g.lane(next).link && leads_on(s))
}

/// How many lanes `lane` is from the nearest lane of its link on course; `None` if none is.
fn lanes_off(g: &LaneGraph, lane: LaneId, next: LaneId, after: Option<LinkId>) -> Option<usize> {
    let at = g.lane(lane).index;
    g.link_of(lane).lanes.iter().filter(|&&l| on_course(g, l, next, after)).map(|&l| g.lane(l).index.abs_diff(at)).min()
}

/// Whether the turn from link `a` to link `b` is to the left.
fn is_left(g: &LaneGraph, a: LinkId, b: LinkId) -> bool {
    let dir = |k: LinkId| {
        let lk = g.link(k);
        let (p, q) = (g.junction(lk.from).position, g.junction(lk.to).position);
        [q[0] - p[0], q[1] - p[1]]
    };
    let (u, w) = (dir(a), dir(b));
    u[0] * w[1] - u[1] * w[0] > 1e-6
}

fn kept_index(k: Kept) -> usize {
    match k {
        Kept::Busy => 0,
        Kept::NoRoom => 1,
        Kept::OwnBraking => 2,
        Kept::Follower => 3,
        Kept::Across => 4,
        Kept::Incentive(_) => 5,
    }
}

fn start(m: &MicroSim, v: &Vehicle, new: bool) -> OnLink {
    let g = m.graph();
    let (lane, after) = plan(g, v);
    let short = g.lane_length(v.lane) - v.s;
    let off = lane.and_then(|n| lanes_off(g, v.lane, n, after)).filter(|&k| k > 0).map(|k| (m.time(), short, k));
    OnLink {
        link: g.lane(v.lane).link,
        since: m.time(),
        new,
        next: lane.map(|l| g.lane(l).link),
        lane,
        after,
        replanned: Vec::new(),
        came_off: off.is_some(),
        off,
        kept: [0; 6],
        for_route: 0,
        last: (v.v, short),
        beside: None,
        stood: false,
        left: false,
        before: None,
    }
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    if let Ok(x) = std::env::var("START") {
        city.demand.starts_at = x.parse().map_err(|_| format!("not an hour: {x}"))?;
    }
    let (micro, meso, macro_) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let mut g = match std::env::var("SEED") {
        Ok(s) => Game::with_seed(&city, micro, &meso, &macro_, s.parse().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => Game::new(&city, micro, &meso, &macro_),
    };
    if std::env::var("NOWALK").is_err() {
        g.set_walkers(&PedestrianDefaults::load(&root)?)?;
    }
    g.set_speed(LENS_MAX_SPEED);
    let mut on: HashMap<u64, OnLink> = HashMap::new();
    // Each miss: the vehicle, its record on the link it missed from, and the link it went on to.
    let mut misses: Vec<(u64, OnLink, LinkId)> = Vec::new();
    // Each miss's link missed from and when it crossed off it.
    let mut when: Vec<(LinkId, f64)> = Vec::new();
    let mut logged = 0usize;
    // Vehicles that left a link they came on to off course, by whether they missed, and whether
    // they came on by a left turn.
    let mut came_off: BTreeMap<(bool, bool), usize> = BTreeMap::new();
    // Vehicles new to micro that left the link they came on to, by whether they came on off
    // course and whether they missed, with the length of that link.
    let mut spawned: BTreeMap<(bool, bool, u64), usize> = BTreeMap::new();
    // For each vehicle that came on to micro off course, the most room behind the rear of the
    // last vehicle on any lane on course as it came on, m, and whether its own lane had more.
    let mut spawn_room: HashMap<u64, (f64, bool)> = HashMap::new();
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        let before = g.lens().micro().time();
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        assert!(m.time() - before <= MICRO_STEP * 1.5, "a frame ran more than one step; the probe reads only the last");
        let gr = m.graph();
        let t = m.time();
        let mut here: HashMap<u64, &Vehicle> = HashMap::new();
        for v in m.vehicles() {
            here.insert(v.id, v);
            let link = gr.lane(v.lane).link;
            match on.get_mut(&v.id) {
                None => {
                    let o = start(m, v, true);
                    if let Some(next) = o.lane.filter(|_| o.came_off) {
                        // From the lane's start to the rear of the last vehicle on it but this one.
                        let rear = |l: LaneId| {
                            m.vehicles()
                                .iter()
                                .filter(|w| w.lane == l && w.id != v.id)
                                .map(|w| w.s - m.vehicle_length())
                                .fold(gr.lane_length(l), f64::min)
                        };
                        let room = gr
                            .link_of(v.lane)
                            .lanes
                            .iter()
                            .filter(|&&l| on_course(gr, l, next, o.after))
                            .map(|&l| rear(l))
                            .fold(f64::NEG_INFINITY, f64::max);
                        spawn_room.insert(v.id, (room, rear(v.lane) > room));
                    }
                    on.insert(v.id, o);
                }
                Some(o) if o.link != link => {
                    let mut old = std::mem::replace(o, start(m, v, false));
                    if old.new {
                        *spawned
                            .entry((old.came_off, old.next.is_some_and(|n| n != link), gr.link(old.link).length.round() as u64))
                            .or_default() += 1;
                    }
                    if old.came_off {
                        *came_off.entry((old.next.is_some_and(|n| n != link), old.left)).or_default() += 1;
                    }
                    o.left = is_left(gr, old.link, link);
                    if old.next.is_some_and(|n| n != link) {
                        // The next record keeps the link missed from as its link before.
                        let mut kept = old.clone();
                        kept.before = None;
                        o.before = Some(Box::new(kept));
                        when.push((old.link, t));
                        misses.push((v.id, old, link));
                    } else {
                        old.before = None;
                        o.before = Some(Box::new(old));
                    }
                }
                Some(o) => {
                    let short = gr.lane_length(v.lane) - v.s;
                    let (lane, after) = plan(gr, v);
                    if (lane, after) != (o.lane, o.after) {
                        o.replanned.push((t, short));
                        (o.next, o.lane, o.after) = (lane.map(|l| gr.lane(l).link), lane, after);
                        o.off = None;
                    }
                    if o.off.is_none() {
                        o.off = lane.and_then(|n| lanes_off(gr, v.lane, n, after)).filter(|&k| k > 0).map(|k| (t, short, k));
                    }
                    o.last = (v.v, short);
                    o.stood |= o.off.is_some() && v.v < 0.1;
                    if let Some(next) = o.lane.filter(|_| o.off.is_some()) {
                        let at = gr.lane(v.lane).index;
                        let target = gr
                            .link_of(v.lane)
                            .lanes
                            .iter()
                            .copied()
                            .filter(|&l| on_course(gr, l, next, o.after))
                            .min_by_key(|&l| gr.lane(l).index.abs_diff(at));
                        if let Some(l) = target.filter(|&l| l != v.lane) {
                            let standing = m.vehicles().iter().filter(|w| w.lane == l && w.v < 0.1).count();
                            if o.beside.is_none_or(|b| standing > b.0) {
                                o.beside = Some((standing, m.stop_line(l).is_none_or(|x| x.is_green(t))));
                            }
                        }
                    }
                }
            }
        }
        for &(id, _, _, urged) in m.changed_lanes() {
            if let Some(o) = on.get_mut(&id) {
                o.for_route += usize::from(urged);
            }
        }
        for &(id, target, k) in m.kept_lanes() {
            let (Some(o), Some(v)) = (on.get_mut(&id), here.get(&id)) else { continue };
            let Some(next) = o.lane else { continue };
            let (Some(now), Some(then)) = (lanes_off(gr, v.lane, next, o.after), lanes_off(gr, target, next, o.after)) else { continue };
            if then < now {
                o.kept[kept_index(k)] += 1;
            }
        }
        on.retain(|id, _| here.contains_key(id));
        logged = m.log().missed;
    }
    let m = g.lens().micro();
    let gr = m.graph();
    println!("{minutes} min: micro logged {logged} missed turns; the probe saw {} of them cross on to a link in micro", misses.len());
    // The misses by the link missed from and the signal cycle they crossed in, counted from the
    // run's start, against what as many independent misses on each link, spread evenly over the
    // run's cycles, would leave sharing a cycle.
    let cycles = (minutes * 60.0 / city.signals.cycle).ceil();
    let (mut by, mut per_link) = (HashMap::<(LinkId, u64), usize>::new(), HashMap::<LinkId, usize>::new());
    for &(l, t) in &when {
        *by.entry((l, (t / city.signals.cycle) as u64)).or_default() += 1;
        *per_link.entry(l).or_default() += 1;
    }
    let shared: usize = by.values().filter(|&&n| n > 1).sum();
    let independent: f64 = per_link.values().map(|&n| n as f64 * (1.0 - (1.0 - 1.0 / cycles).powi(n as i32 - 1))).sum();
    println!(
        "  on {} links; sharing a cycle with another on the same link {shared}, the most in one {}; as many independent misses spread evenly over the {cycles} cycles would leave {independent:.1} sharing",
        per_link.len(),
        by.values().max().copied().unwrap_or(0)
    );
    // The same by whether each stood while off course, whether any stood beside, and that lane's
    // line, as split below, with the chance each would share were all on its link independent.
    let mut share: BTreeMap<(bool, bool, bool), (usize, usize, f64)> = BTreeMap::new();
    for (&(l, t), (_, o, _)) in when.iter().zip(&misses) {
        let (standing, green) = o.beside.unwrap_or((0, true));
        let e = share.entry((o.stood, standing > 0, green)).or_default();
        e.0 += 1;
        e.1 += usize::from(by[&(l, (t / city.signals.cycle) as u64)] > 1);
        e.2 += 1.0 - (1.0 - 1.0 / cycles).powi(per_link[&l] as i32 - 1);
    }
    for ((stood, standing, green), (n, k, i)) in share {
        println!(
            "    {}; {}, its line {}: {n}, sharing a cycle {k}, independent {i:.1}",
            if stood { "stood" } else { "never stood" },
            if standing { "vehicles stood beside" } else { "none stood beside" },
            if green { "green" } else { "not green" }
        );
    }
    // Why it was off course where it missed, read from the link before: it came on to micro
    // there; the plan there did not yet hold the link it missed until it was some way along;
    // it was off course there; or it was on course there.
    let why = |o: &OnLink| -> &'static str {
        let Some(next) = o.lane else { return "?" };
        if gr.link(o.link).lanes.iter().all(|&l| !on_course(gr, l, next, o.after)) {
            return "no lane of the link on course";
        }
        if !o.came_off {
            return if o.replanned.is_empty() {
                "went off course on the link"
            } else {
                "came on on course, and the plan changed on the link"
            };
        }
        let Some(b) = &o.before else { return "came on to micro on the link off course" };
        if b.next != Some(o.link) {
            return "came on off course, having missed its turn on the link before";
        }
        if b.after != o.next {
            "came on off course; the link before's plan never held the next link"
        } else if b.replanned.is_empty() {
            if b.off.is_some() {
                "came on off course; off course on the link before from the start of its plan"
            } else {
                "came on off course; on course on the link before"
            }
        } else if b.off.is_some() {
            "came on off course; the link before's plan changed, then it was off course there"
        } else {
            "came on off course; the link before's plan changed, and it was on course there"
        }
    };
    // The turn from one link to the next, left, straight or right.
    let dir = |k: LinkId| {
        let lk = gr.link(k);
        let (a, b) = (gr.junction(lk.from).position, gr.junction(lk.to).position);
        [b[0] - a[0], b[1] - a[1]]
    };
    let turn = |from: LinkId, to: LinkId| {
        let (u, w) = (dir(from), dir(to));
        let cross = u[0] * w[1] - u[1] * w[0];
        if cross.abs() < 1e-6 {
            "straight"
        } else if cross > 0.0 {
            "left"
        } else {
            "right"
        }
    };
    let mut moves: BTreeMap<(&str, &str, usize), usize> = BTreeMap::new();
    for (_, o, _) in &misses {
        let came = o.before.as_ref().map_or("new to micro", |b| if b.next != Some(o.link) { "after a miss" } else { turn(b.link, o.link) });
        let off = o.off.map_or(0, |e| e.2);
        *moves.entry((came, o.next.map_or("?", |n| turn(o.link, n)), off)).or_default() += 1;
    }
    for ((missed, left), n) in &came_off {
        println!(
            "  came on to a link off course{}, and {}: {n}",
            if *left { " by a left turn" } else { " otherwise" },
            if *missed { "missed its turn" } else { "made it" }
        );
    }
    for ((off, missed, length), n) in &spawned {
        println!(
            "  came on to micro {} on a link of {length} m, and {}: {n}",
            if *off { "off course" } else { "on course" },
            if *missed { "missed its turn" } else { "made it" }
        );
    }
    let mut rooms: Vec<(f64, bool)> = spawn_room.values().copied().collect();
    rooms.sort_by(|a, b| a.0.total_cmp(&b.0));
    if !rooms.is_empty() {
        println!(
            "  came on to micro off course: {}, the most room on a lane on course least {:.2} m, median {:.2} m, most {:.2} m; {} with more on its own lane",
            rooms.len(),
            rooms[0].0,
            rooms[rooms.len() / 2].0,
            rooms[rooms.len() - 1].0,
            rooms.iter().filter(|r| r.1).count()
        );
    }
    println!("  by how it came on to the link it missed from, the turn it missed, and how many lanes off it came on:");
    for ((came, missed, off), n) in &moves {
        println!("    came on {came}, missed a {missed} turn, {off} lanes off: {n}");
    }
    // By whether it stood, whether any stood beside, and that lane's line: how many, the most
    // that stood beside each at once, and each one's speed at its line.
    type Beside = (usize, Vec<usize>, Vec<f64>);
    let mut beside: BTreeMap<(bool, bool, bool), Beside> = BTreeMap::new();
    for (_, o, _) in &misses {
        let (standing, green) = o.beside.unwrap_or((0, true));
        let e = beside.entry((o.stood, standing > 0, green)).or_default();
        e.0 += 1;
        e.1.push(standing);
        e.2.push(o.last.0);
    }
    println!("  on the link it missed from, by whether it stood there while off course, and whether any stood on the nearest lane on course, with that lane's line as most stood there; the median most standing there at once, and the median speed it crossed its own line at:");
    for ((stood, standing, green), (n, mut most, mut v)) in beside {
        v.sort_by(f64::total_cmp);
        most.sort();
        println!(
            "    {}; {}, its line {}: {n}, the median most {} and at {:.2} m/s",
            if stood { "stood" } else { "never stood" },
            if standing { "vehicles stood beside" } else { "none stood beside" },
            if green { "green" } else { "not green" },
            most[most.len() / 2],
            v[v.len() / 2]
        );
    }
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, (_, o, _)) in misses.iter().enumerate() {
        by.entry(why(o)).or_default().push(i);
    }
    println!("  by why:");
    for (k, ix) in &by {
        let mut kept = [0usize; 6];
        let mut before = [0usize; 6];
        for &i in ix {
            for (a, b) in kept.iter_mut().zip(misses[i].1.kept) {
                *a += b;
            }
            if let Some(b) = &misses[i].1.before {
                for (a, b) in before.iter_mut().zip(b.kept) {
                    *a += b;
                }
            }
        }
        let show = |k: [usize; 6]| {
            let k: Vec<String> = KEPT.iter().zip(k).filter(|e| e.1 > 0).map(|(k, n)| format!("{k} {n}")).collect();
            if k.is_empty() {
                "none".to_string()
            } else {
                k.join(", ")
            }
        };
        println!(
            "    {k}: {}; steps kept from a lane nearer its course there: {}; on the link before: {}",
            ix.len(),
            show(kept),
            show(before)
        );
    }
    let line = |o: &OnLink| -> String {
        let link = gr.link(o.link);
        let replanned = o
            .replanned
            .last()
            .map_or(String::new(), |(t, d)| format!(", plan changed {} times, last at {t:.1} s {d:.1} m short", o.replanned.len()));
        let off = o.off.map_or("on course".to_string(), |(t, d, k)| format!("off course by {k} at {t:.1} s {d:.1} m short"));
        let kept: Vec<String> = KEPT.iter().zip(o.kept).filter(|e| e.1 > 0).map(|(k, n)| format!("{k} {n}")).collect();
        format!(
            "link {} ({:.0} m, {} lanes) from {:.1} s{}{}: {off}{replanned}; {} for its route; kept: {}; next {:?} on lane {:?}, after {:?}; last at {:.2} m/s {:.1} m short",
            o.link.0,
            link.length,
            link.lanes.len(),
            o.since,
            if o.new { ", new to micro" } else { "" },
            if o.came_off { ", came on off course" } else { "" },
            o.for_route,
            if kept.is_empty() { "none".into() } else { kept.join(", ") },
            o.next.map(|n| n.0),
            o.lane.map(|l| gr.lane(l).index),
            o.after.map(|n| n.0),
            o.last.0,
            o.last.1,
        )
    };
    println!("  each:");
    misses.sort_by(|a, b| a.1.since.total_cmp(&b.1.since));
    for (id, o, to) in &misses {
        println!("    {id} to link {}: {}", to.0, line(o));
        if let Some(b) = &o.before {
            println!("      before: {}", line(b));
        }
    }
    Ok(())
}
