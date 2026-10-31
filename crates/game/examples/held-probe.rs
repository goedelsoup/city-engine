//! Which of the starter city's micro vehicles its walkers hold, over its first `minutes` of game
//! time (default 60), on the game's defaults at the lens's top speed. A vehicle is held while
//! micro finds it stopping at its lane's end for a crossing in use, with no leader before it and
//! its line, if any, green; it is queued behind a held vehicle while it stands on the same lane
//! further back, and is counted again if a lane beside it leads on to the link its route takes
//! next, as micro moves no vehicle off its course; those are split again by why micro kept them
//! from each lane beside that leads on, as its last step weighed it, and where it did not weigh
//! the lane, whether that lane leads onto none that goes on to the link after, by the vehicle's
//! movement at the junction after. Each is split by its movement at that lane's end: right, left or through by
//! the turn from its lane's link to the next lane's on its route, or leaving where its route
//! ends there. A vehicle stands below 0.1 m/s. Then every vehicle-second standing on micro,
//! beside the same city's with no walkers, run alongside, by what it stands for: walkers, held
//! or queued behind a held vehicle; a line that is not green, at it or queued on its lane; or
//! neither, which is a queue moving off, a turn giving way, or a queue backed up from the next
//! link. Each is given too for a link's first lane, its kerb lane. Last, for both, the vehicles
//! that crossed the end of a left-turn lane, by when in the cycle: on the arrow, on the
//! permissive green after it, or on amber or red; and the vehicle-seconds left-turners stood on
//! that green with their lane's line open and no walker ahead. And for both, the vehicle-seconds
//! micro's vehicles waited at their lane's end to give way, by movement, split by whether a
//! crossing in use would hold them there too, which a vehicle giving way does not ask. Only
//! left-turn lanes give way, and a vehicle bound for an empty one waits at its end from the lane
//! before, so is counted by its movement there, through. SEED, if set, draws the lens's routes,
//! in both cities, from another seed than the game's; the walkers keep theirs. A probe; output is
//! evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example held-probe -- [minutes]

use std::collections::HashMap;

use game::city::Phase;
use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::{Kept, MicroSim, Route, Vehicle};
use sim_core::network::{LaneGraph, LaneId};

const STANDING: f64 = 0.1;
const MOVES: [&str; 4] = ["right", "through", "left", "leaving"];
const KEPT: [&str; 7] = [
    "nothing: not weighed, or just moved there",
    "a neighbour had moved",
    "no room",
    "own braking",
    "the new follower's braking",
    "braking across the junction",
    "incentive not above 0",
];

/// The index into `KEPT` of why micro kept a vehicle from `lane`, by its last step's record.
fn kept_why(m: &MicroSim, id: u64, lane: LaneId) -> usize {
    match m.kept_lanes().iter().find(|k| k.0 == id && k.1 == lane).map(|k| k.2) {
        None => 0,
        Some(Kept::Busy) => 1,
        Some(Kept::NoRoom) => 2,
        Some(Kept::OwnBraking) => 3,
        Some(Kept::Follower) => 4,
        Some(Kept::Across) => 5,
        Some(Kept::Incentive(_)) => 6,
    }
}

/// The unit step a lane's link takes across the plan, from its start to its end.
fn heading(g: &LaneGraph, lane: LaneId) -> [f64; 2] {
    let l = g.link(g.lane(lane).link);
    let (a, b) = (g.junction(l.from).position, g.junction(l.to).position);
    let d = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    [(b[0] - a[0]) / d, (b[1] - a[1]) / d]
}

/// A vehicle's movement at its lane's end, by index into `MOVES`.
fn movement(m: &MicroSim, v: &Vehicle) -> usize {
    let g = m.graph();
    let next = match v.route() {
        Route::Path(p) => p.get(v.leg() + 1).copied(),
        Route::Follow => g.successors(v.lane).first().copied(),
    };
    let Some(next) = next else { return 3 };
    let (a, b) = (heading(g, v.lane), heading(g, next));
    let turn = a[0] * b[1] - a[1] * b[0];
    if turn < -0.5 {
        0
    } else if turn > 0.5 {
        2
    } else {
        1
    }
}

/// The lanes beside the vehicle's on its link that lead on to the link its route takes next,
/// which micro needs before it lets it change lane there; micro asks too that the lane it
/// enters there leads on to the link after, which this does not.
fn may_change(m: &MicroSim, v: &Vehicle) -> Vec<LaneId> {
    let g = m.graph();
    let Route::Path(p) = v.route() else { return Vec::new() };
    let Some(&next) = p.get(v.leg() + 1) else { return Vec::new() };
    let (lanes, i) = (&g.link(g.lane(v.lane).link).lanes, g.lane(v.lane).index);
    [i.checked_sub(1), Some(i + 1)]
        .into_iter()
        .flatten()
        .filter_map(|k| lanes.get(k).copied())
        .filter(|&l| g.successors(l).iter().any(|&m| g.lane(m).link == g.lane(next).link))
        .collect()
}

/// Whether `beside` leads onto no lane of the link after `v`'s lane's that goes on to the link
/// its route takes after that, and if so the vehicle's movement, by index into `MOVES`, from
/// that next link to the one after. None where its route ends on the next link.
fn dead_end_beside(m: &MicroSim, v: &Vehicle, beside: LaneId) -> Option<usize> {
    let g = m.graph();
    let Route::Path(p) = v.route() else { return None };
    let (&next, &after) = (p.get(v.leg() + 1)?, p.get(v.leg() + 2)?);
    let (next_link, after_link) = (g.lane(next).link, g.lane(after).link);
    let leads_on = g
        .successors(beside)
        .iter()
        .filter(|&&l| g.lane(l).link == next_link)
        .any(|&l| g.successors(l).iter().any(|&a| g.lane(a).link == after_link));
    if leads_on {
        return None;
    }
    let (a, b) = (heading(g, next), heading(g, after));
    let turn = a[0] * b[1] - a[1] * b[0];
    Some(if turn < -0.5 {
        0
    } else if turn > 0.5 {
        2
    } else {
        1
    })
}

/// Whether `lane` is its link's first, the kerb lane.
fn first_lane(m: &MicroSim, lane: LaneId) -> bool {
    m.graph().link(m.graph().lane(lane).link).lanes.first() == Some(&lane)
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let seed = match std::env::var("SEED") {
        Ok(s) => Some(s.parse::<u64>().map_err(|_| format!("not a seed: {s}"))?),
        Err(_) => None,
    };
    let build = |city: &StarterCity| -> Result<Game, String> {
        let (micro, meso, macro_) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
        Ok(match seed {
            Some(s) => Game::with_seed(city, micro, &meso, &macro_, s),
            None => Game::new(city, micro, &meso, &macro_),
        })
    };
    let mut g = match seed {
        Some(_) => {
            let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
            let mut g = build(&StarterCity::parse(&text)?)?;
            g.set_walkers(&PedestrianDefaults::load(&root)?)?;
            g
        }
        None => Game::load(&root)?,
    };
    g.set_speed(LENS_MAX_SPEED);
    let mut alone = build(g.city())?;
    alone.set_speed(LENS_MAX_SPEED);
    // Vehicle-seconds: held, of them standing, in a link's first lane, queued behind a held
    // vehicle by its own movement and by the held one's; and standing on micro by what for and
    // movement, with walkers and without.
    let (mut held, mut held_standing, mut behind, mut behind_by_head) = ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
    let (mut kerb_heads, mut behind_free) = ([0.0; 4], [0.0; 4]);
    // Of those with a lane beside that leads on, the vehicle-seconds by why micro kept them from
    // it, a lane at a time, by movement.
    let mut behind_kept = [[0.0; 4]; 7];
    // Of those not weighed, the vehicle-seconds whose lane beside leads onto none that goes on
    // to the link after, by the movement at the junction after.
    let mut unweighed_dead_end = [0.0; 4];
    let mut standing = [[[0.0; 4]; 3]; 2];
    let mut standing_kerb = [[[0.0; 4]; 3]; 2];
    // Giving way, by movement: with walkers holding it too and without, in each game.
    let mut yielding = [[[0.0; 4]; 2]; 2];
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        alone.frame(MICRO_STEP / LENS_MAX_SPEED);
        for (((game, sum), kerb), yielding) in [&g, &alone].into_iter().zip(&mut standing).zip(&mut standing_kerb).zip(&mut yielding) {
            let m = game.lens().micro();
            let t = m.time();
            for &(id, walkers) in m.giving_way() {
                if let Some(v) = m.vehicle(id) {
                    yielding[usize::from(walkers)][movement(m, v)] += MICRO_STEP;
                }
            }
            let held_at: HashMap<LaneId, f64> =
                m.held_for_walkers().iter().filter_map(|id| m.vehicle(*id)).map(|h| (h.lane, h.s)).collect();
            for v in m.vehicles().iter().filter(|v| v.v < STANDING) {
                let why = if held_at.get(&v.lane).is_some_and(|&s| s >= v.s) {
                    0
                } else if v.stopping_for().is_some() || m.stop_line(v.lane).is_some_and(|l| !l.is_green(t)) {
                    1
                } else {
                    2
                };
                sum[why][movement(m, v)] += MICRO_STEP;
                if first_lane(m, v.lane) {
                    kerb[why][movement(m, v)] += MICRO_STEP;
                }
            }
        }
        let m = g.lens().micro();
        let by_id: HashMap<u64, &Vehicle> = m.vehicles().iter().map(|v| (v.id, v)).collect();
        let mut by_lane: HashMap<LaneId, Vec<&Vehicle>> = HashMap::new();
        for v in m.vehicles() {
            by_lane.entry(v.lane).or_default().push(v);
        }
        for id in m.held_for_walkers() {
            let Some(&h) = by_id.get(id) else { continue };
            let hm = movement(m, h);
            held[hm] += MICRO_STEP;
            if h.v < STANDING {
                held_standing[hm] += MICRO_STEP;
            }
            // The kerb lane: the rightmost of its link's lanes, by lane index.
            if first_lane(m, h.lane) {
                kerb_heads[hm] += MICRO_STEP;
            }
            for f in by_lane[&h.lane].iter().filter(|f| f.s < h.s && f.v < STANDING) {
                behind[movement(m, f)] += MICRO_STEP;
                let beside = may_change(m, f);
                if !beside.is_empty() {
                    behind_free[movement(m, f)] += MICRO_STEP;
                }
                for l in beside {
                    let why = kept_why(m, f.id, l);
                    behind_kept[why][movement(m, f)] += MICRO_STEP;
                    if let Some(turn) = dead_end_beside(m, f, l).filter(|_| why == 0) {
                        unweighed_dead_end[turn] += MICRO_STEP;
                    }
                }
                behind_by_head[hm] += MICRO_STEP;
            }
        }
    }
    let log = g.lens().micro().log();
    let lefts = |game: &Game| {
        let (m, s) = (game.lens().micro(), &game.city().signals);
        let mut by_when = [0usize; 3];
        for c in &m.log().crossings {
            let p = game.city().phase_of(m.graph(), c.lane);
            if !matches!(p, Phase::EastWestLeft | Phase::NorthSouthLeft) {
                continue;
            }
            let at = (c.t - MICRO_STEP).rem_euclid(s.cycle);
            let start = s.green(p).0;
            by_when[if c.on_amber || c.on_red {
                2
            } else if at >= start && at < start + s.left_arrow {
                0
            } else {
                1
            }] += 1;
        }
        by_when
    };
    let (lw, ln) = (lefts(&g), lefts(&alone));
    println!(
        "vehicles crossing the end of a left-turn lane, on the arrow / on the permissive green / on amber or red: with walkers {} / {} / {}, with none {} / {} / {}",
        lw[0], lw[1], lw[2], ln[0], ln[1], ln[2]
    );
    println!("{minutes} min, vehicle-seconds by movement at the lane's end: {}", MOVES.join(" / "));
    let row = |name: &str, x: &[f64; 4]| {
        let t: f64 = x.iter().sum();
        println!("{name}: {} = {t:.0}", x.iter().map(|s| format!("{s:.0}")).collect::<Vec<_>>().join(" / "));
    };
    row("held for walkers", &held);
    println!("  (micro's log: {:.0})", log.held_for_walkers);
    row("  of it standing", &held_standing);
    row("  of it in the link's first lane", &kerb_heads);
    row("standing behind a held vehicle, by its own movement", &behind);
    row("  of it with a lane beside that leads to the link its route takes next", &behind_free);
    for (why, k) in KEPT.iter().zip(&behind_kept) {
        row(&format!("    from a lane beside, kept by {why}"), k);
    }
    row(
        "      of it not weighed, that lane leading onto none that goes on to the link after, by the movement at the junction after",
        &unweighed_dead_end,
    );
    row("  by the held vehicle's movement", &behind_by_head);
    for (name, y) in [("with walkers", &yielding[0]), ("with none", &yielding[1])] {
        println!("giving way on micro {name}:");
        row("  with no walker to hold it", &y[0]);
        row("  with a crossing in use that would hold it too", &y[1]);
    }
    for (name, s, k) in [("with walkers", &standing[0], &standing_kerb[0]), ("with none", &standing[1], &standing_kerb[1])] {
        println!("standing on micro {name}:");
        for (why, s, k) in [("for walkers", &s[0], &k[0]), ("for a line not green", &s[1], &k[1]), ("for neither", &s[2], &k[2])] {
            row(&format!("  {why}"), s);
            row("    of it in the link's first lane", k);
        }
    }
    Ok(())
}
