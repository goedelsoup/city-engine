//! Feeds one oversaturated lane up to a fixed-time line, on micro and on meso with the game's
//! defaults, and prints the vehicles each tier lets out per cycle for several greens, each
//! followed by the same amber, beside meso's capacity times the green and the amber macro prices
//! the movement at, which a queue still leaving at the amber does not reach.
//! What micro lets out short of meso, divided by meso's capacity, is micro's lost time per
//! cycle against meso. Then, for vehicles arriving at a steady headway that the cycle is not
//! a multiple of, so that they do not all meet the line at the same point in it, the mean time
//! each tier takes a vehicle over the two links. DETAIL prints when and how fast micro's
//! vehicles cross in one cycle. Micro's queue heads move off with the set's free-start a, as the
//! game's do; NOFREE runs every vehicle on the set's a. Meso charges each start by the game's
//! default, the time micro's IDM set loses reaching speed; SETSTART reckons it at the set's a, and
//! NOSTART runs it without. Meso holds a queue back for its slower head by the game's default;
//! NOLAG runs it without, and HEADLAG=standing or rising as the probes' head-lag switch has it.
//! SWEEP prints only the vehicles per
//! cycle, for greens from 5 to 14 s by half seconds, with the mean of micro's shortfall. A
//! probe; output is evidence about the engine, never about cities.
//!
//!     [HEADLAG=standing|rising] cargo run --release -p game --example green-probe

use game::{MesoDefaults, MicroDefaults, MESO_STEP, MICRO_STEP};
use sim_core::meso::{MesoSim, Source as MesoSource, StartUp};
use sim_core::micro::{MicroSim, Route, Source, StopLine};
use sim_core::network::{LaneGraph, LinkId};

#[path = "shared/head_lag.rs"]
mod head_lag;

const CYCLE: f64 = 90.0;
const AMBER: f64 = 5.0;
const WARM: usize = 3;
const CYCLES: usize = 23;

fn graph() -> LaneGraph {
    let mut g = LaneGraph::new();
    let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([200.0, 0.0]), g.add_junction([400.0, 0.0]));
    let (ab, bc) = (g.add_link(a, b, 200.0, 1), g.add_link(b, c, 200.0, 1));
    g.connect(g.link(ab).lanes[0], g.link(bc).lanes[0]);
    g
}

/// Micro as the game builds it, its queue heads on the set's free-start a; NOFREE runs every
/// vehicle on the set's a.
fn micro_sim(g: LaneGraph, micro_d: &MicroDefaults) -> MicroSim {
    let mut micro = MicroSim::new(g, micro_d.idm.1, MICRO_STEP, micro_d.stop.1);
    if let (Some((a, clear)), Err(_)) = (micro_d.free_start, std::env::var("NOFREE")) {
        micro.set_free_start(a, clear);
    }
    micro
}

/// Meso's start-up as the game charges it; SETSTART charges the loss at the set's a, as the
/// game did before micro's queue heads took the free-start a.
fn start_up(micro_d: &MicroDefaults, meso_d: &MesoDefaults) -> StartUp {
    match std::env::var("SETSTART") {
        Ok(_) => StartUp::from_idm(&micro_d.idm.1),
        Err(_) => meso_d.start_up.1.clone(),
    }
}

/// Vehicles out per cycle over the cycles after the warm-up, on each tier.
fn run(green: f64, micro_d: &MicroDefaults, meso_d: &MesoDefaults) -> (f64, f64, f64) {
    let g = graph();
    let lane = g.link(LinkId(0)).lanes[0];
    let line = StopLine { lane, cycle: CYCLE, offset: 0.0, green_start: 45.0, green_end: 45.0 + green, amber: AMBER, hold: None };
    let mut micro = micro_sim(g.clone(), micro_d);
    micro.add_stop_line(line);
    micro.add_source(Source { lane, headway: 1.0, start: 0.0, route: Route::Follow });
    let mut meso = MesoSim::new(g, meso_d.flow_density.1.clone(), MESO_STEP);
    meso.set_stop_decision(meso_d.amber.1);
    if std::env::var("NOSTART").is_err() {
        meso.set_start_up(start_up(micro_d, meso_d));
    }
    if let (Some((_, lag)), Err(_)) = (&meso_d.head_lag, std::env::var("NOLAG")) {
        meso.set_head_lag(lag.clone());
    }
    meso.add_stop_line(line);
    meso.set_turns(LinkId(0), &[(LinkId(1), 1.0)]);
    meso.add_source(MesoSource { link: LinkId(0), headway: 1.0, start: 0.0 });
    let t0 = WARM as f64 * CYCLE;
    micro.run_until(t0);
    meso.run_until(t0);
    let (m0, s0) = (micro.log().exited as f64, meso.log().exited);
    let end = CYCLES as f64 * CYCLE;
    micro.run_until(end);
    meso.run_until(end);
    let n = (CYCLES - WARM) as f64;
    if std::env::var("DETAIL").is_ok() {
        let last: Vec<String> = micro
            .log()
            .crossings
            .iter()
            .filter(|c| c.t > end - CYCLE)
            .map(|c| format!("{:.2} s at {:.1} m/s{}", c.t.rem_euclid(CYCLE) - 45.0, c.v, if c.on_amber { " (amber)" } else { "" }))
            .collect();
        eprintln!("green {green}: micro's crossings in the last cycle, from the green: {}", last.join(", "));
    }
    let fd = meso.flow_density().clone();
    let open = meso.open_share(&meso.movements(LinkId(0))[0]) * CYCLE;
    ((micro.log().exited as f64 - m0) / n, (meso.log().exited - s0) / n, fd.capacity() * open)
}

/// Mean seconds from entering to leaving the two links, on each tier, for vehicles arriving
/// one every `headway` seconds at a line green for `green` of each cycle; a green of the whole
/// cycle is no line at all. Vehicles still on the road at the end count the time they have had.
fn delay(green: f64, headway: f64, micro_d: &MicroDefaults, meso_d: &MesoDefaults) -> (f64, f64) {
    let g = graph();
    let lane = g.link(LinkId(0)).lanes[0];
    let line = StopLine { lane, cycle: CYCLE, offset: 0.0, green_start: 45.0, green_end: 45.0 + green, amber: AMBER, hold: None };
    let mut micro = micro_sim(g.clone(), micro_d);
    let mut meso = MesoSim::new(g, meso_d.flow_density.1.clone(), MESO_STEP);
    meso.set_stop_decision(meso_d.amber.1);
    if std::env::var("NOSTART").is_err() {
        meso.set_start_up(start_up(micro_d, meso_d));
    }
    if let (Some((_, lag)), Err(_)) = (&meso_d.head_lag, std::env::var("NOLAG")) {
        meso.set_head_lag(lag.clone());
    }
    meso.set_turns(LinkId(0), &[(LinkId(1), 1.0)]);
    if green < CYCLE {
        micro.add_stop_line(line);
        meso.add_stop_line(line);
    }
    micro.add_source(Source { lane, headway, start: 0.0, route: Route::Follow });
    meso.add_source(MesoSource { link: LinkId(0), headway, start: 0.0 });
    let end = 200.0 * CYCLE;
    let mut vs = 0.0;
    while micro.time() + 1e-9 < end {
        micro.step();
        vs += (micro.vehicles().len() + micro.waiting()) as f64 * micro.dt();
    }
    meso.run_until(end);
    (vs / micro.log().inserted.max(1) as f64, meso.log().vehicle_seconds / meso.log().entered)
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let (micro_d, mut meso_d) = (MicroDefaults::load(&root)?, MesoDefaults::load(&root)?);
    println!("head lag: {}", head_lag::apply(&micro_d, &mut meso_d)?);
    let fd = &meso_d.flow_density.1;
    println!("meso capacity {:.3} veh/s per lane at {:.1} m/s", fd.capacity(), fd.capacity() / fd.critical());
    if std::env::var("SWEEP").is_ok() {
        let mut short = Vec::new();
        for green in (10..=28).map(|i| i as f64 * 0.5) {
            let (micro, meso, _) = run(green, &micro_d, &meso_d);
            println!("green {green:>4.1} s: micro {micro:5.2}, meso {meso:5.2} per cycle, micro short by {:+.2}", meso - micro);
            short.push(meso - micro);
        }
        println!("mean shortfall {:+.3} vehicles a cycle over {} greens", short.iter().sum::<f64>() / short.len() as f64, short.len());
        return Ok(());
    }
    for green in [6.0, 8.0, 10.0, 12.0, 15.0, 25.0, 40.0] {
        let (micro, meso, cap) = run(green, &micro_d, &meso_d);
        println!(
            "green {green:>4.0} s + amber {AMBER} s: micro {micro:5.2}, meso {meso:5.2} per cycle (capacity x open {cap:5.2}); micro short by {:.2} s of meso's capacity",
            (meso - micro) / fd.capacity()
        );
    }
    println!("free run over 400 m is {:.1} s at v0", 400.0 / micro_d.idm.1.v0);
    for (green, headway) in [(CYCLE, 8.3), (25.0, 8.3), (25.0, 29.3), (8.0, 87.1), (8.0, 41.3), (8.0, 29.3), (8.0, 23.7), (12.0, 29.3)] {
        let (micro, meso) = delay(green, headway, &micro_d, &meso_d);
        println!(
            "green {green:>4.0} s, one every {headway:>4.1} s: micro {micro:5.1} s, meso {meso:5.1} s a vehicle, micro {:+.1} s",
            micro - meso
        );
    }
    Ok(())
}
