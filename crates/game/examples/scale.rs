//! Times the engine on the starter city's grid at a larger size, against the sizing targets of
//! the multi-rate clocks decision: about 20k links, and a lens of up to about 3k vehicles in
//! real time.
//!
//!     cargo run --release -p game --example scale -- [junctions [lens-blocks [warm-up [minutes [demand]]]]]
//!
//! The city is starter-city.toml with its grid made `junctions` across and up (default 70,
//! about 20k links), and every street's gate given the sites the starter city gives the first
//! street on the same side, each `demand` times its size (default 1). So the demand comes in
//! at the edge only, as the starter city's does, and grows with the edge, not the area. The
//! layout and the factor are a probe's, not level content.
//!
//! It times building the city and one assignment, and that assignment again from its own
//! routes, as the game's five-minute clock runs it; then `warm-up` game minutes (default 10) at
//! speed 100, on meso alone; then `minutes` (default 10) at speed 1 with the camera on a box
//! `lens-blocks` blocks across (default 20) at the city's centre, on micro inside it, timing
//! the filling of the lens from meso's counts as it opens. Each
//! frame is 1/60 s of real time, so a frame in real time has about 16.7 ms. At speed 1 a frame
//! that finishes early waits out the rest of its 1/60 s, as a front end's would, so an
//! assignment's thread has the real time it would have in play; at speed 100 frames run back to
//! back, which gives an assignment less real time than play would, unless `PACE` is set, when
//! they wait out their 1/60 s as well. With `SPIN` set a frame waits by spinning instead of sleeping, which keeps the
//! processor awake: a thread that sleeps lets it slow down, and the next frame's work then
//! takes longer, so the two bracket what the engine's work costs. With `SPIN_LAST` set to a
//! number of ms, a frame sleeps until that long is left of its 1/60 s and spins out the rest. Frames in which an assignment's routes took effect are counted apart from the rest,
//! and with `EACH` set each is printed, with its assignment's gap and iterations. With `KINDS`
//! set, the other frames are also split by what they ran: no step, micro steps only, or a meso
//! step as well, each by its count, mean, 99th percentile and worst. With `OVER` set to a number
//! of ms, each such frame that takes longer is printed with its game time, kind and vehicles on
//! micro. With `QOS` set, on macOS,
//! the thread asks to be scheduled as user-interactive work, as a front end's main thread is,
//! before the speed-1 frames. With `WALKERS` set to a number, the speed-1 frames also step that
//! many walkers of the micro tier, in a plaza at `WALKER_DENSITY` a square metre (default 1),
//! once for each micro step the frame runs, inside the frame's time, and the walkers' steps are
//! timed apart as well. The plaza is a probe's crowd (`shared/plaza.rs`), not in the city:
//! walkers and vehicles share the frame and the cores, not the street. Times vary by machine.
//! Output is evidence about the engine, never about cities.

use std::time::Instant;

use game::city::{Side, StarterCity, StreetName};
use game::{Game, MacroDefaults, MesoDefaults, MicroDefaults, PedestrianDefaults, View};

#[path = "shared/plaza.rs"]
#[allow(dead_code)]
mod plaza;

/// The starter city with an `n` by `n` grid, each street's gate given the sites the first
/// street on its side has.
fn scaled(text: &str, n: usize) -> Result<StarterCity, String> {
    let mut city = StarterCity::parse(text)?;
    city.grid.columns = n;
    city.grid.rows = n;
    let template = city.demand.sites.clone();
    city.demand.sites = [Side::West, Side::East, Side::South, Side::North]
        .into_iter()
        .flat_map(|side| {
            let first: Vec<_> = template.iter().filter(|s| s.side == Some(side) && s.street == StreetName::Number(1)).cloned().collect();
            (1..=n).flat_map(move |street| {
                first.clone().into_iter().map(move |s| game::city::Site { street: StreetName::Number(street), ..s })
            })
        })
        .collect();
    Ok(city)
}

/// Asks that this thread be scheduled as user-interactive work, the class macOS gives a front
/// end's main thread.
#[cfg(target_os = "macos")]
fn user_interactive() -> Result<(), String> {
    // QOS_CLASS_USER_INTERACTIVE, from <sys/qos.h>.
    const USER_INTERACTIVE: u32 = 0x21;
    unsafe extern "C" {
        fn pthread_set_qos_class_self_np(class: u32, relative_priority: i32) -> i32;
    }
    match unsafe { pthread_set_qos_class_self_np(USER_INTERACTIVE, 0) } {
        0 => Ok(()),
        e => Err(format!("pthread_set_qos_class_self_np: {e}")),
    }
}

#[cfg(not(target_os = "macos"))]
fn user_interactive() -> Result<(), String> {
    Err("QOS is macOS only".into())
}

/// Runs `minutes` game minutes of frames, 1/60 s of real time each, waiting out each frame's
/// 1/60 s if `paced`, and says how long they took, in ms: frames in which no assignment's
/// routes took effect by their mean, 99th percentile and worst, and those in which one did by
/// their count and mean; then the most vehicles on micro at a frame's end, and game seconds
/// dropped. With `walkers`, each frame steps them once for each micro step it ran.
fn frames(game: &mut Game, minutes: f64, paced: bool, mut walkers: Option<&mut plaza::Plaza>) -> String {
    let end = game.lens().time() + minutes * 60.0;
    let (mut plain, mut assigning, mut most, mut dropped) = (Vec::new(), Vec::new(), 0, 0.0);
    // Frames with no route taking effect, by what they ran: no step, micro only, meso as well.
    let mut kinds: [Vec<f64>; 3] = Default::default();
    // The walkers' steps, each timed, and their frames' share.
    let mut walking = Vec::new();
    while game.lens().time() + 1e-6 < end {
        let before = game.assignment().1;
        let meso_before = game.lens().meso().time();
        let started = Instant::now();
        let f = game.frame(1.0 / 60.0);
        if let Some(p) = walkers.as_deref_mut() {
            for _ in 0..f.tick.steps {
                let t = Instant::now();
                p.crowd.step();
                p.arrive();
                walking.push(t.elapsed().as_secs_f64() * 1e3);
            }
        }
        let ms = started.elapsed().as_secs_f64() * 1e3;
        if paced {
            if std::env::var_os("SPIN").is_some() {
                while started.elapsed().as_secs_f64() < 1.0 / 60.0 {
                    std::hint::spin_loop();
                }
            } else {
                let last = std::env::var("SPIN_LAST").ok().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0) / 1e3;
                std::thread::sleep(std::time::Duration::from_secs_f64(1.0 / 60.0 - last).saturating_sub(started.elapsed()));
                while started.elapsed().as_secs_f64() < 1.0 / 60.0 {
                    std::hint::spin_loop();
                }
            }
        }
        if game.assignment().1 != before {
            assigning.push(ms);
            if std::env::var_os("EACH").is_some() {
                let (a, at) = game.assignment();
                println!(
                    "    routes took effect at game {at:.0} s in a frame of {ms:.0} ms, relative gap {:.1e} after {} iterations in its last round",
                    a.relative_gap, a.iterations
                );
            }
        } else {
            plain.push(ms);
            let kind = if game.lens().meso().time() > meso_before + 1e-9 { 2 } else { usize::from(f.tick.steps > 0) };
            kinds[kind].push(ms);
            if std::env::var("OVER").ok().and_then(|s| s.parse::<f64>().ok()).is_some_and(|over| ms > over) {
                let (t, n) = (game.lens().time(), game.lens().micro().vehicles().len());
                println!("    over: {ms:.1} ms at game {t:.2} s, kind {kind}, {n} on micro");
            }
        }
        most = most.max(game.lens().micro().vehicles().len());
        dropped += f.tick.dropped;
    }
    plain.sort_by(f64::total_cmp);
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    if std::env::var_os("KINDS").is_some() {
        for (name, v) in ["no step", "micro only", "a meso step"].into_iter().zip(&mut kinds) {
            v.sort_by(f64::total_cmp);
            println!(
                "    {name}: {} frames, {:.2} ms on average, 99th percentile {:.1} ms, worst {:.1} ms",
                v.len(),
                mean(v),
                v.get(v.len() * 99 / 100).copied().unwrap_or(f64::NAN),
                v.last().copied().unwrap_or(f64::NAN)
            );
        }
    }
    if let Some(p) = walkers {
        walking.sort_by(f64::total_cmp);
        println!(
            "    {} walkers: {} steps, {:.2} ms on average, 99th percentile {:.2} ms, worst {:.2} ms; {} steps stopped at a wall, {} outside the walls",
            p.crowd.len(),
            walking.len(),
            mean(&walking),
            walking.get(walking.len() * 99 / 100).copied().unwrap_or(f64::NAN),
            walking.last().copied().unwrap_or(f64::NAN),
            p.crowd.held(),
            p.outside()
        );
    }
    format!(
        "{} frames {:.2} ms on average, 99th percentile {:.1} ms, worst {:.1} ms; {} with an assignment, {:.0} ms on average; at most {most} vehicles on micro; {dropped:.1} game s dropped",
        plain.len(),
        mean(&plain),
        plain.get(plain.len() * 99 / 100).copied().unwrap_or(f64::NAN),
        plain.last().copied().unwrap_or(f64::NAN),
        assigning.len(),
        mean(&assigning)
    )
}

fn main() -> Result<(), String> {
    let args: Vec<f64> = std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    let n = args.first().map_or(70, |&a| a as usize);
    let blocks = args.get(1).copied().unwrap_or(20.0);
    let warm_up = args.get(2).copied().unwrap_or(10.0);
    let minutes = args.get(3).copied().unwrap_or(10.0);
    let factor = args.get(4).copied().unwrap_or(1.0);
    let root = pack::repo_root()?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| format!("starter-city.toml: {e}"))?;
    let mut city = scaled(&text, n)?;
    for s in &mut city.demand.sites {
        for size in [&mut s.dwellings, &mut s.floor_area, &mut s.leasable_area] {
            *size = size.map(|x| x * factor);
        }
    }
    let macro_ = MacroDefaults::load(&root)?;
    macro_.check(&city)?;
    let meso = MesoDefaults::load(&root)?;
    let dwellings: f64 = city.demand.sites.iter().filter_map(|s| s.dwellings).sum();
    println!("a {n} by {n} grid, {} gates, {dwellings:.0} dwellings beyond them (demand ×{factor})", city.gates().len());

    let started = Instant::now();
    let mut game = Game::new(&city, MicroDefaults::load(&root)?, &meso, &macro_);
    let built = started.elapsed().as_secs_f64();
    let g = game.lens().micro().graph();
    println!("{} links, {} lanes; built and assigned in {built:.1} s", g.link_count(), g.lane_count());
    let hour = game::busiest_hour(&city, &macro_);
    let trips = game::city_trips(game.city(), &macro_, hour);
    let started = Instant::now();
    let (a, _) = game::route(game.lens().meso(), &trips, macro_.bpr.1);
    println!(
        "one assignment of the busiest hour's {} origin–destination pairs: {:.2} s, relative gap {:.1e} after {} iterations in its last round (stops at {:.0e} or {})",
        trips.len(),
        started.elapsed().as_secs_f64(),
        a.relative_gap,
        a.iterations,
        game::ASSIGNMENT_CONVERGENCE.relative_gap,
        game::ASSIGNMENT_CONVERGENCE.max_iterations
    );
    let started = Instant::now();
    let (warm, _) = game::route_from(game.lens().meso(), &trips, macro_.bpr.1, Some(&a.flows));
    println!(
        "the same again, from its own routes: {:.2} s, relative gap {:.1e} after {} iterations in its last round",
        started.elapsed().as_secs_f64(),
        warm.relative_gap,
        warm.iterations
    );

    game.set_speed(100.0);
    let run = frames(&mut game, warm_up, std::env::var_os("PACE").is_some(), None);
    println!("speed 100, meso alone, {warm_up} game min: {run}; {:.0} vehicles in the city", game.lens().in_city());

    let mut walkers = match std::env::var("WALKERS") {
        Ok(n) => {
            let n = n.parse::<usize>().map_err(|_| format!("WALKERS={n}: not a number"))?;
            let density = std::env::var("WALKER_DENSITY")
                .ok()
                .map_or(Ok(1.0), |d| d.parse::<f64>().map_err(|_| format!("WALKER_DENSITY={d}: not a number")))?;
            let mut p = plaza::Plaza::new(&PedestrianDefaults::load(&root)?, "plaza", n, density)?;
            // Settled as the crowd example settles them, before they share a frame.
            for _ in 0..(30.0 / game::MICRO_STEP) as usize {
                p.crowd.step();
                p.arrive();
            }
            println!("{n} walkers in a plaza {:.0} m across at {density} a square metre, settled for 30 game s", p.w);
            Some(p)
        }
        Err(_) => None,
    };
    if std::env::var_os("QOS").is_some() {
        user_interactive()?;
    }
    let all = View::all(game.lens().micro().graph());
    let (mid, half) = ([(all.min[0] + all.max[0]) / 2.0, (all.min[1] + all.max[1]) / 2.0], blocks * city.grid.block / 2.0);
    let started = Instant::now();
    game.set_view(View { min: [mid[0] - half, mid[1] - half], max: [mid[0] + half, mid[1] + half] });
    game.set_speed(1.0);
    let fill = started.elapsed().as_secs_f64() * 1e3;
    let inside = game.view().links(game.lens().micro().graph()).iter().filter(|&&i| i).count();
    println!("a lens of {inside} links filled in {fill:.1} ms, with {} vehicles on micro", game.lens().micro().vehicles().len());
    let run = frames(&mut game, minutes, true, walkers.as_mut());
    println!("speed 1, a lens of {inside} links, {minutes} game min: {run}; {:.0} vehicles in the city", game.lens().in_city());
    Ok(())
}
