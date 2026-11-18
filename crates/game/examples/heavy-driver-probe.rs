//! What the truck figures traffic-design holds, and its pack leaves out, would do to the game's
//! heavy vehicle, set beside the engine's own: the car set with 12 m and two thirds of the
//! car's v0 (`fleet-heavy-length`, `fleet-heavy-desired-speed-ratio`). The held figures are
//! read around the pack as comparators ([`game::HeavyComparatorDefaults`],
//! [`binding::HeavyDriverComparators`]): the errata's freeway truck column, the authors'
//! simulator's rule for making a truck from a car, the order of a truck's time gap, and the
//! tractor-semitrailer's Kentucky saturation headways, design length and 1970 acceleration.
//!
//! Two readings. First, the harness's one-lane signal approach with a queue of ten placed
//! standing at a red, the fourth vehicle a heavy one made each held way, discharging under the
//! `lankershim-queue-discharge` scenario's counting rules: each position's rear-to-rear headway,
//! the heavy's own and its follower's against the all-car queue's, and the passenger-car
//! equivalent they make beside the Kentucky 4.42 s over 2.19 s the corpus holds. Second, the
//! starter city from its busiest hour for some minutes under each heavy driver, with the game's
//! heavy share of trip ends and its walkers: the time-mean speed of the heavy vehicles and of
//! the cars on micro, how many stood, what left, the heavy metres' share, the run's closest
//! gap and hardest braking, and the overlaps sampled: on one lane, and across a junction under
//! a rear hanging back onto the lane it left.
//!
//! A probe; output is evidence about the engine, never about cities. Nothing here changes what
//! the game plays by.
//!
//!     cargo run --release -p game --example heavy-driver-probe -- [minutes]

use game::{
    busiest_hour, FleetDefaults, Game, HeavyComparatorDefaults, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults,
    StarterCity, LENS_MAX_SPEED, MICRO_STEP,
};
use sim_core::discharge::{DischargeObserver, DischargeRules};
use sim_core::idm::IdmParams;
use sim_core::micro::{MicroSim, Route, StopLine};
use sim_core::network::LaneGraph;

/// Vehicles placed standing in the queue.
const QUEUE: usize = 10;
/// The heavy vehicle's position in it, from 1 at the head: the first position the scenario counts.
const HEAVY_AT: usize = 4;
/// The harness's approach and exit, m, and the red the queue stands through, s: the harness's
/// green length, so the head stands as long as a Lankershim head would at most.
const APPROACH: f64 = 400.0;
const EXIT: f64 = 300.0;
const RED: f64 = 50.25;
/// Long enough for the slowest held truck to clear the exit before the line turns again, s.
const CYCLE: f64 = 400.0;
/// Bumper-to-bumper gap the queue is placed at, m: about the car set's jam distance.
const PLACED_GAP: f64 = 3.0;

/// One heavy driver to read: its name and set, or none for the all-car queue.
struct Config {
    name: &'static str,
    heavy: Option<IdmParams>,
}

/// What one placed queue did: each position's rear-to-rear headway from 2, s, the front
/// crossing speed at each position from 2, m/s, and how many queues the observer counted.
struct Discharged {
    headways: Vec<f64>,
    front_speeds: Vec<(usize, f64)>,
    queues: usize,
}

/// The scenario's counting rules, as conformance reads them from the pack, counted from
/// position 2 over the whole queue so that every position shows.
fn rules(td: &pack::Pack) -> Result<DischargeRules, String> {
    let s = td.scenarios.iter().find(|s| s.id == "lankershim-queue-discharge").ok_or("pack has no lankershim-queue-discharge")?;
    let p = |name: &str| s.get(name).and_then(|p| p.value).ok_or_else(|| format!("scenario has no {name}"));
    Ok(DischargeRules {
        first_position: 2,
        min_cars: QUEUE,
        head_standing_time: p("head_standing_time")?,
        head_distance: p("head_distance")?,
        move_off_within: p("move_off_within")?,
        held_past_line_window: p("held_past_line_window")?,
        standing_speed: p("standing_speed")?,
    })
}

/// A queue of `QUEUE` vehicles placed standing at a red on the harness's approach, the one at
/// `HEAVY_AT` driving by `heavy` where there is one, discharged on to the exit.
fn discharge(micro: &MicroDefaults, heavy: Option<IdmParams>, rules: DischargeRules) -> Result<Discharged, String> {
    let car = micro.idm.1;
    let mut g = LaneGraph::new();
    let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([APPROACH, 0.0]), g.add_junction([APPROACH + EXIT, 0.0]));
    let (approach, exit) = (g.add_link(a, b, APPROACH, 1), g.add_link(b, c, EXIT, 1));
    let (inl, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
    g.connect(inl, out);
    let mut sim = MicroSim::new(g, car, MICRO_STEP, micro.stop.1);
    if let Some((a, clear)) = micro.free_start {
        sim.set_free_start(a, clear);
    }
    sim.add_stop_line(StopLine { lane: inl, cycle: CYCLE, offset: 0.0, green_start: RED, green_end: CYCLE, amber: 0.0, hold: None });
    // The head's front within the rule's distance of the line, each vehicle behind it a placed
    // gap behind the one ahead.
    let mut front = APPROACH - 2.0;
    for position in 1..=QUEUE {
        let driver = if position == HEAVY_AT { heavy.unwrap_or(car) } else { car };
        let id = sim.place_as(inl, front, 0.0, Route::Path(vec![inl, out]), driver);
        if position == HEAVY_AT && heavy.is_some() {
            sim.set_heavy(id);
        }
        front -= driver.length + PLACED_GAP;
    }
    let mut obs = DischargeObserver::new(&sim, inl, out, rules);
    while sim.time() + 0.5 * sim.dt() < CYCLE && sim.log().exited < QUEUE {
        sim.step();
        obs.observe(&sim);
    }
    if sim.log().exited < QUEUE {
        return Err(format!("{} of {QUEUE} vehicles left by {CYCLE} s", sim.log().exited));
    }
    // The one queue counted is the head's: every vehicle standing behind it is its queue's.
    let counted = obs.counted();
    let Some(queue) = counted.first() else { return Err("the queue was not counted".into()) };
    if queue.len() != QUEUE - 1 {
        return Err(format!("the queue did not count whole: {} of {} positions", queue.len(), QUEUE - 1));
    }
    Ok(Discharged {
        headways: queue.iter().map(|&(_, h, _)| h).collect(),
        front_speeds: queue.iter().map(|&(k, _, v)| (k, v)).collect(),
        queues: counted.len(),
    })
}

/// What the starter city did over `minutes` from its busiest hour under `heavy`.
struct Drove {
    heavy_speed: f64,
    car_speed: f64,
    heavy_present: f64,
    car_present: f64,
    heavy_standing: f64,
    car_standing: f64,
    exited: usize,
    heavy_share: f64,
    min_gap: f64,
    max_braking: f64,
    max_braking_applied: f64,
    lane_changes: usize,
    /// Sampled pairs on one lane whose follower's front lay past its leader's rear, and how many
    /// of those had a heavy vehicle in them.
    overlaps: usize,
    heavy_overlaps: usize,
    /// Sampled pairs across a junction: a vehicle on a lane whose front lay past the rear of one
    /// gone on from that lane and still hanging back onto it, and how many had a heavy vehicle.
    cross_overlaps: usize,
    heavy_cross_overlaps: usize,
}

fn drive(root: &std::path::Path, city: &StarterCity, fleet: &FleetDefaults, minutes: f64) -> Result<Drove, String> {
    let (micro_d, meso_d, macro_d) = (MicroDefaults::load(root)?, MesoDefaults::load(root)?, MacroDefaults::load(root)?);
    let mut g = Game::new(city, micro_d, &meso_d, &macro_d);
    g.set_fleet(fleet, &macro_d);
    g.set_walkers(&PedestrianDefaults::load(root)?)?;
    g.set_speed(LENS_MAX_SPEED);
    let steps = (minutes * 60.0 / MICRO_STEP).round() as usize;
    let per_second = (1.0 / MICRO_STEP).round() as usize;
    let (mut hv, mut cv, mut hn, mut cn, mut hs, mut cs, mut samples) = (0.0, 0.0, 0usize, 0usize, 0usize, 0usize, 0usize);
    let (mut overlaps, mut heavy_overlaps) = (0usize, 0usize);
    let (mut cross_overlaps, mut heavy_cross_overlaps) = (0usize, 0usize);
    for step in 1..=steps {
        g.frame(MICRO_STEP / LENS_MAX_SPEED);
        if step % per_second == 0 {
            samples += 1;
            let micro = g.lens().micro();
            let mut by_lane: Vec<(usize, f64, f64, bool)> = Vec::new();
            // Rears hanging back over a junction onto the lane they left: that lane, where along
            // it the rear is, and whether the vehicle is heavy.
            let mut hanging: Vec<(usize, f64, bool)> = Vec::new();
            for v in micro.vehicles() {
                let standing = usize::from(v.v < 0.5);
                if v.heavy() {
                    (hv, hn, hs) = (hv + v.v, hn + 1, hs + standing);
                } else {
                    (cv, cn, cs) = (cv + v.v, cn + 1, cs + standing);
                }
                by_lane.push((v.lane.0, v.s, v.driver().length, v.heavy()));
                let rear = v.s - v.driver().length;
                if let Some(from) = v.from().filter(|_| rear < 0.0) {
                    hanging.push((from.0, micro.graph().lane_length(from) + rear, v.heavy()));
                }
            }
            by_lane.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
            for w in by_lane.windows(2) {
                let (follower, leader) = (w[0], w[1]);
                if follower.0 == leader.0 && leader.1 - leader.2 < follower.1 {
                    overlaps += 1;
                    heavy_overlaps += usize::from(follower.3 || leader.3);
                }
            }
            for &(lane, front, _, heavy) in &by_lane {
                for &(left, rear, h) in &hanging {
                    if left == lane && rear < front {
                        cross_overlaps += 1;
                        heavy_cross_overlaps += usize::from(heavy || h);
                    }
                }
            }
        }
    }
    let log = g.lens().micro().log();
    let metres: f64 = log.link_metres.iter().sum();
    Ok(Drove {
        heavy_speed: if hn > 0 { hv / hn as f64 } else { f64::NAN },
        car_speed: if cn > 0 { cv / cn as f64 } else { f64::NAN },
        heavy_present: hn as f64 / samples as f64,
        car_present: cn as f64 / samples as f64,
        heavy_standing: if hn > 0 { hs as f64 / hn as f64 } else { f64::NAN },
        car_standing: if cn > 0 { cs as f64 / cn as f64 } else { f64::NAN },
        exited: log.exited,
        heavy_share: if metres > 0.0 { log.heavy_link_metres.iter().sum::<f64>() / metres } else { f64::NAN },
        min_gap: log.min_gap,
        max_braking: log.max_braking,
        max_braking_applied: log.max_braking_applied,
        lane_changes: log.lane_changes,
        overlaps,
        heavy_overlaps,
        cross_overlaps,
        heavy_cross_overlaps,
    })
}

fn main() -> Result<(), String> {
    let minutes: f64 = std::env::args().nth(1).map_or(Ok(20.0), |a| a.parse().map_err(|e| format!("{a}: {e}")))?;
    let root = pack::repo_root()?;
    let micro = MicroDefaults::load(&root)?;
    let car = micro.idm.1;
    let fleet = FleetDefaults::load(&root, &micro)?;
    let c = HeavyComparatorDefaults::load(&root)?.comparators;
    let td = pack::load(&root.join("packs/traffic-design.json")).map_err(|e| e.to_string())?;
    let game = fleet.heavy;
    let configs = [
        Config { name: "cars only", heavy: None },
        Config { name: "A game: car set, 12 m, v0 x 0.667", heavy: Some(game) },
        Config { name: "B errata freeway column, 12 m", heavy: Some(c.freeway_truck(car, game.length)) },
        Config { name: "C simulator rule: T x 1.1, a x 0.8, 10 m", heavy: Some(c.simulator_truck(car)) },
        Config { name: "D car set with T 2 s, 12 m", heavy: Some(c.order_truck(car, game.length)) },
        Config { name: "E semitrailer: column, 19.8 m, a 0.57", heavy: Some(c.semitrailer(car)) },
        Config { name: "F game's driving, 19.8 m", heavy: Some(IdmParams { length: c.semitrailer_length, ..game }) },
    ];
    println!(
        "heavy driver probe — traffic-design's held truck figures beside the game's heavy vehicle, weakest tier {}; the car set is {}",
        c.tier, micro.idm.0
    );
    println!("the held figures: freeway column v0 {:.2} m/s, T {} s, s0 {} m, a {} m/s², b {} m/s²; T of the order of {} s; simulator T x {}, a x {}, city length {} m; Kentucky {} s over {} s = PCE {:.3}; semitrailer {} m, a {} m/s²",
        c.freeway_v0, c.freeway_t, c.freeway_s0, c.freeway_a, c.freeway_b, c.order_t, c.simulator_t_factor, c.simulator_a_factor, c.simulator_city_length,
        c.saturation_headways.0, c.saturation_headways.1, c.kentucky_pce(), c.semitrailer_length, c.semitrailer_a);
    println!();
    println!("{:<44} {:>7} {:>6} {:>6} {:>6} {:>6} {:>6}", "driver", "v0 m/s", "T s", "a", "b", "s0 m", "len m");
    for cfg in &configs {
        let p = cfg.heavy.unwrap_or(car);
        println!("{:<44} {:>7.2} {:>6.3} {:>6.3} {:>6.3} {:>6.3} {:>6.1}", cfg.name, p.v0, p.t, p.a, p.b, p.s0, p.length);
    }

    println!();
    println!(
        "1. a queue of {QUEUE} placed standing through a {RED} s red on the harness's {APPROACH} m approach, the vehicle at position {HEAVY_AT} the heavy one; rear-to-rear headways by position, s"
    );
    let rules = rules(&td)?;
    let mut head = format!("{:<44}", "driver");
    for k in 2..=QUEUE {
        head.push_str(&format!(" {:>5}", format!("p{k}")));
    }
    println!("{head} {:>6} {:>6} {:>7} {:>7} {:>8}", "sum", "own", "pair", "PCEown", "PCEpair");
    let mut base: Option<Vec<f64>> = None;
    let (k, k1) = (HEAVY_AT - 2, HEAVY_AT - 1);
    let mut speeds = Vec::new();
    let mut queues = Vec::new();
    for cfg in &configs {
        let d = discharge(&micro, cfg.heavy, rules)?;
        queues.push(d.queues);
        let h = &d.headways;
        let mut line = format!("{:<44}", cfg.name);
        for x in h {
            line.push_str(&format!(" {x:>5.2}"));
        }
        let own = h[k];
        let pair = h[k] + h[k1];
        match &base {
            None => {
                println!("{line} {:>6.2} {own:>6.2} {pair:>6.2} {:>7} {:>8}", h.iter().sum::<f64>(), "1", "1");
                base = Some(h.clone());
            }
            Some(b) => {
                println!("{line} {:>6.2} {own:>6.2} {pair:>6.2} {:>7.3} {:>8.3}", h.iter().sum::<f64>(), own / b[k], pair / (b[k] + b[k1]));
            }
        }
        speeds.push((cfg.name, d.front_speeds));
    }
    println!(
        "   own: the heavy's headway at p{HEAVY_AT} over the all-car queue's; pair: the heavy's and its follower's over the all-car pair; Kentucky's through combination truck is {:.3} of a car",
        c.kentucky_pce()
    );
    println!("   front crossing speed by position, m/s (queues the observer counted in each run: {queues:?}):");
    for (name, fs) in &speeds {
        let mut line = format!("   {name:<41}");
        for (k, v) in fs {
            line.push_str(&format!(" p{k} {v:>5.2}"));
        }
        println!("{line}");
    }

    println!();
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let peak = busiest_hour(&city, &MacroDefaults::load(&root)?);
    city.demand.starts_at = peak as f64;
    println!("2. the starter city from hour {peak} for {minutes} minutes under each heavy driver, the game's heavy share of trip ends and its walkers; micro's vehicles sampled each second");
    println!(
        "{:<44} {:>8} {:>8} {:>8} {:>8} {:>7} {:>7} {:>7} {:>8} {:>7} {:>9} {:>7} {:>6} {:>7} {:>6} {:>7} {:>6}",
        "driver",
        "hv m/s",
        "car m/s",
        "hv stand",
        "car stnd",
        "hv on",
        "car on",
        "exited",
        "hv share",
        "min gap",
        "brake",
        "applied",
        "lanes",
        "overlap",
        "hv ovl",
        "x-ovl",
        "hv x"
    );
    for cfg in configs.iter().skip(1) {
        let d = drive(&root, &city, &FleetDefaults { ends: fleet.ends, heavy: cfg.heavy.unwrap() }, minutes)?;
        println!(
            "{:<44} {:>8.3} {:>8.3} {:>8.3} {:>8.3} {:>7.1} {:>7.1} {:>7} {:>8.4} {:>7.2} {:>9.2e} {:>7.2} {:>6} {:>7} {:>6} {:>7} {:>6}",
            cfg.name,
            d.heavy_speed,
            d.car_speed,
            d.heavy_standing,
            d.car_standing,
            d.heavy_present,
            d.car_present,
            d.exited,
            d.heavy_share,
            d.min_gap,
            d.max_braking,
            d.max_braking_applied,
            d.lane_changes,
            d.overlaps,
            d.heavy_overlaps,
            d.cross_overlaps,
            d.heavy_cross_overlaps
        );
    }
    println!("   hv/car m/s: time-mean speed of the heavy vehicles and the cars on micro; stand: share of samples below 0.5 m/s; on: mean vehicles present; hv share: heavy metres over all micro metres");
    println!(
        "   overlap: sampled same-lane pairs whose follower's front lay past the leader's rear; hv ovl: those with a heavy vehicle in them"
    );
    println!(
        "   x-ovl: sampled pairs across a junction, a front on a lane past the rear of a vehicle gone on from it and still hanging back onto it; hv x: those with a heavy vehicle"
    );
    Ok(())
}
