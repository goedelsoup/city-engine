//! Which of the starter city's streets, closed to vehicles alone (`Game::set_closed`), quietens
//! its homes. Each two-way street, a link and the link back along it, is closed in turn, with
//! the streets beside homes unsigned and signed with a limit (`Game::set_street_limit` on
//! `Game::streets_beside_homes`), by default 30 km/h; a street a closure of which is refused,
//! such as a gate's, is named with the reason. For each it prints the links, the blocks whose
//! kerbs they are, whether they lie beside homes, the vehicles a day on them while open, and,
//! for each case, the vehicle-km a day beside homes and the level the average dwelling hears,
//! against the same with every street open. A weekday stands for every day, and the city is as
//! founded.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example closure-sweep-probe -- [km/h]

use game::{Game, NoiseExposureDefaults, Place, SpeedLimitDefaults};
use sim_core::network::LinkId;

/// The vehicle-km a day on `homes` and the level the average dwelling hears in `game`.
fn measure(game: &Game, homes: &[LinkId], n: &NoiseExposureDefaults) -> (f64, f64) {
    let g = game.lens().meso().graph();
    let beside = game
        .vehicles_a_day()
        .iter()
        .enumerate()
        .filter(|(l, _)| homes.contains(&LinkId(*l)))
        .map(|(l, (cars, heavy))| (cars + heavy) * g.link(LinkId(l)).length / 1e3)
        .fold(0.0, |a, b| a + b);
    let (mut heard, mut all) = (0.0, 0.0);
    for l in game.block_lden(n) {
        let on = game
            .city()
            .demand
            .blocks
            .iter()
            .filter(|b| (b.column, b.row) == (l.column, l.row))
            .filter_map(|b| b.dwellings)
            .fold(0.0, |a, b| a + b);
        heard += on * l.db.unwrap_or(0.0);
        all += on;
    }
    (beside, heard / all)
}

fn main() -> Result<(), String> {
    let km_h: f64 = std::env::args().nth(1).map_or(Ok(30.0), |a| a.parse().map_err(|_| format!("not a speed: {a}")))?;
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let limit = SpeedLimitDefaults::load(&root, Some(km_h))?.limit;
    let city = Game::load(&root)?;
    let homes = city.streets_beside_homes();
    let g = city.lens().meso().graph();
    let links = g.link_count();
    let back = |k: LinkId| (0..links).map(LinkId).find(|&l| g.link(l).from == g.link(k).to && g.link(l).to == g.link(k).from);
    let sides = ["south", "east", "north", "west"];
    let kerbs: Vec<(LinkId, String)> = city
        .city()
        .ends()
        .into_iter()
        .filter_map(|e| match e.place {
            Place::Block(c, r, _) => Some((c, r)),
            Place::Gate(_) => None,
        })
        .flat_map(|(c, r)| city.city().kerbs(c, r).into_iter().enumerate().map(move |(s, k)| (k, format!("{c},{r} {}", sides[s]))))
        .collect();
    let mut streets: Vec<Vec<LinkId>> = Vec::new();
    for l in (0..links).map(LinkId) {
        if !streets.iter().any(|s| s.contains(&l)) {
            streets.push(std::iter::once(l).chain(back(l).filter(|&b| b != l)).collect());
        }
    }
    let day = city.vehicles_a_day();
    let mut open = Vec::new();
    for signed in [false, true] {
        let mut game = Game::load(&root)?;
        if signed {
            game.set_street_limit(&homes, limit)?;
        }
        open.push(measure(&game, &homes, &n));
    }
    println!("limit {km_h} km/h on {} links beside homes; {} streets", homes.len(), streets.len());
    println!(
        "every street open: vehicle-km beside homes {:.0}, average dwelling's Lden {:.2} dB; signed {:.0}, {:.2} dB",
        open[0].0, open[0].1, open[1].0, open[1].1
    );
    println!(
        "links    kerbs of                beside homes  vehicles a day open  unsigned: vehicle-km beside homes  Lden    signed: vehicle-km beside homes  Lden"
    );
    for street in &streets {
        let ids: Vec<String> = street.iter().map(|l| l.0.to_string()).collect();
        let of: Vec<&str> = street.iter().filter_map(|l| kerbs.iter().find(|(k, _)| k == l).map(|(_, s)| s.as_str())).collect();
        let beside = if street.iter().any(|l| homes.contains(l)) { "yes" } else { "no" };
        let vehicles = street.iter().map(|l| day[l.0].0 + day[l.0].1).fold(0.0, |a, b| a + b);
        let mut cells = Vec::new();
        for signed in [false, true] {
            let mut game = Game::load(&root)?;
            if signed {
                game.set_street_limit(&homes, limit)?;
            }
            match game.set_closed(street, true) {
                Ok(()) => {
                    let (km, db) = measure(&game, &homes, &n);
                    cells.push(format!("{km:>32.0}  {db:>5.2}"));
                }
                Err(e) => cells.push(format!("  refused: {e}")),
            }
            if cells.last().is_some_and(|c| c.starts_with("  refused")) {
                break;
            }
        }
        println!("{:<7}  {:<22}  {beside:>12}  {vehicles:>19.0}  {}", ids.join(","), of.join(" / "), cells.join("  "));
    }
    Ok(())
}
