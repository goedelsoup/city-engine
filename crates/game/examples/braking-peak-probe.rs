//! Who asked a run's hardest braking, and what its leader did in the seconds before. The merge
//! probe reads, under the heavy driver the authors' simulator has (T × 1.1, a × 0.8, 10 m), one
//! car asked 115 m/s² by the Leader term for one step at 16.09 m/s with 5.3 m to its leader,
//! 10.3 m short of its line. This probe drives the same city under the same drivers twice:
//! first to find the run's hardest asked braking, the car asked it and the vehicle nearest ahead
//! of it then, and second to print both, step by step, over the seconds before and after: lane,
//! position, speed, gap, the line ahead and its state (amber apart from red), the line each has
//! decided to stop at, every lane change, let-in and fall-in that names either, and what each
//! step asked of the car and by which term, with every vehicle near it at the peak.
//!
//! `census` reads every driver A–F instead: each vehicle the lens puts on at a lane's start, the
//! vehicle then on a lane before it whose route goes on into it, the IDM's ask of that follower
//! with the new vehicle as its leader, what closing evenly within the gap less s0 would need,
//! whether the new vehicle changed lane in the step, whether the follower was held at its own
//! line, and the engine's own hardest ask that step.
//!
//! A probe; output is evidence about the engine, never about cities. Nothing here changes what
//! the game plays by.
//!
//!     cargo run --release -p game --example braking-peak-probe -- [driver A-F | census] [minutes] [before s] [after s]

use game::{
    busiest_hour, FleetDefaults, Game, HeavyComparatorDefaults, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults,
    StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::idm::IdmParams;
use sim_core::micro::{Hardest, MicroSim, Route, Vehicle};
use sim_core::network::LaneId;

/// Around the peak, s: the steps whose neighbourhood is printed.
const NEAR: f64 = 0.15;

/// A run's hardest ask: when, the engine's record of it, and the vehicle then nearest ahead.
type Peak = (f64, Hardest, Option<(u64, f64)>);

fn game(root: &std::path::Path, city: &StarterCity, heavy: Option<&FleetDefaults>) -> Result<Game, String> {
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(root)?, MesoDefaults::load(root)?, MacroDefaults::load(root)?);
    let mut g = Game::new(city, micro_d, &meso_d, &macro_d);
    if let Some(fleet) = heavy {
        g.set_fleet(fleet, &macro_d);
    }
    g.set_walkers(&PedestrianDefaults::load(root)?)?;
    g.set_speed(LENS_MAX_SPEED);
    Ok(g)
}

/// The vehicle nearest ahead of `v` on its own lane, and the gap to its rear, m.
fn ahead(m: &MicroSim, v: &Vehicle) -> Option<(u64, f64)> {
    m.vehicles()
        .iter()
        .filter(|o| o.id != v.id && o.lane == v.lane && o.s > v.s)
        .map(|o| (o.id, o.s - o.driver().length - v.s))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

fn line_state(m: &MicroSim, lane: LaneId, t: f64) -> &'static str {
    match m.stop_line(lane) {
        Some(l) if l.is_green(t) => "green",
        Some(l) if l.is_amber(t) => "amber",
        Some(_) => "red",
        None if m.yields_to(lane).is_some() => "give-way",
        None => "none",
    }
}

fn row(m: &MicroSim, who: &str, v: &Vehicle, t: f64, prev_v: Option<f64>, dt: f64) {
    let g = m.graph();
    let gap = ahead(m, v).map_or("-".to_string(), |(id, gap)| format!("{gap:7.3} to {id}"));
    let applied = prev_v.map_or(f64::NAN, |p| (p - v.v) / dt);
    println!(
        "  {t:8.2} {who:<6} {:>5} lane {:>4} link {:>3} s {:7.3}/{:6.2} to end {:6.3} v {:6.3} applied {:8.3} line {:<8} stopping {:<5} from {:<5} gap {}",
        v.id,
        v.lane.0,
        g.lane(v.lane).link.0,
        v.s,
        g.lane_length(v.lane),
        g.lane_length(v.lane) - v.s,
        v.v,
        applied,
        line_state(m, v.lane, t),
        v.stopping_for().map_or("-".to_string(), |l| l.0.to_string()),
        v.from().map_or("-".to_string(), |l| l.0.to_string()),
        gap,
    );
}

/// One vehicle put onto a lane's start with a follower on a lane leading into it.
struct Insert {
    /// The IDM's ask of the follower at the gap to the new rear, m/s².
    asked: f64,
    /// What the follower would need, braking evenly, to come down to the new vehicle's speed
    /// within the gap less s0, m/s²: the test the insert passed.
    even: f64,
    gap: f64,
    v: f64,
    v_new: f64,
    heavy: bool,
    /// Whether the new vehicle changed lane in the step that moved it.
    moved: bool,
    /// The step's hardest ask as the engine logged it, when it was this follower's.
    engine: Option<f64>,
    /// Whether the follower was stopping at its own lane's line.
    held: bool,
}

/// Every insert under one heavy driver (none for cars only): each new vehicle on a lane's start,
/// and each vehicle then on a lane leading into it, read at the step's start, as the IDM reads it.
fn census(
    root: &std::path::Path,
    city: &StarterCity,
    fleet: Option<&FleetDefaults>,
    steps: usize,
) -> Result<(Vec<Insert>, usize, f64), String> {
    let dt = MICRO_STEP;
    let mut g = game(root, city, fleet)?;
    let mut known: std::collections::HashSet<u64> = Default::default();
    let mut prev: std::collections::HashMap<u64, (LaneId, f64, f64)> = Default::default();
    let mut out = Vec::new();
    let mut inserted = 0usize;
    for _ in 0..steps {
        g.frame(dt / LENS_MAX_SPEED);
        let m = g.lens().micro();
        let gr = m.graph();
        // Lanes leading into each lane, found once a run would do; here per step, few lanes.
        // A vehicle put on at a lane's start and moved one step: the lens's inserts. One placed
        // further along, when a link comes into the lens, is placed clear of the start.
        for o in m.vehicles().iter().filter(|o| !known.contains(&o.id) && o.from().is_none() && o.s <= o.v * dt + 1e-6) {
            inserted += 1;
            // Where it stood when the step that moved it began: at its lane's start.
            // A follower is one whose route goes on from its lane to the new vehicle's: the
            // leader search reads only lanes of a vehicle's route.
            let followers = prev.iter().filter(|(_, &(lane, ..))| gr.successors(lane).contains(&o.lane));
            for (&fid, &(lane, s, v)) in followers {
                let Some(f) = m.vehicle(fid) else { continue };
                let next = match f.route() {
                    Route::Path(p) => p.iter().position(|&l| l == lane).and_then(|k| p.get(k + 1)).copied(),
                    Route::Follow => gr.successors(lane).first().copied(),
                };
                if next != Some(o.lane) {
                    continue;
                }
                let q = f.driver();
                let gap = gr.lane_length(lane) - s - o.driver().length;
                // Its speed at the step's start, as the insert gave it: put on at v and moved
                // one step, its speed then is close to the one it was put on at.
                let v_new = o.v;
                let asked = -q.acceleration(v, gap.max(1e-3), v_new);
                let room = gap - q.s0;
                // Closing on a leader holding its speed: the relative speed lost within the room.
                let even = if v <= v_new {
                    0.0
                } else if room <= 0.0 {
                    f64::INFINITY
                } else {
                    (v - v_new).powi(2) / (2.0 * room)
                };
                // Whether it changed lane in the step that moved it: then the lane it was put on
                // is not the one it is on, and this follower never read it there.
                let moved = m.changed_lanes().iter().any(|c| c.0 == o.id);
                // The engine's own hardest ask that step, if it was this follower's.
                let engine = m.hardest_asked().filter(|h| h.vehicle == fid).map(|h| h.asked);
                // Whether the follower stops at its own lane's line: then the engine asks it the
                // line's term, not the new vehicle's, as a lane change's check reads it.
                let held = f.stopping_for() == Some(lane);
                out.push(Insert { asked, even, gap, v, v_new, heavy: f.heavy(), moved, engine, held });
            }
        }
        known = m.vehicles().iter().map(|o| o.id).collect();
        prev = m.vehicles().iter().map(|o| (o.id, (o.lane, o.s, o.v))).collect();
    }
    let applied = g.lens().micro().log().max_braking_applied;
    Ok((out, inserted, applied))
}

fn census_table(
    root: &std::path::Path,
    city: &StarterCity,
    fleet: &FleetDefaults,
    drivers: &[(&str, Option<IdmParams>)],
    steps: usize,
) -> Result<(), String> {
    println!(
        "{:<44} {:>7} {:>7} {:>6} {:>6} {:>6} {:>9} {:>8} {:>8} {:>7} {:>9}",
        "driver", "inserts", "w/ foll", ">4", ">8", ">100", "asked max", "gap", "v", "v new", "even need"
    );
    for (name, heavy) in drivers {
        let f = heavy.map(|h| FleetDefaults { heavy: h, ..*fleet });
        let (ins, n, _) = census(root, city, f.as_ref(), steps)?;
        let over = |x: f64| ins.iter().filter(|i| i.asked > x).count();
        let top = ins.iter().max_by(|a, b| a.asked.total_cmp(&b.asked));
        match top {
            Some(t) => println!(
                "{name:<44} {n:>7} {:>7} {:>6} {:>6} {:>6} {:>9.2} {:>8.3} {:>8.3} {:>7.3} {:>9.3}{}",
                ins.len(),
                over(4.0),
                over(8.0),
                over(100.0),
                t.asked,
                t.gap,
                t.v,
                t.v_new,
                t.even,
                if t.heavy { " (heavy follower)" } else { "" }
            ),
            None => println!("{name:<44} {n:>7} {:>7}", 0),
        }
        let mut hard: Vec<&Insert> = ins.iter().filter(|i| i.asked > 8.0).collect();
        hard.sort_by(|a, b| b.asked.total_cmp(&a.asked));
        for i in hard.iter().take(5) {
            println!(
                "    asked {:8.2} at gap {:6.3} m, {:6.3} m/s behind one put on at {:6.3}; closing evenly within the gap less s0 needs {:6.3}; new one changed lane: {}; follower held at its own line: {}; engine's hardest that step: {}",
                i.asked,
                i.gap,
                i.v,
                i.v_new,
                i.even,
                i.moved,
                i.held,
                i.engine.map_or("another vehicle's".to_string(), |a| format!("{a:.2}, this follower's"))
            );
        }
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let which = args.next().unwrap_or_else(|| "C".into());
    if which == "census" {
        let minutes: f64 = args.next().map_or(Ok(20.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
        let root = pack::repo_root()?;
        let micro = MicroDefaults::load(&root)?;
        let car = micro.idm.1;
        let fleet = FleetDefaults::load(&root, &micro)?;
        let c = HeavyComparatorDefaults::load(&root)?.comparators;
        let game_heavy = fleet.heavy;
        let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
        let mut city = StarterCity::parse(&text)?;
        let peak = busiest_hour(&city, &MacroDefaults::load(&root)?);
        city.demand.starts_at = peak as f64;
        println!("braking peak probe — inserts: each vehicle the lens puts on a lane's start, and the IDM's ask of each vehicle then on a lane leading into it, the starter city from hour {peak} for {minutes} minutes");
        let drivers: [(&str, Option<IdmParams>); 6] = [
            ("A game: car set, 12 m, v0 x 0.667", Some(game_heavy)),
            ("B errata freeway column, 12 m", Some(c.freeway_truck(car, game_heavy.length))),
            ("C simulator rule: T x 1.1, a x 0.8, 10 m", Some(c.simulator_truck(car))),
            ("D car set with T 2 s, 12 m", Some(c.order_truck(car, game_heavy.length))),
            ("E semitrailer: column, 19.8 m, a 0.57", Some(c.semitrailer(car))),
            ("F game's driving, 19.8 m", Some(IdmParams { length: c.semitrailer_length, ..game_heavy })),
        ];
        return census_table(&root, &city, &fleet, &drivers, (minutes * 60.0 / MICRO_STEP).round() as usize);
    }
    let minutes: f64 = args.next().map_or(Ok(20.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let before: f64 = args.next().map_or(Ok(6.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let after: f64 = args.next().map_or(Ok(1.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let micro = MicroDefaults::load(&root)?;
    let car = micro.idm.1;
    let mut fleet = FleetDefaults::load(&root, &micro)?;
    let c = HeavyComparatorDefaults::load(&root)?.comparators;
    let game_heavy = fleet.heavy;
    let heavy: IdmParams = match which.as_str() {
        "A" => game_heavy,
        "B" => c.freeway_truck(car, game_heavy.length),
        "C" => c.simulator_truck(car),
        "D" => c.order_truck(car, game_heavy.length),
        "E" => c.semitrailer(car),
        "F" => IdmParams { length: c.semitrailer_length, ..game_heavy },
        other => return Err(format!("driver {other}: one of A-F")),
    };
    fleet.heavy = heavy;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let peak = busiest_hour(&city, &MacroDefaults::load(&root)?);
    city.demand.starts_at = peak as f64;
    let dt = MICRO_STEP;
    let steps = (minutes * 60.0 / dt).round() as usize;
    println!("braking peak probe — driver {which}, the starter city from hour {peak} for {minutes} minutes");

    // First pass: the run's hardest asked braking, and who was nearest ahead of the car then.
    let mut g = game(&root, &city, Some(&fleet))?;
    let mut top: Option<Peak> = None;
    for _ in 0..steps {
        g.frame(dt / LENS_MAX_SPEED);
        let m = g.lens().micro();
        if let Some(h) = m.hardest_asked() {
            if top.as_ref().is_none_or(|(_, t, _)| h.asked > t.asked) {
                let near = m.vehicle(h.vehicle).and_then(|v| ahead(m, v));
                top = Some((m.time(), h, near));
            }
        }
    }
    let Some((at, h, near)) = top else { return Err("no braking asked".into()) };
    println!(
        "the run's hardest: {:.3e} m/s² at t {at:.2} s, asked of {} by {:?} reading {:.4} m at {:.3} m/s; nearest ahead on its lane after that step: {}",
        h.asked,
        h.vehicle,
        h.by,
        h.measure,
        h.v,
        near.map_or("none".to_string(), |(id, gap)| format!("{id}, gap {gap:.3} m")),
    );
    let leader = near.map(|(id, _)| id);
    let ids: Vec<u64> = std::iter::once(h.vehicle).chain(leader).collect();

    // Second pass: the same run, printed around the peak.
    println!();
    println!("each step's end from {:.2} s to {:.2} s: the car asked it, and its leader then", at - before, at + after);
    let mut g = game(&root, &city, Some(&fleet))?;
    let mut prev: std::collections::HashMap<u64, f64> = Default::default();
    for _ in 0..steps {
        g.frame(dt / LENS_MAX_SPEED);
        let m = g.lens().micro();
        let t = m.time();
        if t < at - before - 1e-9 {
            prev = ids.iter().filter_map(|&id| m.vehicle(id).map(|v| (id, v.v))).collect();
            continue;
        }
        if t > at + after + 1e-9 {
            break;
        }
        for (k, &id) in ids.iter().enumerate() {
            match m.vehicle(id) {
                Some(v) => row(m, if k == 0 { "car" } else { "leader" }, v, t, prev.get(&id).copied(), dt),
                None => println!("  {t:8.2} {:<6} {id:>5} not on the micro tier", if k == 0 { "car" } else { "leader" }),
            }
        }
        if let Some(hh) = m.hardest_asked().filter(|hh| ids.contains(&hh.vehicle)) {
            println!("           step's hardest ask {:.3} of {} by {:?} reading {:.4} m", hh.asked, hh.vehicle, hh.by, hh.measure);
        }
        for &(id, from, to, route) in m.changed_lanes() {
            if ids.contains(&id) {
                println!("           {id} changed lane {} -> {} ({})", from.0, to.0, if route { "for its route" } else { "MOBIL" });
            }
        }
        for &(a, b) in m.letting_in() {
            if ids.contains(&a) || ids.contains(&b) {
                println!("           {a} letting in {b}");
            }
        }
        for &(a, b) in m.falling_in() {
            if ids.contains(&a) || ids.contains(&b) {
                println!("           {a} falling in behind {b}");
            }
        }
        for &(a, b, gap, k) in m.across_leaders() {
            if ids.contains(&a) {
                println!("           {a} reads across leader {b} at gap {gap:.3} ({k} lanes on)");
            }
        }
        for &(a, b, gap) in m.close_gaps() {
            if ids.contains(&a) {
                println!("           {a} closer than s0 behind {b}: {gap:.3}");
            }
        }
        // Around the peak, everything on the car's link and on the lanes after its lane.
        if (t - at).abs() < NEAR + 1e-9 {
            if let Some(car) = m.vehicle(h.vehicle) {
                let gr = m.graph();
                let link = gr.lane(car.lane).link;
                let next: Vec<LaneId> = gr.successors(car.lane).to_vec();
                for o in m.vehicles().iter().filter(|o| o.id != car.id && (gr.lane(o.lane).link == link || next.contains(&o.lane))) {
                    println!(
                        "           near {:>5} lane {:>4} link {:>3} s {:7.3} rear {:7.3} v {:6.3} heavy {} from {}",
                        o.id,
                        o.lane.0,
                        gr.lane(o.lane).link.0,
                        o.s,
                        o.s - o.driver().length,
                        o.v,
                        o.heavy(),
                        o.from().map_or("-".to_string(), |l| l.0.to_string()),
                    );
                }
                for &(id, from, to, route) in m.changed_lanes() {
                    if gr.lane(from).link == link || gr.lane(to).link == link {
                        println!(
                            "           near {id} changed lane {} -> {} ({})",
                            from.0,
                            to.0,
                            if route { "for its route" } else { "MOBIL" }
                        );
                    }
                }
            }
        }
        prev = ids.iter().filter_map(|&id| m.vehicle(id).map(|v| (id, v.v))).collect();
    }
    Ok(())
}
