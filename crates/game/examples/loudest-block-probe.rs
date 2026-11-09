//! Which block grows loudest when the streets beside homes are signed with a limit
//! (`Game::set_street_limit` on `Game::streets_beside_homes`), by default 30 km/h, and whether
//! signing its loudest street as well quietens it. For no limit, the homes' streets signed, and
//! the homes' streets with the loudest block's loudest street signed both ways, it prints each
//! block's land uses by ITE code, its dwellings, the day–evening–night level at each of its four façades and its loudest,
//! the vehicles a day passing its loudest side both ways, then the average dwelling's level and
//! the relative risk of ischaemic heart disease over the dwellings. A weekday stands for every
//! day, and the city is as founded.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example loudest-block-probe -- [km/h]

use game::{Game, NoiseExposureDefaults, SpeedLimitDefaults};
use sim_core::network::LinkId;

/// The link back along the same street as `link`, if any.
fn back(game: &Game, link: LinkId) -> Option<LinkId> {
    let g = game.lens().meso().graph();
    let (a, b) = (g.link(link).from, g.link(link).to);
    (0..g.link_count()).map(LinkId).find(|&l| g.link(l).from == b && g.link(l).to == a)
}

/// Prints `game`'s blocks and dwellings' levels, and gives the loudest block's loudest kerb.
fn report(name: &str, game: &Game, n: &NoiseExposureDefaults) -> LinkId {
    let (_, ihd) = &n.ihd;
    let day = game.vehicles_a_day();
    let levels = game.block_lden(n);
    println!("{name}");
    println!("  block  land use  dwellings  south   east  north   west  loudest  its street's vehicles a day, kerb and back  signed");
    let (mut heard, mut risk, mut all) = (0.0, 0.0, 0.0);
    let mut loudest = (f64::NEG_INFINITY, LinkId(0));
    for l in &levels {
        let on: Vec<_> = game.city().demand.blocks.iter().filter(|b| (b.column, b.row) == (l.column, l.row)).collect();
        let homes = on.iter().filter_map(|b| b.dwellings).fold(0.0, |a, b| a + b);
        let uses: Vec<&str> = on.iter().map(|b| b.land_use.as_str()).collect();
        let kerbs = game.city().kerbs(l.column, l.row);
        let side = (0..4).max_by(|&a, &b| l.sides[a].unwrap_or(0.0).total_cmp(&l.sides[b].unwrap_or(0.0))).unwrap();
        let kerb = kerbs[side];
        let passing = |k: LinkId| day[k.0].0 + day[k.0].1;
        let other = back(game, kerb).map_or(0.0, passing);
        let db = l.db.unwrap_or(0.0);
        if db > loudest.0 {
            loudest = (db, kerb);
        }
        let sides: Vec<String> = l.sides.iter().map(|s| s.map_or("     -".to_owned(), |d| format!("{d:>6.2}"))).collect();
        let signed = game.street_limit(kerb).map_or("no".to_owned(), |s| format!("{:.0} km/h", s.limit * 3.6));
        println!(
            "  {},{}    {:<8}  {homes:>9.0}  {}  {db:>7.2}  {:>21.0} {other:>21.0}  {signed}",
            l.column,
            l.row,
            uses.join("+"),
            sides.join(" "),
            passing(kerb),
        );
        heard += homes * db;
        risk += homes * l.db.map_or(0.0, |d| ihd.relative_risk(d));
        all += homes;
    }
    println!("  average dwelling's Lden {:.2} dB, relative risk {:.5}", heard / all, risk / all);
    loudest.1
}

fn main() -> Result<(), String> {
    let km_h: f64 = std::env::args().nth(1).map_or(Ok(30.0), |a| a.parse().map_err(|_| format!("not a speed: {a}")))?;
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let limit = SpeedLimitDefaults::load(&root, Some(km_h))?.limit;
    report("no limit", &Game::load(&root)?, &n);
    let mut game = Game::load(&root)?;
    let homes = game.streets_beside_homes();
    game.set_street_limit(&homes, limit)?;
    let kerb = report(&format!("the {} links beside homes signed {km_h} km/h", homes.len()), &game, &n);
    let street: Vec<LinkId> = std::iter::once(kerb).chain(back(&game, kerb)).collect();
    game.set_street_limit(&street, limit)?;
    report(&format!("those and the loudest block's loudest street, links {street:?}, signed {km_h} km/h"), &game, &n);
    Ok(())
}
