//! How the road noise annoys the dwellings' residents (`Game::noise_annoyance`) under the levers
//! a player has: the starter city as founded, signed with each of the limits the viewer's `S`
//! steps through (`Game::load_under`), with only the streets beside homes signed 30 km/h
//! (`Game::set_street_limit`), and after `rounds` rounds of development
//! (`DevelopmentDefaults::develop`). For each it prints the dwellings, the level the average
//! dwelling hears at its most exposed façade (`Game::noise_health`), the dwellings whose
//! residents Guski 2017's curve leaves highly annoyed and their share, the curve's share at the
//! quietest and the loudest home, and the odds of being highly annoyed against the city as
//! founded by the review's pooled odds ratio per 10 dB, at the average dwelling's change in
//! level. The curve, its range and the odds ratio are read around urban-environment-health's
//! pack, which exports no annoyance effect. A weekday stands for every day.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example noise-annoyance-probe -- [rounds]

use game::{DevelopmentDefaults, Game, MacroDefaults, NoiseExposureDefaults, SpeedLimitDefaults};

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(5), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let n = NoiseExposureDefaults::load(&root)?;
    let a = &n.annoyance;
    let [k0, k1, k2] = a.annoyance.coefficients;
    println!(
        "{} at {}: %HA = {k0} {} {} × Lden + {k2} × Lden² over {:.0}–{:.0} dB, {:.2}% at 53.3 dB; odds {} per 10 dB; a dwelling nothing passes has none",
        a.node,
        a.tier,
        if k1 < 0.0 { "−" } else { "+" },
        k1.abs(),
        a.annoyance.range.0,
        a.annoyance.range.1,
        a.annoyance.highly_annoyed(53.3),
        a.annoyance.odds_per_10_db
    );
    let mut cases: Vec<(String, Game)> = vec![("as founded".to_string(), Game::load(&root)?)];
    for km_h in [50.0, 40.0, 30.0] {
        cases.push((format!("every street {km_h:.0} km/h"), Game::load_under(&root, Some(km_h))?));
    }
    let mut homes = Game::load(&root)?;
    let beside = homes.streets_beside_homes();
    homes.set_street_limit(&beside, SpeedLimitDefaults::load(&root, Some(30.0))?.limit)?;
    cases.push(("streets beside homes 30 km/h".to_string(), homes));
    let (d, macro_) = (DevelopmentDefaults::load(&root)?, MacroDefaults::load(&root)?);
    let mut grown = Game::load(&root)?;
    for _ in 0..rounds {
        let (demand, _) = d.develop(grown.city())?;
        grown.set_demand(demand, &macro_, None)?;
    }
    cases.push((format!("after {rounds} rounds of development"), grown));
    println!("case                               dwellings  average Lden  highly annoyed  share %  quietest home %  loudest home %  odds vs founded");
    let mut founded = None;
    for (name, game) in cases {
        let h = game.noise_health(&n).ok_or("the city has no dwellings")?;
        let s = game.noise_annoyance(&n).ok_or("the city has no dwellings")?;
        let from = *founded.get_or_insert(h.average);
        println!(
            "{name:<34} {:>9.0}  {:>12.2}  {:>14.1}  {:>7.2}  {:>15.2}  {:>14.2}  {:>15.4}",
            s.dwellings,
            h.average,
            s.highly_annoyed,
            s.share,
            s.quietest_home,
            s.loudest_home,
            a.annoyance.odds_ratio(from, h.average)
        );
    }
    Ok(())
}
