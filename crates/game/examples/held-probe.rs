//! Which of the starter city's micro vehicles its walkers hold, over its first `minutes` of game
//! time (default 60), on the game's defaults at the lens's top speed. A vehicle is held while
//! micro finds it stopping at its lane's end for a crossing in use, with no leader before it and
//! its line, if any, green; it is queued behind a held vehicle while it stands on the same lane
//! further back. Each is split by its movement at that lane's end: right, left or through by
//! the turn from its lane's link to the next lane's on its route, or leaving where its route
//! ends there. A vehicle stands below 0.1 m/s. Then every vehicle-second standing on micro,
//! beside the same city's with no walkers, run alongside, by what it stands for: walkers, held
//! or queued behind a held vehicle; a line that is not green, at it or queued on its lane; or
//! neither, which is a queue moving off, a turn giving way, or a queue backed up from the next
//! link. Each is given too for a link's first lane, its kerb lane. A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example held-probe -- [minutes]

use std::collections::HashMap;

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::micro::{MicroSim, Route, Vehicle};
use sim_core::network::{LaneGraph, LaneId};

const STANDING: f64 = 0.1;
const MOVES: [&str; 4] = ["right", "through", "left", "leaving"];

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

/// Whether `lane` is its link's first, the kerb lane.
fn first_lane(m: &MicroSim, lane: LaneId) -> bool {
    m.graph().link(m.graph().lane(lane).link).lanes.first() == Some(&lane)
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(60.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let mut g = Game::load(&root)?;
    g.set_speed(LENS_MAX_SPEED);
    let mut alone = Game::new(g.city(), MicroDefaults::load(&root)?, &MesoDefaults::load(&root)?, &MacroDefaults::load(&root)?);
    alone.set_speed(LENS_MAX_SPEED);
    // Vehicle-seconds: held, of them standing, in a link's first lane, queued behind a held
    // vehicle by its own movement and by the held one's; and standing on micro by what for and
    // movement, with walkers and without.
    let (mut held, mut held_standing, mut behind, mut behind_by_head) = ([0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
    let mut kerb_heads = [0.0; 4];
    let mut standing = [[[0.0; 4]; 3]; 2];
    let mut standing_kerb = [[[0.0; 4]; 3]; 2];
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        alone.frame(MICRO_STEP / LENS_MAX_SPEED);
        for ((game, sum), kerb) in [&g, &alone].into_iter().zip(&mut standing).zip(&mut standing_kerb) {
            let m = game.lens().micro();
            let t = m.time();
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
                behind_by_head[hm] += MICRO_STEP;
            }
        }
    }
    let log = g.lens().micro().log();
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
    row("  by the held vehicle's movement", &behind_by_head);
    for (name, s, k) in [("with walkers", &standing[0], &standing_kerb[0]), ("with none", &standing[1], &standing_kerb[1])] {
        println!("standing on micro {name}:");
        for (why, s, k) in [("for walkers", &s[0], &k[0]), ("for a line not green", &s[1], &k[1]), ("for neither", &s[2], &k[2])] {
            row(&format!("  {why}"), s);
            row("    of it in the link's first lane", k);
        }
    }
    Ok(())
}
