//! What a street closed to vehicles alone (`Game::set_closed`) does to the walking WHO HEAT
//! values (`Game::active_health`), now that a trip's walk is the shortest way on foot between its
//! links, closed streets among them, and not its drive. Each two-way street, a link and the link
//! back along it, is closed in turn, one a closure of which is refused named with the reason, and
//! then the streets that raised walking most are closed together, one at a time while each is
//! let. For each it prints the minutes a week a worker making the gameplay default's commutes at
//! the day's mean trip walks and cycles, WHO HEAT's reduction in all-cause mortality risk for
//! walking, and the vehicle-km a day driven. A weekday stands for every day, and the city is as
//! founded.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example on-foot-probe -- [streets together]

use game::{Game, HeatDefaults};
use sim_core::network::LinkId;

const WEEK_MIN: f64 = 7.0 * 24.0 * 60.0;

/// Minutes walked and cycled a week, walking's risk off and vehicle-km a day in `game`.
fn measure(game: &Game, heat: &HeatDefaults) -> Result<(f64, f64, f64, f64), String> {
    let a = game.active_health(heat).ok_or("the trips are not split by mode")?;
    let g = game.lens().meso().graph();
    let km = game.vehicles_a_day().iter().enumerate().map(|(l, (c, h))| (c + h) * g.link(LinkId(l)).length / 1e3).sum();
    Ok((a.walking * WEEK_MIN, a.cycling * WEEK_MIN, a.walking_off, km))
}

fn row(name: &str, m: (f64, f64, f64, f64)) {
    println!("{name:<24} {:>10.2}  {:>10.2}  {:>8.5}  {:>13.0}", m.0, m.1, m.2, m.3);
}

fn main() -> Result<(), String> {
    let together: usize = std::env::args().nth(1).map_or(Ok(4), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let heat = HeatDefaults::load(&root)?;
    let city = Game::load(&root)?;
    let g = city.lens().meso().graph();
    let links = g.link_count();
    let back = |k: LinkId| (0..links).map(LinkId).find(|&l| g.link(l).from == g.link(k).to && g.link(l).to == g.link(k).from);
    let mut streets: Vec<Vec<LinkId>> = Vec::new();
    for l in (0..links).map(LinkId) {
        if !streets.iter().any(|s| s.contains(&l)) {
            streets.push(std::iter::once(l).chain(back(l).filter(|&b| b != l)).collect());
        }
    }
    let founded = measure(&city, &heat)?;
    println!("HEAT set {}; {} commutes a week; {} streets", heat.set, heat.commutes, streets.len());
    println!("case                     min walked  min cycled   walking     vehicle-km");
    println!("                             a week      a week  risk off          a day");
    row("as founded", founded);
    let mut raised = Vec::new();
    for street in &streets {
        let name = street.iter().map(|l| l.0.to_string()).collect::<Vec<_>>().join(",");
        let mut game = Game::load(&root)?;
        match game.set_closed(street, true) {
            Ok(()) => {
                let m = measure(&game, &heat)?;
                row(&format!("closed {name}"), m);
                raised.push((m.0 - founded.0, street.clone()));
            }
            Err(e) => println!("closed {name:<17} refused: {e}"),
        }
    }
    raised.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut game = Game::load(&root)?;
    let mut shut: Vec<LinkId> = Vec::new();
    for (_, street) in raised.iter() {
        if shut.len() >= 2 * together {
            break;
        }
        let tried: Vec<LinkId> = shut.iter().chain(street).copied().collect();
        if game.set_closed(&tried, true).is_ok() {
            shut = tried;
            let name = shut.iter().map(|l| l.0.to_string()).collect::<Vec<_>>().join(",");
            row(&format!("together {}", shut.len() / 2), measure(&game, &heat)?);
            println!("  links {name}");
        }
    }
    Ok(())
}
