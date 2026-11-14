//! What a bend in a street built by points does (`Game::build_street`): a street from the
//! founded street north of home block (2, 1) to the one south of it, through a point 30 m east
//! of the block's middle, which the plan reads as a junction of two legs turning 53°, a bend. It
//! prints the pack's fastest-path speed–radius relation in SI beside the check that it gives
//! 18.8 mph at 100 ft, the pieces either side of the bend with the cap each carries against the
//! relation's speed at the bend's radius — the gameplay default's, then 15 m given — the speed
//! meso loads them at, the fastest speed micro's vehicles reach on them over 1800 s, and their sets, beside
//! the same street run straight through the block's middle, the vehicles a day on each, a point a street
//! runs straight through and the lattice's corners, which are no bends, and what is refused.
//! The corpus's own warning about the relation, and the TTI advice against using it for a
//! corner turn, are quoted beside the numbers.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example bend-probe

use game::{Game, Street, StreetBuildingDefaults, LENS_MAX_SPEED};
use sim_core::network::{JunctionId, LinkId};

/// Runs `game` until its street works are open.
fn finish(game: &mut Game) {
    game.set_speed(1.0);
    while !game.street_works().is_empty() {
        game.frame(0.01);
    }
}

/// The links of `game` that end at a junction at `p`, with their lengths.
fn links_at(game: &Game, p: [f64; 2]) -> Vec<(LinkId, f64)> {
    let g = game.lens().meso().graph();
    let j = (0..g.junction_count()).map(JunctionId).find(|&j| g.junction(j).position == p).expect("a junction at the point");
    (0..g.link_count()).map(LinkId).filter(|&l| g.link(l).from == j || g.link(l).to == j).map(|l| (l, g.link(l).length)).collect()
}

/// Runs `game` to game time `t` at the lens's fastest live speed, and returns, of micro's
/// vehicles on `links` over the run: the vehicle-seconds, the share standing under 0.5 m/s, the
/// fastest speed seen anywhere on them, the fastest within 5 m of the end of a link leading
/// into the junction at `at`, and whether every one's set had the cap's v0, a vehicle still in
/// its first step on a piece excepted: the cap is signed at the start of a step, and a frame may
/// end with a car just across the line, carrying the set of the street it came off.
fn drive(game: &mut Game, t: f64, links: &[LinkId], at: [f64; 2]) -> (f64, f64, f64, f64, bool) {
    game.set_speed(LENS_MAX_SPEED);
    let (mut n, mut standing, mut fastest, mut fastest_in, mut by_cap) = (0.0, 0.0, 0.0f64, 0.0f64, true);
    while game.lens().time() + 1e-9 < t {
        game.frame(1.0 / 60.0);
        let micro = game.lens().micro();
        let g = micro.graph();
        for v in micro.vehicles() {
            let link = g.lane(v.lane).link;
            if links.contains(&link) {
                n += 1.0;
                standing += f64::from(v.v < 0.5);
                fastest = fastest.max(v.v);
                if g.junction(g.link(link).to).position == at && v.s > g.link(link).length - 5.0 {
                    fastest_in = fastest_in.max(v.v);
                }
                by_cap &= v.s <= v.v * micro.dt() || game.link_cap(link).is_none_or(|c| v.driver().v0 == c);
            }
        }
    }
    (n / 60.0, if n > 0.0 { standing / n } else { f64::NAN }, fastest, fastest_in, by_cap)
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let b = StreetBuildingDefaults { construction: 0.0, ..StreetBuildingDefaults::load(&root)? };
    let founded = Game::load(&root)?;
    let bend = &founded.defaults().bend;
    let (speed, radius) = (bend.speed, bend.radius);
    println!(
        "the fastest-path speed–radius relation, cross slope set {:?} (a gameplay default): V = {:.4} R^{:.4}, V in m/s and R in m",
        bend.set, speed.coefficient, speed.exponent
    );
    println!(
        "  at 100 ft: {:.1} mph, as Eq. 6-2 gives; the coefficient 3.4614 mph is quoted from the pack's node, which exports only the exponent",
        speed.at(100.0 * 0.3048) / 0.44704
    );
    let table: Vec<String> =
        [5.0, 10.0, 15.0, 30.0, 50.0, 100.0, 200.0].iter().map(|&r| format!("{r:.0} m: {:.1} km/h", speed.at(r) * 3.6)).collect();
    println!("  by radius, {}", table.join(", "));
    println!("  the corpus warns: \"the relation predicts the speed on a curve that drivers actually hold, and overpredicts on a curve they are slowing into\" [inference]");
    println!("  and, of a corner: \"The TTI right-turn study advises against using horizontal-curve equations for right turns\" [verified]; using it at a bend is the engine's choice");
    println!(
        "the default radius where a street gives none: {radius} m (a gameplay default), capping at {:.1} km/h",
        speed.at(radius) * 3.6
    );
    println!("the cars' desired speed with no limit: {:.1} km/h", founded.defaults().idm.1.v0 * 3.6);

    let (xs, ys) = founded.city().lattice();
    let (top, mid, bottom) = ([xs[2], ys[1]], [xs[2] + 30.0, ys[2]], [xs[2], ys[3]]);
    let bent = Street { points: vec![top, mid, bottom], bends: Vec::new() };
    let straight = Street { points: vec![top, [xs[2], ys[2]], bottom], bends: Vec::new() };
    let report = |name: &str, game: &mut Game, at: [f64; 2], t: f64| -> Result<Vec<LinkId>, String> {
        let bends = game.city().bends();
        let found: Vec<_> = bends.iter().flatten().collect();
        println!("{name}: {} bend(s) in the city", found.len());
        let links = links_at(game, at);
        for b in &found {
            println!(
                "  turning {:.1}°, radius {}",
                b.deflection.to_degrees(),
                b.radius.map_or_else(|| format!("the default {radius} m"), |r| format!("{r} m given"))
            );
        }
        for &(l, length) in &links {
            let free = game.lens().meso().link_flow_density(l).free_speed();
            println!(
                "  link {} ({length:.0} m): cap {}, meso loads it at {:.1} km/h free",
                l.0,
                game.link_cap(l).map_or("none".into(), |c| format!("{:.1} km/h", c * 3.6)),
                free * 3.6
            );
        }
        let ids: Vec<LinkId> = links.iter().map(|&(l, _)| l).collect();
        let (seconds, standing, fastest, fastest_in, by_cap) = drive(game, t, &ids, at);
        let day = game.vehicles_a_day();
        let a_day: f64 = ids.iter().map(|l| day[l.0].0 + day[l.0].1).sum();
        println!(
            "  micro over {t:.0} s: {seconds:.0} vehicle-seconds on them, {:.0}% standing; the fastest {:.1} km/h on a piece, where a car enters it, and {:.1} km/h in the last 5 m into the point; every set's v0 the cap's: {by_cap}",
            standing * 100.0,
            fastest * 3.6,
            fastest_in * 3.6
        );
        println!("  {a_day:.0} vehicles a day on them");
        Ok(ids)
    };
    let mut game = Game::load(&root)?;
    game.build_street(&bent, &b)?;
    finish(&mut game);
    let capped = report("a street bent 30 m east of the block's middle", &mut game, mid, 1800.0)?;
    let other =
        (0..game.lens().meso().graph().link_count()).map(LinkId).filter(|l| !capped.contains(l) && game.link_cap(*l).is_some()).count();
    println!("  links capped elsewhere: {other}");

    let mut tight = Game::load(&root)?;
    tight.build_street(&Street { bends: vec![15.0], ..bent.clone() }, &b)?;
    finish(&mut tight);
    report("the same with a radius of 15 m given", &mut tight, mid, 1800.0)?;
    println!("  saved as: {}", tight.map()?.lines().find(|l| l.starts_with("bends")).unwrap_or("not saved"));

    let mut through = Game::load(&root)?;
    through.build_street(&straight, &b)?;
    finish(&mut through);
    report("the same street straight through the block's middle", &mut through, [xs[2], ys[2]], 1800.0)?;
    println!(
        "the founded grid: {} bend(s); its corners are junctions, whose turning speed stays open",
        founded.city().bends().iter().flatten().count()
    );

    let city = game.city();
    for (name, s) in [
        ("with two radii for one bend", Street { bends: vec![30.0, 30.0], ..bent.clone() }),
        ("with a radius of 0", Street { bends: vec![0.0], ..bent.clone() }),
        ("with a radius of 200 m", Street { bends: vec![200.0], ..bent.clone() }),
    ] {
        println!("a street {name}: {}", city.street_refusal(&s, b.limits()).unwrap_or_else(|| "not refused".into()));
    }
    Ok(())
}
