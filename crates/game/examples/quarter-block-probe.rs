//! What two streets built across a block both ways do (`Game::build` on the four segments from
//! its sides to its middle, opened at once): with a home block and the mixed block cut so in
//! turn, it prints the share of the block's floor a cross leaves, the city's links and trip
//! ends, the block's uses on each quarter, the vehicles a day on the new streets, the vehicle-km a
//! day beside homes, the level at the block's most exposed façade (`Game::block_lden`), its prices
//! with what land earns (`DevelopmentDefaults::values`), and the blocks one round of development
//! (`DevelopmentDefaults::develop`) grows with the block's dwellings after it, each beside the
//! city's as founded. The links' vehicles are the equilibrium's. A weekday stands for every day,
//! and the city is as founded apart from the cross.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example quarter-block-probe

use game::{DevelopmentDefaults, Game, NoiseExposureDefaults, Segment, StarterCity, StreetBuildingDefaults};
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
                let on = |x: [f64; 2]| (0..2).all(|i| x[i] >= p[i].min(q[i]) && x[i] <= p[i].max(q[i]));
                on(a) && on(b)
            })
        })
        .collect()
}

/// The four segments from the sides of block (`column`, `row`) to its middle.
fn cross(column: usize, row: usize) -> Vec<Segment> {
    let (x, y) = (2 * column, 2 * row);
    let line = |p: [usize; 2], q: [usize; 2]| Segment::new(p, q).expect("neighbours on a line");
    vec![line([x, y - 1], [x, y]), line([x, y], [x, y + 1]), line([x - 1, y], [x, y]), line([x, y], [x + 1, y])]
}

/// The vehicle-km a day on the streets beside `game`'s homes.
fn beside_homes(game: &Game) -> f64 {
    let (day, g) = (game.vehicles_a_day(), game.lens().meso().graph());
    game.streets_beside_homes().iter().map(|l| (day[l.0].0 + day[l.0].1) * g.link(*l).length / 1e3).sum()
}

/// The blocks a round of development on `city` grows, and the dwellings on block (`column`,
/// `row`) after it.
fn round(d: &DevelopmentDefaults, city: &StarterCity, column: usize, row: usize) -> Result<(String, f64), String> {
    let (demand, grown) = d.develop(city)?;
    let grew: Vec<String> = grown
        .iter()
        .map(|g| format!("({}, {} {}{})", g.column, g.row, if g.living { "L" } else { "" }, if g.work { "W" } else { "" }))
        .collect();
    let homes = demand.blocks.iter().filter(|b| (b.column, b.row) == (column, row)).filter_map(|b| b.dwellings).sum();
    Ok((grew.join(" "), homes))
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let b = StreetBuildingDefaults::load(&root)?;
    let d = DevelopmentDefaults::load(&root)?;
    let founded = Game::load(&root)?;
    let keep = 1.0 - founded.city().strip();
    println!("one street across a block leaves {keep:.4} of it, a cross {:.4}", keep * keep);
    let price = |p: Option<f64>| p.map_or("none".to_string(), |p| format!("{p:.4}"));
    for (name, column, row) in [("home block (1, 1)", 1, 1), ("mixed block (2, 3)", 2, 3)] {
        let mut game = Game::load(&root)?;
        game.build(&cross(column, row), &StreetBuildingDefaults { construction: 0.0, ..b })?;
        game.set_speed(1.0);
        while !game.works().is_empty() {
            game.frame(0.01);
        }
        let (was, city) = (founded.city(), game.city());
        println!(
            "{name} cut both ways: links {} -> {}, trip ends {} -> {}, cut {:?}",
            founded.lens().meso().graph().link_count(),
            game.lens().meso().graph().link_count(),
            was.ends().len(),
            city.ends().len(),
            city.cut(column, row)
        );
        for u in city.demand.blocks.iter().filter(|u| (u.column, u.row) == (column, row)) {
            let size = [("dwellings", u.dwellings), ("m² floor", u.floor_area), ("m² leasable", u.leasable_area)];
            let size: Vec<String> = size.iter().filter_map(|(k, v)| v.map(|v| format!("{v:.1} {k}"))).collect();
            println!("  {:?} {}: {}", u.part, u.land_use, size.join(", "));
        }
        let day = game.vehicles_a_day();
        let ours = built(&game, &founded);
        let on_cross: f64 = (0..day.len()).filter(|&l| ours[l]).map(|l| day[l].0 + day[l].1).sum::<f64>() / 2.0;
        let lden = |game: &Game| game.block_lden(&n).into_iter().find(|l| (l.column, l.row) == (column, row)).ok_or("no level");
        let value = |c| d.values(c)?.into_iter().find(|v| (v.column, v.row) == (column, row)).ok_or("no value".to_string());
        let (l0, l1, v0, v1) = (lden(&founded)?, lden(&game)?, value(was)?, value(city)?);
        println!(
            "  vehicles a day on the new streets {on_cross:.0}; vehicle-km a day beside homes {:.0} -> {:.0}",
            beside_homes(&founded),
            beside_homes(&game)
        );
        println!(
            "  Lden at the block's most exposed facade {:.2} -> {:.2} dB, over {} -> {} sides",
            l0.db.unwrap_or(f64::NAN),
            l1.db.unwrap_or(f64::NAN),
            l0.sides.len(),
            l1.sides.len()
        );
        println!(
            "  price of a dwelling's floor {} -> {}, of a m² of commercial floor {} -> {}, land rent {:.4} -> {:.4}",
            price(v0.floor_price),
            price(v1.floor_price),
            price(v0.commercial_price),
            price(v1.commercial_price),
            v0.land_rent,
            v1.land_rent
        );
        let ((g0, h0), (g1, h1)) = (round(&d, was, column, row)?, round(&d, city, column, row)?);
        println!("  a round of development grows {g0} -> {g1}; the block's dwellings after it {h0:.1} -> {h1:.1}");
    }
    Ok(())
}
