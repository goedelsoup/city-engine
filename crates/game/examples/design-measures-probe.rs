//! Intersection density, the share of intersections that are four-way and the size of the blocks
//! the streets enclose, the three measures of land-use-activity's design dimension as the engine
//! reads them, over `map`'s city and around each of its blocks, and what the engine's driving and
//! walking do as they move: the starter city's file unless another is given (`Game::load_map`).
//! The measures are `StarterCity::design_measures`: a junction counts where three or more legs
//! meet, so a bend or a gate does not, and is four-way where four or more meet, within Clifton's
//! half-mile buffer of each block's centre, clipped to the city's extent; a block is a face of the
//! plan between the middle lines of the streets round it, its size the mean area and perimeter
//! over the faces, within a buffer those whose centres lie in it; buffer and legs are gameplay
//! defaults (`DesignMeasureDefaults`), and whether three legs match what the studies counted the
//! corpus holds open. The probe first prints what the corpus holds on design and why none of it adjusts
//! a trip: Clifton's Model I standardized coefficient, the one parameter of the model the pack
//! exports, which the corpus says ranks the measures and adjusts nothing, the model applying only
//! at three land uses in one hour; the pack's effects of design on vehicle-miles traveled, −0.12
//! and −0.14 as two estimates neither governing, and on walking, 0.39, on a measure pooling walk
//! trip counts with the share of walking, each with the basis the pack states; and the corpus's
//! elasticities to the four-way share, which the pack omits and the engine reads around it as
//! gameplay defaults with their spans, −0.12 and −0.06 of vehicle-miles and −0.06 of walking, the
//! opposite sign to intersection density's; and that to block size the corpus holds no elasticity
//! at all, so that measure stands beside nothing. Then, on a grid, it cuts the blocks one at a
//! time with a street north–south through the middle, as the cut-block probe does, which makes a
//! junction of three legs where it meets a street, lowering the four-way share, or adds a leg to
//! one an earlier cut made, raising it back, halves the block's face, and takes the block's strip;
//! after each it sums over the day the person trips, those walked, the vehicle trips and the
//! vehicle-kilometres, as [`game::Game::travel`] counts them, and prints the arc elasticities from
//! the founded city of the kilometres a person trip, of the walk share and of the walked trips
//! against the city's intersection density, again against its four-way share, and again against
//! its mean block area, beside the corpus's where it has one. The corpus's
//! are elasticities of a household's travel against its own surroundings, other things equal;
//! the engine's are of a whole city's trips against streets cut through its blocks, which also
//! move the blocks' trip ends to new kerbs, so they are set beside the corpus's and nothing is
//! fitted to them. On a free map only the measures and the founded day are printed. Output is
//! evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example design-measures-probe -- [map]

use game::{BlockSize, DesignDensity, DesignMeasureDefaults, Game, Segment, StreetBuildingDefaults};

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

fn share_text(share: Option<f64>) -> String {
    share.map(|s| format!("{s:.4}")).unwrap_or_else(|| "none".to_string())
}

fn size_text(size: Option<BlockSize>) -> String {
    size.map(|s| format!("{:.4}", s.mean_area / 1e4)).unwrap_or_else(|| "none".to_string())
}

fn print_measures(m: &DesignDensity) {
    println!(
        "  {} intersections over {:.4} km²: {:.2} a km², {:.1} a square mile, {:.4} an acre; {} of them four-way, a share of {}",
        m.intersections,
        m.area / 1e6,
        m.density * 1e6,
        m.density * SQUARE_MILE,
        m.density * ACRE,
        m.four_way,
        share_text(m.four_way_share)
    );
    match m.block_size {
        Some(s) => println!(
            "  {} blocks between the streets' middle lines: mean area {:.0} m², {:.4} ha, {:.3} acres; mean perimeter {:.1} m",
            s.faces,
            s.mean_area,
            s.mean_area / 1e4,
            s.mean_area / ACRE,
            s.mean_perimeter
        ),
        None => println!("  the streets enclose no block"),
    }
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
    println!("  on the share of intersections that are four-way the pack exports nothing; the corpus holds these, read around the pack as gameplay defaults:");
    for e in d.four_way_vmt.iter().chain([&d.four_way_walking]) {
        println!("    {}: elasticity {} ({:?}), from {}: {:?}", e.id, e.elasticity, e.tier, e.node, e.span);
    }
    println!("  on average block size, the first measure the design node quotes, the corpus holds no elasticity, so the engine's measure stands beside nothing");
    println!(
        "  the engine counts a junction of {} or more legs within {:.1} m of a block's centre, clipped to the city, and four-way where four or more meet; whether that is what the studies counted the corpus holds open; a block is a face between the middle lines of the streets round it, and a buffer's blocks are the faces whose centres lie in it",
        d.legs, d.buffer
    );
    let founded = d.measure(game.city());
    println!("the city as founded:");
    print_measures(&founded);
    if founded.blocks.iter().all(|b| b.intersections == founded.intersections && (b.area - founded.area).abs() < 1.0) {
        println!("  the buffer reaches the city's every corner from every block, so each block reads the city's figures");
    }
    println!("  block  centre m        intersections  area km²  a km²  four-way  share   blocks  mean block ha");
    for blk in &founded.blocks {
        println!(
            "  ({}, {})  ({:6.1}, {:6.1})  {:13}  {:8.4}  {:6.2}  {:8}  {:>6}  {:6}  {}",
            blk.column,
            blk.row,
            blk.centre[0],
            blk.centre[1],
            blk.intersections,
            blk.area / 1e6,
            blk.density * 1e6,
            blk.four_way,
            share_text(blk.four_way_share),
            blk.block_size.map_or(0, |s| s.faces),
            size_text(blk.block_size)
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
    let four_way_vmt: Vec<String> = d.four_way_vmt.iter().map(|e| e.elasticity.to_string()).collect();
    println!(
        "  cut    a km²  four-way share  mean block ha  person trips  walk share  vehicle-km  km a person trip  km a vehicle trip  | arc elasticity from founded against a km²: km a person trip  walk share  walked trips  | against the four-way share: km a person trip  walk share  walked trips  | against mean block area: km a person trip  walk share  walked trips  | corpus, against intersection density: VMT {}, walking {}; against the four-way share: VMT {}, walking {}; against block size: none",
        vmt.join(" and "),
        d.walking.elasticity,
        four_way_vmt.join(" and "),
        d.four_way_walking.elasticity
    );
    let Some(s0) = founded.four_way_share else {
        return Err("the founded city has no intersection to read a four-way share from".to_string());
    };
    let Some(a0) = founded.block_size.map(|s| s.mean_area) else {
        return Err("the founded city's streets enclose no block".to_string());
    };
    let (h0, k0, w0, t0) = (founded.density, d0.vkm / d0.persons, share(&d0), d0.walked);
    let against = |value: f64, from: f64, h: Option<f64>, h0: f64| match h {
        Some(h) if h != h0 => format!("{:+.3}", arc(value, from, h, h0)),
        Some(_) => "   same".to_string(),
        None => "   none".to_string(),
    };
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
        let a = m.block_size.map(|s| s.mean_area);
        println!(
            "  ({column}, {row})  {:6.2}  {:>14}  {:>13}  {:12.0}  {:10.4}  {:10.1}  {:16.3}  {:17.3}  | {:+.3}  {:+.3}  {:+.3}  | {}  {}  {}  | {}  {}  {}",
            m.density * 1e6,
            share_text(m.four_way_share),
            size_text(m.block_size),
            dd.persons,
            w,
            dd.vkm,
            k,
            dd.vkm / dd.vehicles,
            arc(k, k0, m.density, h0),
            arc(w, w0, m.density, h0),
            arc(dd.walked, t0, m.density, h0),
            against(k, k0, m.four_way_share, s0),
            against(w, w0, m.four_way_share, s0),
            against(dd.walked, t0, m.four_way_share, s0),
            against(k, k0, a, a0),
            against(w, w0, a, a0),
            against(dd.walked, t0, a, a0)
        );
    }
    let last = d.measure(game.city());
    println!("the city with every block cut:");
    print_measures(&last);
    Ok(())
}
