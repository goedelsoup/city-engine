//! What a street built by points does (`Game::build_street`, opened at once), beside the lattice's
//! cut: a street through the middle of home block (2, 1) placed by points, which should cut the
//! block exactly as the lattice's two segments do; one 48 m from the block's east side, which cuts
//! it into parts the lattice cannot name; an east–west street from the founded street to that one,
//! making a T off the lattice; and the refusals a street meets — one 20 m from a founded street,
//! inside the least junction spacing (a gameplay default), one that stops 20 m short of the next
//! street, too near it for the turning head a cul-de-sac needs, and one with a bend that crosses
//! the T's street 22 m from its end. It prints
//! the city's links and trip ends, the block's parts with their dwellings
//! and floor, the vehicles a day on the new streets, the vehicle-km a day beside homes, and the
//! level at the block's most exposed façade (`Game::block_lden`), each beside the city's as
//! founded. The links' vehicles are the equilibrium's. A weekday stands for every day, and the
//! city is as founded apart from the streets built.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example free-street-probe

use game::{Game, NoiseExposureDefaults, Segment, Street, StreetBuildingDefaults};
use sim_core::network::{LaneGraph, LinkId};

/// Whether each of `game`'s links is one it built: those no link of `founded` runs along.
fn built(game: &Game, founded: &Game) -> Vec<bool> {
    let (g, f) = (game.lens().meso().graph(), founded.lens().meso().graph());
    let ends = |g: &LaneGraph, l: usize| (g.junction(g.link(LinkId(l)).from).position, g.junction(g.link(LinkId(l)).to).position);
    (0..g.link_count())
        .map(|l| {
            let (a, b) = ends(g, l);
            !(0..f.link_count()).any(|k| {
                let (p, q) = ends(f, k);
                let on = |x: [f64; 2]| (0..2).all(|i| x[i] >= p[i].min(q[i]) - 1e-6 && x[i] <= p[i].max(q[i]) + 1e-6);
                on(a) && on(b)
            })
        })
        .collect()
}

/// The vehicle-km a day on the streets beside `game`'s homes.
fn beside_homes(game: &Game) -> f64 {
    let (day, g) = (game.vehicles_a_day(), game.lens().meso().graph());
    game.streets_beside_homes().iter().map(|l| (day[l.0].0 + day[l.0].1) * g.link(*l).length / 1e3).sum()
}

/// Runs `game` until its works are open.
fn finish(game: &mut Game) {
    game.set_speed(1.0);
    while !game.works().is_empty() || !game.street_works().is_empty() {
        game.frame(0.01);
    }
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let b = StreetBuildingDefaults { construction: 0.0, ..StreetBuildingDefaults::load(&root)? };
    let founded = Game::load(&root)?;
    let (column, row) = (2, 1);
    let (xs, ys) = founded.city().lattice();
    let point = |p: [usize; 2]| [xs[p[0]], ys[p[1]]];
    println!("least junction spacing {} m (a gameplay default)", b.least_spacing);
    let report = |name: &str, game: &Game| -> Result<(), String> {
        let (was, city) = (founded.city(), game.city());
        println!(
            "{name}: links {} -> {}, trip ends {} -> {}, junctions built {:?}",
            founded.lens().meso().graph().link_count(),
            game.lens().meso().graph().link_count(),
            was.ends().len(),
            city.ends().len(),
            city.built_junctions()
        );
        for u in city.demand.blocks.iter().filter(|u| (u.column, u.row) == (column, row)) {
            let size = [("dwellings", u.dwellings), ("m² floor", u.floor_area)];
            let size: Vec<String> = size.iter().filter_map(|(k, v)| v.map(|v| format!("{v:.4} {k}"))).collect();
            println!("  {:?} {}: {}", u.part, u.land_use, size.join(", "));
        }
        let day = game.vehicles_a_day();
        let ours = built(game, &founded);
        let on_new: f64 = (0..day.len()).filter(|&l| ours[l]).map(|l| day[l].0 + day[l].1).sum::<f64>() / 2.0 + 0.0;
        let new_links = ours.iter().filter(|&&o| o).count();
        let lden = |game: &Game| game.block_lden(&n).into_iter().find(|l| (l.column, l.row) == (column, row)).ok_or("no level");
        let (l0, l1) = (lden(&founded)?, lden(game)?);
        println!(
            "  vehicles a day on the new streets ({new_links} links) {on_new:.2}; vehicle-km a day beside homes {:.2} -> {:.2}; Lden at the block's most exposed facade {:.2} -> {:.2} dB",
            beside_homes(&founded),
            beside_homes(game),
            l0.db.unwrap_or(f64::NAN),
            l1.db.unwrap_or(f64::NAN)
        );
        Ok(())
    };
    // The lattice's cut through the block's middle, and the same street by points.
    let mut lattice = Game::load(&root)?;
    let cut = [Segment::new([4, 1], [4, 2]).ok_or("segment")?, Segment::new([4, 2], [4, 3]).ok_or("segment")?];
    lattice.build(&cut, &b)?;
    finish(&mut lattice);
    report("lattice cut through the block's middle", &lattice)?;
    let mut free = Game::load(&root)?;
    let middle = Street { points: vec![point([4, 1]), point([4, 3])], bends: Vec::new() };
    println!(
        "by points through the middle: {:.0} m, {:.0} lane-metres, costs {:.2} as the lattice's {:.2}",
        middle.length(),
        free.city().street_lane_metres(&middle),
        free.street_cost(&middle, &b),
        lattice.build_cost(&cut, &b)
    );
    free.build_street(&middle, &b)?;
    finish(&mut free);
    report("by points through the block's middle", &free)?;
    let same = {
        let (a, b) = (lattice.vehicles_a_day(), free.vehicles_a_day());
        a.len() == b.len()
            && a.iter()
                .zip(&b)
                .all(|(x, y)| (x.0 - y.0).abs() <= 1e-6 * x.0.abs().max(1.0) && (x.1 - y.1).abs() <= 1e-6 * x.1.abs().max(1.0))
    };
    println!("  the links' vehicles a day match the lattice cut's within 1e-6 relative: {same}");
    // A street 48 m from the block's east side, which the lattice cannot name.
    let mut off = Game::load(&root)?;
    let x = point([5, 1])[0] - 48.0;
    let east = Street { points: vec![[x, point([4, 1])[1]], [x, point([4, 3])[1]]], bends: Vec::new() };
    off.build_street(&east, &b)?;
    finish(&mut off);
    report(&format!("by points at x = {x}, 48 m from the block's east side"), &off)?;
    // An east–west street from the founded street on the west to that one: a T off the lattice.
    let y = point([4, 1])[1] + 60.0;
    let tee = Street { points: vec![[point([3, 1])[0], y], [x, y]], bends: Vec::new() };
    off.build_street(&tee, &b)?;
    finish(&mut off);
    report(&format!("and an east-west street at y = {y} from the founded street to it"), &off)?;
    // The refusals.
    let city = off.city();
    let near = Street {
        points: vec![[point([5, 1])[0] - 20.0, point([4, 1])[1]], [point([5, 1])[0] - 20.0, point([4, 3])[1]]],
        bends: Vec::new(),
    };
    let short = Street { points: vec![point([6, 1]), [point([6, 1])[0], point([6, 3])[1] - 20.0]], bends: Vec::new() };
    let bent = Street {
        points: vec![point([3, 1]), [point([3, 1])[0] + 50.0, point([3, 1])[1] + 50.0], [point([3, 1])[0] + 50.0, point([3, 3])[1]]],
        bends: Vec::new(),
    };
    for (name, s) in [
        ("20 m from a founded street", near),
        ("stopping 20 m short of the next street", short),
        ("with a bend across the T's street", bent),
    ] {
        println!("a street {name}: {}", city.street_refusal(&s, b.limits()).unwrap_or_else(|| "not refused".into()));
    }
    // Demolished, the block is whole again.
    off.demolish_street(&tee)?;
    off.demolish_street(&east)?;
    finish(&mut off);
    report("both demolished, the strips not rebuilt", &off)?;
    Ok(())
}
