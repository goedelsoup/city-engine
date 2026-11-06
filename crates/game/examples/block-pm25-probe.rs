//! What the starter city's vehicles emit as non-exhaust PM2.5 beside each of its blocks. It runs
//! the game with no front end, as headless does, for some game minutes from the level's start,
//! then prints each block's land uses, dwellings and floor for work, and the PM2.5 emitted on
//! its kerbs an hour, all told and per dwelling. That is emission beside a block, not a
//! concentration: no bound corpus carries dispersion, nor the background, incidence and
//! population AirQ+ would need, so nothing here is a dose or a health effect. Output is evidence
//! about the engine, never about cities.
//!
//!     cargo run --release -p game --example block-pm25-probe -- [speed minutes]
//!
//! Above the lens's top speed everything runs on meso (defaults speed 60, 60 minutes).

use game::{EnvironmentDefaults, Game};

fn main() -> Result<(), String> {
    let args: Vec<f64> = std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    let [speed, minutes] = match args[..] {
        [] => [60.0, 60.0],
        [s, m] => [s, m],
        _ => return Err("usage: block-pm25-probe [speed minutes]".into()),
    };
    let root = pack::repo_root()?;
    let (set, pm) = EnvironmentDefaults::load(&root)?.pm25;
    let mut game = Game::load(&root)?;
    game.set_speed(speed);
    let start = game.time_of_day();
    while game.lens().time() + 1e-6 < minutes * 60.0 {
        game.frame(1.0 / 60.0);
    }
    let hours = game.lens().time() / 3600.0;
    let total = game.pm25(&pm);
    let blocks = game.block_pm25(&pm);
    let beside: f64 = blocks.iter().map(|b| b.kg).sum();
    println!(
        "non-exhaust PM2.5 at set {set} (gameplay default), {minutes} game minutes from {:02.0}:{:02.0} at speed {speed}: the city {:.1} g an hour, {:.1} g of it on the blocks' kerbs",
        (start / 3600.0).floor(),
        (start % 3600.0 / 60.0).floor(),
        total * 1e3 / hours,
        beside * 1e3 / hours
    );
    println!("  block    land uses    dwellings  floor for work m²  g an hour  mg an hour a dwelling");
    for b in &blocks {
        let on: Vec<_> = game.city().demand.blocks.iter().filter(|d| (d.column, d.row) == (b.column, b.row)).collect();
        let uses: Vec<&str> = on.iter().map(|d| d.land_use.as_str()).collect();
        let dwellings = on.iter().filter_map(|d| d.dwellings).fold(0.0, |a, b| a + b);
        let floor: f64 = on.iter().map(|d| d.floor_area.unwrap_or(0.0) + d.leasable_area.unwrap_or(0.0)).sum();
        let g = b.kg * 1e3 / hours;
        let per = if dwellings > 0.0 { format!("{:>8.2}", g * 1e3 / dwellings) } else { "       –".into() };
        println!("  ({}, {})  {:<12} {dwellings:>9.0}  {floor:>17.0}  {g:>9.2}  {per}", b.column, b.row, uses.join(" "));
    }
    Ok(())
}
