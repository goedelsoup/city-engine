//! What a junction at an angle off the lattice does (`Game::build_street`, opened at once): a
//! diagonal across the starter city from the founded street at y = 200 to the one at x = 440,
//! which crosses two founded streets at 45° and makes two T's, with signals asked for at a
//! crossing, its phases, crossings and kerb walks; a five-leg junction, where three streets by
//! points meet the founded street at y = 200 at one point, which signals refuse and where the
//! streets give way by rank; and the refusals a street meets for its angle — one leaving a
//! founded street at 30°, shallower than the least meeting angle (a gameplay default), and one
//! from one founded junction to the next, which would give two signalled junctions a fifth leg.
//! It prints each junction's legs by bearing, degrees anticlockwise from east, and lays no
//! traffic: the plan is the evidence.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example free-junction-probe

use game::city::Phase;
use game::{Control, Game, Street, StreetBuildingDefaults};
use sim_core::network::{LaneGraph, LaneId};

/// Runs `game` until its works are open.
fn finish(game: &mut Game) {
    game.set_speed(1.0);
    while !game.works().is_empty() || !game.street_works().is_empty() {
        game.frame(0.01);
    }
}

/// The legs of the junction at `at`, degrees anticlockwise from east, as text.
fn legs(game: &Game, at: [f64; 2]) -> String {
    match game.city().legs_at(at) {
        Some(legs) => legs.iter().map(|b| format!("{:.0}°", b.to_degrees())).collect::<Vec<_>>().join(", "),
        None => "no junction".into(),
    }
}

/// The bearing, degrees anticlockwise from east, of the leg at `at` along which `lane`'s link
/// runs: out from the junction.
fn leg_of(g: &LaneGraph, lane: LaneId, at: [f64; 2]) -> f64 {
    let l = g.link(g.lane(lane).link);
    let (a, b) = (g.junction(l.from).position, g.junction(l.to).position);
    let far = if (a[0] - at[0]).abs() + (a[1] - at[1]).abs() < 1e-6 { b } else { a };
    (far[1] - at[1]).atan2(far[0] - at[0]).to_degrees().round()
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let b = StreetBuildingDefaults { construction: 0.0, ..StreetBuildingDefaults::load(&root)? };
    println!("least junction spacing {} m and least meeting angle {}° (gameplay defaults)", b.least_spacing, b.least_angle);
    let founded = Game::load(&root)?;
    let (xs, ys) = founded.city().lattice();
    let point = |p: [usize; 2]| [xs[p[0]], ys[p[1]]];
    // A diagonal from the founded street at y = 200, mid-block, to the one at x = 440.
    let mut game = Game::load(&root)?;
    let diagonal = Street { points: vec![point([2, 1]), point([5, 4])], bends: Vec::new() };
    game.build_street(&diagonal, &b)?;
    finish(&mut game);
    println!(
        "a diagonal from {:?} to {:?}, {:.2} m: links {} -> {}, junctions built {:?}",
        diagonal.points[0],
        diagonal.points[1],
        diagonal.length(),
        founded.lens().meso().graph().link_count(),
        game.lens().meso().graph().link_count(),
        game.city().built_junctions()
    );
    for at in game.city().built_junctions() {
        println!("  at {at:?}: legs at {}, {:?}", legs(&game, at), game.city().control_at(at));
    }
    let crossing = [xs[3], ys[2]];
    match game.city().signals_refusal_at(crossing) {
        None => println!("  signals at {crossing:?}: allowed, the founded street's axis first, and the grid's default"),
        Some(e) => println!("  signals at {crossing:?}: {e}"),
    }
    let g = game.lens().meso().graph();
    let mut phases: Vec<(Phase, f64)> = Vec::new();
    for l in 0..g.lane_count() {
        let lane = LaneId(l);
        if g.junction(g.link(g.lane(lane).link).to).position == crossing {
            let (phase, leg) = (game.city().phase_of(g, lane), leg_of(g, lane, crossing));
            if !phases.contains(&(phase, leg)) {
                phases.push((phase, leg));
            }
        }
    }
    phases.sort_by(|a, b| a.1.total_cmp(&b.1).then(format!("{:?}", a.0).cmp(&format!("{:?}", b.0))));
    println!("    phases by approach leg: {}", phases.iter().map(|(p, leg)| format!("{leg:.0}° {p:?}")).collect::<Vec<_>>().join("; "));
    let (w, crossings) = game.city().walkway();
    // The crossings at the junction in order round it, each with its feet, the right one first
    // looking out along its leg, and how far out along the leg it lies.
    let mut here: Vec<(f64, usize)> = crossings
        .iter()
        .enumerate()
        .filter(|(_, c)| c.junction == crossing)
        .map(|(k, c)| (c.leg[1].atan2(c.leg[0]).to_degrees(), k))
        .collect();
    here.sort_by(|a, b| a.0.total_cmp(&b.0));
    let feet = |k: usize| -> ([usize; 2], f64) {
        let c = &crossings[k];
        let (i, way) = (0..w.node_count())
            .find_map(|i| w.ways(i).iter().find(|way| way.crossing == Some(k)).map(|way| (i, way)))
            .expect("a way crosses");
        let side = |n: usize| c.leg[0] * (w.node(n)[1] - c.junction[1]) - c.leg[1] * (w.node(n)[0] - c.junction[0]);
        let out = (w.node(i)[0] - c.junction[0]) * c.leg[0] + (w.node(i)[1] - c.junction[1]) * c.leg[1];
        (if side(i) < 0.0 { [i, way.to] } else { [way.to, i] }, out)
    };
    println!(
        "    crossings by leg: {}",
        here.iter()
            .map(|&(leg, k)| format!("{leg:.0}° {:.1} m on {:?}, {:.1} m out", crossings[k].length, crossings[k].phase, feet(k).1))
            .collect::<Vec<_>>()
            .join("; ")
    );
    for (n, &(leg, k)) in here.iter().enumerate() {
        let (next_leg, next) = here[(n + 1) % here.len()];
        let (left, right) = (feet(k).0[1], feet(next).0[0]);
        let walk = w.distances_to(right)[left];
        let gap = (next_leg - leg).rem_euclid(360.0);
        println!(
            "    between the legs at {leg:.0}° and {next_leg:.0}°, {gap:.0}° apart: {}",
            if left == right { "the two crossings' feet meet at the corner".to_string() } else { format!("{walk:.2} m round the kerb") }
        );
    }
    // Five legs at one point on the founded street at y = 200.
    let mut game = Game::load(&root)?;
    let hub = point([4, 1]);
    let spokes = [point([4, 3]), point([5, 2]), point([3, 2])];
    game.build_street(&Street { points: vec![hub, spokes[0]], bends: Vec::new() }, &b)?;
    finish(&mut game);
    println!(
        "a street from {hub:?} to {:?}, signalled as the grid's junctions are; then one to {:?}: {}",
        spokes[0],
        spokes[1],
        game.build_street(&Street { points: vec![hub, spokes[1]], bends: Vec::new() }, &b).err().unwrap_or_else(|| "built".into())
    );
    game.set_control([4, 1], Control::GiveWay)?;
    for to in &spokes[1..] {
        game.build_street(&Street { points: vec![hub, *to], bends: Vec::new() }, &b)?;
    }
    finish(&mut game);
    println!(
        "giving way, three streets from {hub:?} to {:?}: links {}, junctions built {:?}",
        spokes,
        game.lens().meso().graph().link_count(),
        game.city().built_junctions()
    );
    println!("  at {hub:?}: legs at {}, {:?}", legs(&game, hub), game.city().control_at(hub));
    match game.set_control([4, 1], Control::Signals) {
        Ok(()) => println!("  signals at {hub:?}: set"),
        Err(e) => println!("  signals at {hub:?}: {e}"),
    }
    let g = game.lens().meso().graph();
    let mut by_leg: Vec<(f64, Vec<f64>)> = Vec::new();
    for (lane, to) in game.city().yields_at(hub) {
        let leg = leg_of(g, lane, hub);
        let entry = match by_leg.iter_mut().find(|e| e.0 == leg) {
            Some(e) => e,
            None => {
                by_leg.push((leg, Vec::new()));
                by_leg.last_mut().unwrap()
            }
        };
        for l in to {
            let other = leg_of(g, l, hub);
            if !entry.1.contains(&other) {
                entry.1.push(other);
            }
        }
    }
    by_leg.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (leg, mut to) in by_leg {
        to.sort_by(f64::total_cmp);
        println!(
            "  lanes from the leg at {leg:.0}° give way to lanes from {}",
            to.iter().map(|l| format!("{l:.0}°")).collect::<Vec<_>>().join(", ")
        );
    }
    // The refusals.
    let city = game.city();
    let shallow = Street { points: vec![[xs[1] + 50.0, ys[3]], [xs[3], ys[3] + 41.0]], bends: Vec::new() };
    let corner = Street { points: vec![point([1, 1]), point([3, 3])], bends: Vec::new() };
    for (name, s) in [("off a founded street at 30°", shallow), ("from one founded junction to the next", corner)] {
        println!("a street {name}: {}", city.street_refusal(&s, b.limits()).unwrap_or_else(|| "not refused".into()));
    }
    Ok(())
}
