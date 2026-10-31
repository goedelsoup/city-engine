//! The lane changes micro's vehicles make in the starter city in their first step on micro, over
//! its first `minutes` of game time (default 10), on the game's defaults at the lens's top speed.
//! The lens puts each vehicle on the start lane with the most room among those its route can use
//! without a lane change. Each change in a vehicle's first step is taken from micro's own record,
//! with whether it was made for the vehicle's route, whether the vehicle was on course in the lane
//! it left and in the lane it took, whether each lane leads on through the whole of its drawn
//! path without a lane change as the lens judges a start lane, its speed, the gap to and speed of
//! the vehicle ahead in each lane, and whether each lane's line was green; then what the vehicle
//! did next on that link: changed back to the lane it came on, changed to another, or left the
//! link without changing again. For the changes for a route and for those by MOBIL alone, split
//! by whether the lane taken leads through the whole path, and for every vehicle that made no
//! change in its first step: how its first change on a later link was made, and whether it
//! missed a turn in micro, a miss being a crossing from a link to one other than its path's next.
//! Then every vehicle by the lane it came on to micro on, and how many of each missed a turn.
//! Last, a few of them. START, if set, starts the city at that hour of the day rather than the
//! game's. With `SEED` set, the lens draws its routes from that seed rather than the game's;
//! seed 1 gives the game's own run. A probe; output is evidence about the engine, never about
//! cities.
//!
//!     [START=h] [SEED=n] cargo run --release -p game --example first-probe -- [minutes]

use std::collections::HashMap;

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::{MicroSim, Route, Vehicle};
use sim_core::network::{LaneId, LinkId};

/// The gap to the vehicle ahead in a lane and that vehicle's speed, if there is one.
type Gap = Option<(f64, f64)>;

/// A change in a vehicle's first step: when, the lane left and taken, whether for the route,
/// whether on course in each, its speed, the gap ahead in each lane, whether each lane's line
/// was green, and what came next.
struct First {
    id: u64,
    t: f64,
    from: LaneId,
    to: LaneId,
    urged: bool,
    on_course: (bool, bool),
    whole: (bool, bool),
    // Whether no lane of its link led on through the whole path, so that every lane counted.
    none_through: bool,
    v: f64,
    gaps: (Gap, Gap),
    green: (bool, bool),
    next: Next,
}

/// What the vehicle did next on the link it changed lane on.
#[derive(Clone, Copy, PartialEq)]
enum Next {
    Watching,
    Back { urged: bool, after: f64 },
    Other { urged: bool },
    Left,
}

/// Whether `lane` leads on to the next lane of `veh`'s path, or its path ends here.
fn on_course(m: &MicroSim, veh: &Vehicle, lane: LaneId) -> bool {
    let gr = m.graph();
    match veh.route() {
        Route::Path(p) => p.get(veh.leg() + 1).is_none_or(|&n| gr.successors(lane).iter().any(|&s| gr.lane(s).link == gr.lane(n).link)),
        Route::Follow => true,
    }
}

/// The lanes of `veh`'s link that lead on through the rest of its path without a lane change, as
/// the lens judges a start lane: back from the path's end, the lanes of each link that lead on to
/// a lane so judged on the next link, or all its lanes where none does; and whether none did on
/// `veh`'s own link.
fn through(m: &MicroSim, veh: &Vehicle) -> (Vec<LaneId>, bool) {
    let gr = m.graph();
    let Route::Path(p) = veh.route() else { return (gr.link(gr.lane(veh.lane).link).lanes.clone(), false) };
    let links: Vec<LinkId> = p[veh.leg()..].iter().map(|&l| gr.lane(l).link).collect();
    let mut valid: Vec<LaneId> = gr.link(links[links.len() - 1]).lanes.clone();
    let mut none = false;
    for &link in links[..links.len() - 1].iter().rev() {
        let lanes = &gr.link(link).lanes;
        let on: Vec<LaneId> = lanes.iter().copied().filter(|&l| gr.successors(l).iter().any(|s| valid.contains(s))).collect();
        none = on.is_empty();
        valid = if none { lanes.clone() } else { on };
    }
    (valid, none)
}

/// The gap from `veh` to the first vehicle ahead of it on `lane`, and that vehicle's speed, if any.
fn gap_ahead(m: &MicroSim, veh: &Vehicle, lane: LaneId) -> Gap {
    m.vehicles()
        .iter()
        .filter(|o| o.lane == lane && o.s > veh.s)
        .map(|o| (o.s - veh.s - m.vehicle_length(), o.v))
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

fn median(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(f64::total_cmp);
    xs.get(xs.len() / 2).copied().unwrap_or(f64::NAN)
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
    g.set_walkers(&PedestrianDefaults::load(&root)?)?;
    g.set_speed(LENS_MAX_SPEED);
    // When each vehicle was first seen on micro.
    let mut seen: HashMap<u64, f64> = HashMap::new();
    // Whether the lane each vehicle came on to micro on was on course and through its whole path.
    let mut start: HashMap<u64, (bool, bool)> = HashMap::new();
    // The link each vehicle came on to micro on, and whether its first change on a later link
    // was for its route.
    let mut first_link: HashMap<u64, LinkId> = HashMap::new();
    let mut later: HashMap<u64, bool> = HashMap::new();
    // Each vehicle's link the step before and the link its path took next, and its misses seen.
    let mut ahead: HashMap<u64, (LinkId, Option<LinkId>)> = HashMap::new();
    let mut missed: HashMap<u64, usize> = HashMap::new();
    let mut firsts: Vec<First> = Vec::new();
    // The first-step change each vehicle still being watched made, by index, and its link.
    let mut watch: HashMap<u64, (usize, LinkId)> = HashMap::new();
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        let before = g.lens().micro().time();
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        assert!(m.time() - before <= MICRO_STEP * 1.5, "a frame ran more than one step; the probe reads only the last");
        let t = m.time();
        let gr = m.graph();
        let green = |l: LaneId| m.stop_line(l).is_none_or(|s| s.is_green(t));
        for v in m.vehicles() {
            let link = gr.lane(v.lane).link;
            if let Some(&(was, next)) = ahead.get(&v.id) {
                if link != was && Some(link) != next {
                    *missed.entry(v.id).or_insert(0) += 1;
                }
            }
            let next = match v.route() {
                Route::Path(p) => p.get(v.leg() + 1).map(|&n| gr.lane(n).link),
                Route::Follow => None,
            };
            ahead.insert(v.id, (link, next));
            if !seen.contains_key(&v.id) {
                start.insert(v.id, (on_course(m, v, v.lane), through(m, v).0.contains(&v.lane)));
            }
            seen.entry(v.id).or_insert(t);
            first_link.entry(v.id).or_insert(gr.lane(v.lane).link);
        }
        for &(id, from, to, urged) in m.changed_lanes() {
            if first_link.get(&id).is_some_and(|&l| l != gr.lane(to).link) {
                later.entry(id).or_insert(urged);
            }
            if let Some(&(k, link)) = watch.get(&id) {
                if gr.lane(to).link == link {
                    let f = &mut firsts[k];
                    f.next = if to == f.from { Next::Back { urged, after: t - f.t } } else { Next::Other { urged } };
                    watch.remove(&id);
                }
                continue;
            }
            if seen[&id] != t {
                continue;
            }
            let Some(veh) = m.vehicle(id) else { continue };
            if veh.lane != to {
                continue;
            }
            watch.insert(id, (firsts.len(), gr.lane(to).link));
            let (valid, none_through) = through(m, veh);
            firsts.push(First {
                id,
                t,
                from,
                to,
                urged,
                on_course: (on_course(m, veh, from), on_course(m, veh, to)),
                whole: (valid.contains(&from), valid.contains(&to)),
                none_through,
                v: veh.v,
                gaps: (gap_ahead(m, veh, from), gap_ahead(m, veh, to)),
                green: (green(from), green(to)),
                next: Next::Watching,
            });
        }
        watch.retain(|id, &mut (k, link)| {
            let here = m.vehicle(*id).is_some_and(|v| gr.lane(v.lane).link == link);
            if !here {
                firsts[k].next = Next::Left;
            }
            here
        });
    }
    let log = g.lens().micro().log().missed;
    let urged = firsts.iter().filter(|f| f.urged).count();
    println!(
        "{minutes} min: {} vehicles came on to micro; {} changed lane in their first step, {urged} for their route",
        seen.len(),
        firsts.len()
    );
    let route: Vec<&First> = firsts.iter().filter(|f| f.urged).collect();
    if !route.is_empty() {
        let n = |p: &dyn Fn(&First) -> bool| route.iter().filter(|f| p(f)).count();
        println!(
            "  of those for their route, {}: on course in the lane left {}, in the lane taken {}; through the whole drawn path from the lane left {}, from the lane taken {}; missed a turn in micro {}",
            route.len(),
            n(&|f| f.on_course.0),
            n(&|f| f.on_course.1),
            n(&|f| f.whole.0),
            n(&|f| f.whole.1),
            n(&|f| missed.contains_key(&f.id))
        );
        println!(
            "    no lane of the link through the whole path {}, of those off course in the lane left and through it {}",
            n(&|f| f.none_through),
            n(&|f| f.none_through && !f.on_course.0 && f.whole.0)
        );
    }
    let mobil: Vec<&First> = firsts.iter().filter(|f| !f.urged).collect();
    let count = |p: &dyn Fn(&First) -> bool| mobil.iter().filter(|f| p(f)).count();
    println!(
        "  of those by MOBIL alone, {}: on course in the lane left {}, in the lane taken {}; off course after it {}",
        mobil.len(),
        count(&|f| f.on_course.0),
        count(&|f| f.on_course.1),
        count(&|f| f.on_course.0 && !f.on_course.1)
    );
    println!(
        "  through the whole drawn path: from the lane left {}, from the lane taken {}; from the lane left but not the one taken {}, of which first change on a later link for its route {}",
        count(&|f| f.whole.0),
        count(&|f| f.whole.1),
        count(&|f| f.whole.0 && !f.whole.1),
        count(&|f| f.whole.0 && !f.whole.1 && later.get(&f.id) == Some(&true))
    );
    println!("    no lane of the link through the whole path {}", count(&|f| f.none_through));
    let gaps = |side: fn(&First) -> Gap| {
        let known: Vec<(f64, f64)> = mobil.iter().filter_map(|f| side(f)).collect();
        format!(
            "median {:.1} m, the one ahead's speed median {:.2} m/s, standing {}, nothing ahead {}",
            median(known.iter().map(|k| k.0).collect()),
            median(known.iter().map(|k| k.1).collect()),
            known.iter().filter(|k| k.1 < 0.1).count(),
            mobil.len() - known.len()
        )
    };
    println!(
        "  gap ahead in the lane left {}; in the lane taken {}; nothing ahead in either {}; speed median {:.2} m/s",
        gaps(|f| f.gaps.0),
        gaps(|f| f.gaps.1),
        count(&|f| f.gaps == (None, None)),
        median(mobil.iter().map(|f| f.v).collect())
    );
    let line = |g: bool| if g { "green" } else { "not green" };
    let mut lines: Vec<((bool, bool), usize)> = Vec::new();
    for f in &mobil {
        match lines.iter_mut().find(|(k, _)| *k == f.green) {
            Some(e) => e.1 += 1,
            None => lines.push((f.green, 1)),
        }
    }
    lines.sort_by(|a, b| b.1.cmp(&a.1));
    let lines: Vec<String> = lines.iter().map(|((a, b), n)| format!("from a lane {} to one {} {n}", line(*a), line(*b))).collect();
    println!("  by the lines: {}", lines.join(", "));
    // How each group's first change on a later link was made: for its route, by MOBIL, none.
    let onward = |ids: &mut dyn Iterator<Item = u64>| {
        let (mut r, mut b, mut n) = (0, 0, 0);
        for id in ids {
            match later.get(&id) {
                Some(true) => r += 1,
                Some(false) => b += 1,
                None => n += 1,
            }
        }
        format!("for its route {r}, by MOBIL {b}, none {n}")
    };
    let changed: std::collections::HashSet<u64> = firsts.iter().map(|f| f.id).collect();
    println!(
        "  first change on a later link: of those by MOBIL alone, {}; of every vehicle that made no change in its first step, {}",
        onward(&mut mobil.iter().map(|f| f.id)),
        onward(&mut seen.keys().copied().filter(|id| !changed.contains(id)))
    );
    let misses = |ids: &mut dyn Iterator<Item = u64>| {
        let (mut n, mut any) = (0, 0);
        for id in ids {
            n += 1;
            any += usize::from(missed.contains_key(&id));
        }
        format!("{any} of {n}")
    };
    println!(
        "  missed a turn in micro, of {} seen, micro's log {}: of those by MOBIL alone through the whole path from the lane taken {}, from the lane left only {}; of every vehicle that made no change in its first step {}",
        missed.values().sum::<usize>(),
        log,
        misses(&mut mobil.iter().filter(|f| f.whole.1).map(|f| f.id)),
        misses(&mut mobil.iter().filter(|f| f.whole.0 && !f.whole.1).map(|f| f.id)),
        misses(&mut seen.keys().copied().filter(|id| !changed.contains(id)))
    );
    // A vehicle that changed lane in its first step came on to micro on the lane it left.
    for f in &firsts {
        start.insert(f.id, (f.on_course.0, f.whole.0));
    }
    let starts = |p: fn((bool, bool)) -> bool| {
        let ids: Vec<u64> = start.iter().filter(|(_, &s)| p(s)).map(|(&id, _)| id).collect();
        let n: usize = ids.iter().filter_map(|id| missed.get(id)).sum();
        format!("{}, of which missed a turn {} ({n} misses)", ids.len(), ids.iter().filter(|id| missed.contains_key(id)).count())
    };
    println!(
        "  came on to micro on a lane through the whole path {}; on course but not through it {}; off course {}",
        starts(|s| s.1),
        starts(|s| s.0 && !s.1),
        starts(|s| !s.0 && !s.1)
    );
    let back: Vec<f64> = mobil.iter().filter_map(|f| if let Next::Back { after, .. } = f.next { Some(after) } else { None }).collect();
    println!(
        "  next on that link: back to the lane it came on {}, {} for its route, the median after {:.2} s; to another lane {}, {} for its route; left the link {}; still on it {}",
        back.len(),
        count(&|f| matches!(f.next, Next::Back { urged: true, .. })),
        median(back.clone()),
        count(&|f| matches!(f.next, Next::Other { .. })),
        count(&|f| f.next == Next::Other { urged: true }),
        count(&|f| f.next == Next::Left),
        count(&|f| f.next == Next::Watching)
    );
    let show = |f: &First| {
        let gap = |g: Gap| g.map_or("nothing ahead".to_string(), |(g, v)| format!("{g:.1} m to one at {v:.2} m/s"));
        let next = match f.next {
            Next::Back { urged, after } => format!("back after {after:.2} s{}", if urged { " for its route" } else { " by MOBIL" }),
            Next::Other { urged } => format!("to another lane{}", if urged { " for its route" } else { " by MOBIL" }),
            Next::Left => "left the link".to_string(),
            Next::Watching => "still on it".to_string(),
        };
        format!(
            "    {} at {:.2} s: {}->{} at {:.2} m/s, {} in the lane left, {} in the lane taken; lines {}->{}; on course {}->{}; {next}",
            f.id,
            f.t,
            f.from.0,
            f.to.0,
            f.v,
            gap(f.gaps.0),
            gap(f.gaps.1),
            line(f.green.0),
            line(f.green.1),
            f.on_course.0,
            f.on_course.1
        )
    };
    println!("  the first few by MOBIL alone:");
    for f in mobil.iter().take(6) {
        println!("{}", show(f));
    }
    Ok(())
}
