//! What rolling noise the starter city's traffic emits beside each of its blocks. It runs the
//! game with no front end, as headless does, for some game minutes from the level's start, then
//! prints a light vehicle's A-weighted rolling sound power at a few speeds, the spread of the
//! links' sound power a metre, and each block's kerbs' sound power. Every vehicle is taken as a
//! CNOSSOS-EU category 1 vehicle at the coefficients' reference conditions, passing at the
//! micro set's v0, as the game has no speed limit. Propulsion noise is not held, nor
//! propagation to a façade, so nothing here is a level anyone hears or an Lden. Output is
//! evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example rolling-noise-probe -- [speed minutes]
//!
//! Above the lens's top speed everything runs on meso (defaults speed 60, 60 minutes).

use game::{EnvironmentDefaults, Game};

fn main() -> Result<(), String> {
    let args: Vec<f64> = std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    let [speed, minutes] = match args[..] {
        [] => [60.0, 60.0],
        [s, m] => [s, m],
        _ => return Err("usage: rolling-noise-probe [speed minutes]".into()),
    };
    let root = pack::repo_root()?;
    let ([coefficients, reference], noise) = EnvironmentDefaults::load(&root)?.noise;
    let mut game = Game::load(&root)?;
    let v0 = game.defaults().idm.1.v0;
    println!("CNOSSOS-EU rolling noise, category 1, sets {coefficients} and {reference}, A-weighted at the source:");
    for kmh in [30.0, 50.0, 70.0, v0 * 3.6] {
        println!("  a vehicle at {kmh:>5.1} km/h: {:.1} dB re 1 pW", noise.a_weighted(kmh / 3.6));
    }
    game.set_speed(speed);
    let start = game.time_of_day();
    while game.lens().time() + 1e-6 < minutes * 60.0 {
        game.frame(1.0 / 60.0);
    }
    let mut links: Vec<f64> = game.link_noise(&noise).into_iter().flatten().collect();
    links.sort_by(f64::total_cmp);
    let n = links.len();
    println!(
        "{minutes} game minutes from {:02.0}:{:02.0} at speed {speed}, every vehicle at v0 {:.1} km/h: {n} links driven, a metre {:.1} to {:.1} dB, median {:.1}",
        (start / 3600.0).floor(),
        (start % 3600.0 / 60.0).floor(),
        v0 * 3.6,
        links.first().copied().unwrap_or(f64::NAN),
        links.last().copied().unwrap_or(f64::NAN),
        links.get(n / 2).copied().unwrap_or(f64::NAN),
    );
    println!("  block    land uses     dB re 1 pW along its kerbs");
    for b in game.block_noise(&noise) {
        let uses: Vec<&str> =
            game.city().demand.blocks.iter().filter(|d| (d.column, d.row) == (b.column, b.row)).map(|d| d.land_use.as_str()).collect();
        let db = b.db.map_or("       –".into(), |d| format!("{d:>8.1}"));
        println!("  ({}, {})  {:<12}  {db}", b.column, b.row, uses.join(" "));
    }
    Ok(())
}
