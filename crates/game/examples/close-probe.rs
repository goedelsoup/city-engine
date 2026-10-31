//! Where micro's vehicles come closer behind another than their s0 in the starter city over its
//! first `minutes` of game time (default 10), on the game's defaults at the lens's top speed. An
//! episode is a follower and leader micro finds closer than the follower's s0 at the start of
//! consecutive steps. Each is put down to what last happened to the pair within `WINDOW` s
//! before it began: the follower changed lane in behind the leader, the leader changed lane in
//! front of it, the leader came onto the follower's lane from a lane other than the follower's
//! own at a lane's end, the leader is on a lane ahead of the follower's, or none of those. Last,
//! the pairs ever more than `DEEP` inside s0, closest first, with whether a follower's change was
//! for its route where the step's counts tell. With `SEED` set, the lens draws its routes from
//! that seed rather than the game's; seed 1 gives the game's own run. A probe; output is evidence about the engine,
//! never about cities.
//!
//!     [SEED=n] cargo run --release -p game --example close-probe -- [minutes]

use std::collections::HashMap;

use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, StarterCity, LENS_MAX_SPEED, MICRO_STEP};
use sim_core::network::LaneId;

const WINDOW: f64 = 5.0;
/// How far below s0 a gap must be for its pair to be listed, m.
const DEEP: f64 = 0.01;

/// What last happened to a vehicle's lane: a change of lane on its link, whether for its route
/// if the step's counts tell (every change that step was for a route, or none), and when; or a
/// lane's end crossed, from which lane and when.
#[derive(Clone, Copy)]
enum Moved {
    Changed(Option<bool>, f64),
    Crossed(LaneId, f64),
}

/// A pair once closer than s0 by more than `DEEP`: when first so; at its least gap, the gap and
/// the two speeds; its kind, and whether the follower's change was for its route.
struct Deep {
    t: f64,
    gap: f64,
    vf: f64,
    vl: f64,
    kind: usize,
    why: Option<bool>,
}

const KINDS: [&str; 5] = [
    "follower changed lane in behind",
    "leader changed lane in front",
    "leader came on from another lane at a lane's end",
    "leader on a lane ahead",
    "none of those: following",
];

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(10.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let mut g = match std::env::var("SEED") {
        Ok(s) => {
            let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
            let city = StarterCity::parse(&text)?;
            let (micro, meso, macro_) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?, MacroDefaults::load(&root)?);
            let mut g = Game::with_seed(&city, micro, &meso, &macro_, s.parse().map_err(|_| format!("not a seed: {s}"))?);
            g.set_walkers(&PedestrianDefaults::load(&root)?)?;
            g
        }
        Err(_) => Game::load(&root)?,
    };
    g.set_speed(LENS_MAX_SPEED);
    let mut lane: HashMap<u64, LaneId> = HashMap::new();
    let mut moved: HashMap<u64, Moved> = HashMap::new();
    // Each pair close at the last step's start, and the kind its episode was put down to.
    let mut open: HashMap<(u64, u64), usize> = HashMap::new();
    let mut episodes = [0usize; 5];
    let mut steps = [0usize; 5];
    let mut least = [f64::INFINITY; 5];
    let mut speeds = [0.0f64; 5];
    let mut deep: HashMap<(u64, u64), Deep> = HashMap::new();
    let (mut changes, mut for_routes) = (0usize, 0usize);
    while g.lens().time() < minutes * 60.0 - 1e-9 {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        let m = g.lens().micro();
        let t = m.time();
        let gr = m.graph();
        let mut now: HashMap<(u64, u64), usize> = HashMap::new();
        for &(f, l, gap) in m.close_gaps() {
            let (Some(fv), Some(lv)) = (m.vehicle(f), m.vehicle(l)) else { continue };
            let k = *open.entry((f, l)).or_insert_with(|| {
                let recent = |id| {
                    moved.get(&id).copied().filter(|m| match *m {
                        Moved::Changed(_, at) | Moved::Crossed(_, at) => t - at <= WINDOW,
                    })
                };
                let k = if fv.lane != lv.lane {
                    3
                } else if matches!(recent(f), Some(Moved::Changed(..))) {
                    0
                } else if matches!(recent(l), Some(Moved::Changed(..))) {
                    1
                } else if matches!(recent(l), Some(Moved::Crossed(from, _)) if lane.get(&f) != Some(&from)
                    && !matches!(moved.get(&f), Some(Moved::Crossed(ff, _)) if *ff == from))
                {
                    2
                } else {
                    4
                };
                episodes[k] += 1;
                speeds[k] += fv.v;
                k
            });
            steps[k] += 1;
            least[k] = least[k].min(gap);
            if gap < fv.driver().s0 - DEEP {
                let why = match moved.get(&f) {
                    Some(Moved::Changed(why, _)) if k == 0 => *why,
                    _ => None,
                };
                let e = deep.entry((f, l)).or_insert(Deep { t, gap, vf: fv.v, vl: lv.v, kind: k, why });
                if gap < e.gap {
                    (e.gap, e.vf, e.vl) = (gap, fv.v, lv.v);
                }
            }
            now.insert((f, l), k);
        }
        open = now;
        let log = m.log();
        let (dc, dr) = (log.lane_changes - changes, log.route_changes - for_routes);
        (changes, for_routes) = (log.lane_changes, log.route_changes);
        let why = if dr == dc {
            Some(true)
        } else if dr == 0 {
            Some(false)
        } else {
            None
        };
        for v in m.vehicles() {
            if let Some(&before) = lane.get(&v.id) {
                if before != v.lane {
                    let e = if gr.lane(before).link == gr.lane(v.lane).link { Moved::Changed(why, t) } else { Moved::Crossed(before, t) };
                    moved.insert(v.id, e);
                }
            }
            lane.insert(v.id, v.lane);
        }
    }
    let log = g.lens().micro().log();
    println!("{minutes} min: smallest gap {:.2} m, {} lane changes ({} for routes)", log.min_gap, log.lane_changes, log.route_changes);
    println!("  episodes closer than s0, by what happened within {WINDOW} s before:");
    for k in 0..5 {
        let mean = if episodes[k] > 0 { speeds[k] / episodes[k] as f64 } else { f64::NAN };
        println!(
            "    {}: {} episodes, {} steps, least {:.4} m, follower at {mean:.2} m/s as it began",
            KINDS[k], episodes[k], steps[k], least[k]
        );
    }
    let mut d: Vec<_> = deep.into_iter().collect();
    d.sort_by(|a, b| a.1.gap.total_cmp(&b.1.gap));
    println!("  {} pairs more than {DEEP} m inside s0; the closest:", d.len());
    for ((f, l), Deep { t, gap, vf, vl, kind, why }) in d.iter().take(12) {
        let why = match why {
            Some(true) => ", for its route",
            Some(false) => ", by MOBIL alone",
            None => "",
        };
        println!("    {f} behind {l} from {t:.1} s: {gap:.3} m, at {vf:.2} and {vl:.2} m/s, {}{why}", KINDS[*kind]);
    }
    let by_kind = |k: usize| d.iter().filter(|e| e.1.kind == k).count();
    let counts: Vec<String> = (0..5).map(|k| format!("{} {}", KINDS[k], by_kind(k))).collect();
    println!("  of those pairs: {}", counts.join(", "));
    let changed = |why: Option<bool>| d.iter().filter(|e| e.1.kind == 0 && e.1.why == why).count();
    println!(
        "  of the follower's changes, {} for its route, {} by MOBIL alone, {} untold",
        changed(Some(true)),
        changed(Some(false)),
        changed(None)
    );
    Ok(())
}
