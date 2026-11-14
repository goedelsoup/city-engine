//! Intersection density, land-use-activity's design dimension as the engine reads it, over
//! `map`'s city and around each of its blocks, and what the engine's driving and walking do as
//! it rises: the starter city's file unless another is given (`Game::load_map`). The measure is
//! `StarterCity::design_measures`: a junction counts where three or more legs meet, so a bend or
//! a gate does not, within Clifton's half-mile buffer of each block's centre, clipped to the
//! city's extent; buffer and legs are gameplay defaults (`DesignMeasureDefaults`), and whether
//! three legs match what the studies counted the corpus holds open. The probe first prints what
//! the corpus holds on design and why none of it adjusts a trip: Clifton's Model I standardized
//! coefficient, the one parameter of the model the pack exports, which the corpus says ranks the
//! measures and adjusts nothing, the model applying only at three land uses in one hour; and the
//! pack's effects of design on vehicle-miles traveled, −0.12 and −0.14 as two estimates neither
//! governing, and on walking, 0.39, on a measure pooling walk trip counts with the share of
//! walking, each with the basis the pack states. Then, on a
//! grid, it cuts the blocks one at a time with a street north–south through the middle, as the
//! cut-block probe does, which makes a junction of three legs where it meets a street, or adds a
//! leg to one an earlier cut made, and takes the block's strip; after each it sums over the day
//! the person trips, those walked, the vehicle trips and the vehicle-kilometres, as
//! [`game::Game::travel`] counts them, and prints the arc elasticities from the founded city of
//! the kilometres a person trip, of the walk share and of the walked trips against the city's
//! intersection density, beside the pack's. The corpus's are elasticities of a household's travel
//! against its own surroundings, other things equal; the engine's are of a whole city's trips
//! against streets cut through its blocks, which also move the blocks' trip ends to new kerbs,
//! so they are set beside the corpus's and nothing is fitted to them. On a free map only the
//! measures and the founded day are printed. Output is evidence about the engine, never about
//! cities.
//!
//!     cargo run --release -p game --example design-measures-probe -- [map]

use game::{DesignDensity, DesignMeasureDefaults, Game, Segment, StreetBuildingDefaults};

const ACRE: f64 = 4046.8564224;
const SQUARE_MILE: f64 = 1609.344 * 1609.344;

/// The city's day: person trips, those walked, vehicle trips and vehicle-kilometres.
struct Day {
    persons: f64,
    walked: f64,
    vehicles: f64,
    vkm: f64,
}

fn day(game: &Game) -> Day {
    let mut d = Day { persons: 0.0, walked: 0.0, vehicles: 0.0, vkm: 0.0 };
    for h in 0..24 {
        let t = game.travel(h);
        d.persons += t.persons * 3600.0;
        d.walked += t.walked * 3600.0;
        d.vkm += t.driving * 3600.0 / 1e3;
        d.vehicles += game.trips_in(h).0.iter().map(|t| t.rate).sum::<f64>() * 3600.0;
    }
    d
}

fn through(column: usize, row: usize) -> Vec<Segment> {
    let (x, y) = (2 * column, 2 * row);
    let line = |p: [usize; 2], q: [usize; 2]| Segment::new(p, q).expect("neighbours on a line");
    vec![line([x, y - 1], [x, y]), line([x, y], [x, y + 1])]
}

fn arc(p1: f64, p0: f64, h1: f64, h0: f64) -> f64 {
    (p1 / p0).ln() / (h1 / h0).ln()
}

fn print_measures(m: &DesignDensity) {
    println!(
        "  {} intersections over {:.4} km²: {:.2} a km², {:.1} a square mile, {:.4} an acre",
        m.intersections,
        m.area / 1e6,
        m.density * 1e6,
        m.density * SQUARE_MILE,
        m.density * ACRE
    );
}

fn main() -> Result<(), String> {
    let map = std::env::args().nth(1).unwrap_or_else(|| "starter-city.toml".to_string());
    let root = pack::repo_root()?;
    let d = DesignMeasureDefaults::load(&root)?;
    let b = StreetBuildingDefaults::load(&root)?;
    let lua = pack::load(&root.join("packs/land-use-activity.json")).map_err(|e| e.to_string())?;
    let mut game = Game::load_map(&root, &map, None)?;
    println!("{map}");
    println!("land-use-activity's pack at {} on design, and what the engine does with it:", &lua.corpus_commit[..8]);
    let (set, beta) = &d.clifton_beta_std;
    println!(
        "  Clifton 2015 urban context adjustment, set {set}: beta_std_intersection_density {beta}, the one parameter of the model the pack exports; the corpus says it ranks the measures and adjusts nothing, and that the model applies only to the 5 to 6 p.m. rate at LU 851, 925 and 932, none of them the game's, so the engine applies it to nothing"
    );
    let sign = lua
        .effects
        .iter()
        .find(|e| e.cause == binding::DESIGN_DIMENSION_NODE && e.measure == binding::VMT_MEASURE_NODE && e.magnitude.is_none())
        .map(|e| format!("{:?}", e.sign))
        .unwrap_or_else(|| "no sign-only effect".to_string());
    let from_design = lua.effects.iter().filter(|e| e.cause == binding::DESIGN_DIMENSION_NODE).count();
    println!(
        "  the pack exports {} effects, {from_design} from the design dimension; on vehicle-miles traveled: {sign}",
        lua.effects.len()
    );
    for e in &d.vmt {
        println!("    {}: elasticity {} ({:?}), {}", e.id, e.elasticity, e.tier, e.basis);
    }
    println!("  on walking:");
    println!("    {}: elasticity {} ({:?}), {}", d.walking.id, d.walking.elasticity, d.walking.tier, d.walking.basis);
    println!("  the corpus's, printed beside the engine's and fitted to nothing");
    println!(
        "  the engine counts a junction of {} or more legs within {:.1} m of a block's centre, clipped to the city; whether that is what the studies counted the corpus holds open",
        d.legs, d.buffer
    );
    let founded = d.measure(game.city());
    println!("the city as founded:");
    print_measures(&founded);
    if founded.blocks.iter().all(|b| b.intersections == founded.intersections && (b.area - founded.area).abs() < 1.0) {
        println!("  the buffer reaches the city's every corner from every block, so each block reads the city's figure");
    }
    println!("  block  centre m        intersections  area km²  a km²");
    for blk in &founded.blocks {
        println!(
            "  ({}, {})  ({:6.1}, {:6.1})  {:13}  {:8.4}  {:6.2}",
            blk.column,
            blk.row,
            blk.centre[0],
            blk.centre[1],
            blk.intersections,
            blk.area / 1e6,
            blk.density * 1e6
        );
    }
    let d0 = day(&game);
    let share = |d: &Day| d.walked / d.persons;
    println!(
        "  the day: {:.0} person trips, walk share {:.4}, {:.0} vehicle trips, {:.1} vehicle-km, {:.3} km a person trip, {:.3} km a vehicle trip",
        d0.persons,
        share(&d0),
        d0.vehicles,
        d0.vkm,
        d0.vkm / d0.persons,
        d0.vkm / d0.vehicles
    );
    if game.city().free() {
        println!("a free map's blocks are not cut; the measures and the day are the probe's output here");
        return Ok(());
    }
    println!("cutting each block north–south through the middle, one after another:");
    let vmt: Vec<String> = d.vmt.iter().map(|e| e.elasticity.to_string()).collect();
    println!(
        "  cut    a km²  person trips  walk share  vehicle-km  km a person trip  km a vehicle trip  | arc elasticity from founded: km a person trip  walk share  walked trips  | corpus VMT {}, walking {}",
        vmt.join(" and "),
        d.walking.elasticity
    );
    let (h0, k0, w0, t0) = (founded.density, d0.vkm / d0.persons, share(&d0), d0.walked);
    for (column, row) in game.city().cells() {
        let cut = through(column, row);
        if let Some(why) = game.city().build_refusal(&cut) {
            println!("  ({column}, {row}) not cut: {why}");
            continue;
        }
        game.build(&cut, &StreetBuildingDefaults { construction: 0.0, ..b })?;
        game.set_speed(1.0);
        while !game.works().is_empty() {
            game.frame(0.01);
        }
        let m = d.measure(game.city());
        let dd = day(&game);
        let (k, w) = (dd.vkm / dd.persons, share(&dd));
        println!(
            "  ({column}, {row})  {:6.2}  {:12.0}  {:10.4}  {:10.1}  {:16.3}  {:17.3}  | {:+.3}  {:+.3}  {:+.3}",
            m.density * 1e6,
            dd.persons,
            w,
            dd.vkm,
            k,
            dd.vkm / dd.vehicles,
            arc(k, k0, m.density, h0),
            arc(w, w0, m.density, h0),
            arc(dd.walked, t0, m.density, h0)
        );
    }
    let last = d.measure(game.city());
    println!("the city with every block cut:");
    print_measures(&last);
    Ok(())
}
