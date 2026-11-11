//! How much of the sunlight on the starter city's streets their asphalt reflects as it ages and
//! is resurfaced. Each link's pavement is improved as the resurfacing probe improves it
//! (`Game::improvements`), and its lanes' surface takes urban-environment-health's asphalt
//! albedo, aged from new or from its last resurfacing (`Game::street_albedo`) along the aging
//! model's course in the set the gameplay default `asphalt-albedo-set` names. It prints the
//! surface's albedo weighted by area, and the share of it laid within a year, in each of the
//! years given, else 0, half a year, 5, 10, then every ten to 60 and the years about the first
//! resurfacings. Junctions have no width in the engine and are not counted. No corpus carries an
//! albedo to an air temperature, so nothing here is a heat anyone feels. Output is evidence about
//! the engine, never about cities.
//!
//!     cargo run --release -p game --example street-albedo-probe -- [years...]

use game::{mean_albedo, EnvironmentDefaults, Game, PavementDefaults};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let mut years: Vec<f64> =
        std::env::args().skip(1).map(|a| a.parse().map_err(|_| format!("not a number: {a}"))).collect::<Result<_, _>>()?;
    if years.is_empty() {
        years = vec![0.0, 0.5, 5.0, 10.0, 14.0, 15.0, 16.0, 20.0, 25.0, 30.0, 40.0, 50.0, 60.0];
    }
    let game = Game::load(&root)?;
    let p = PavementDefaults::load(&root)?;
    let (set, a) = EnvironmentDefaults::load(&root)?.albedo;
    let horizon = years.iter().copied().fold(0.0, f64::max) + p.improvement.2;
    let done = game.improvements(&p, horizon);
    let (area, _) = mean_albedo(&game.street_albedo(&a, &done, 0.0));
    println!(
        "asphalt albedo set {set}: α(N) = {} + {}·N^{}, {:.1}% laid, {:.1}% at a year; {:.0} m² of lanes over {} links",
        a.alpha_0,
        a.a,
        a.b,
        a.at(0.0) * 100.0,
        a.at(1.0) * 100.0,
        area,
        done.len()
    );
    for year in years {
        let streets = game.street_albedo(&a, &done, year);
        let (_, mean) = mean_albedo(&streets);
        let young = streets.iter().filter(|&&(_, albedo)| albedo < a.at(1.0)).fold(0.0, |sum, &(m2, _)| sum + m2);
        println!("  year {year:>4}: albedo {:.3}, {:>5.1}% of the surface laid within a year", mean, 100.0 * young / area);
    }
    Ok(())
}
