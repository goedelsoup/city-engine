//! The starter city's streets improved over the years as the game improves them: each link's
//! pavement designed for its weekday ESALs (`Game::pavements`), then FHWA HERS's rule checked a
//! period at a time (`Game::improvements`) at each street's class's levels, over `years` if
//! given, else 60. It prints when the streets of each class are first resurfaced, how often in
//! all, any reconstruction, and the years in which any street is improved.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example resurfacing-probe -- [years]

use game::{Game, PavementDefaults};
use sim_core::pavement::Treatment;

fn main() {
    let root = pack::repo_root().expect("repo root");
    let game = Game::load(&root).expect("starter city");
    let p = PavementDefaults::load(&root).expect("pavement defaults");
    let years: f64 = std::env::args().nth(1).map_or(60.0, |y| y.parse().expect("years"));
    let (set, _, period) = &p.improvement;
    println!("{set}: checked every {period} yr, over {years} yr");
    let all = game.improvements(&p, years);
    let arterials = p.arterials(&game.esals_a_day(&p));
    for arterial in [true, false] {
        let (class, rule) = p.rule(arterial);
        let mut first: Vec<f64> =
            all.iter().zip(&arterials).filter(|&(_, &a)| a == arterial).filter_map(|(d, _)| d.first().map(|&(y, _)| y)).collect();
        first.sort_by(f64::total_cmp);
        println!(
            "{class} (resurface below {}, reconstruct below {}): {} links, first resurfaced at {:?} to {:?} yr",
            rule.deficiency,
            rule.reconstruction,
            first.len(),
            first.first(),
            first.last()
        );
    }
    let mut first: Vec<f64> = all.iter().filter_map(|d| d.first().map(|&(y, _)| y)).collect();
    first.sort_by(f64::total_cmp);
    let counts: Vec<usize> = all.iter().map(Vec::len).collect();
    let rebuilt = all.iter().flatten().filter(|&&(_, t)| t == Treatment::Reconstruct).count();
    println!("{} of {} links resurfaced; first at {:?} to {:?} yr", first.len(), all.len(), first.first(), first.last());
    println!("improvements a link: {} to {}; reconstructions {rebuilt}", counts.iter().min().unwrap(), counts.iter().max().unwrap());
    let mut by_year: Vec<(f64, usize)> = Vec::new();
    for &(y, _) in all.iter().flatten() {
        match by_year.iter_mut().find(|(at, _)| *at == y) {
            Some((_, n)) => *n += 1,
            None => by_year.push((y, 1)),
        }
    }
    by_year.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("year: links improved  {}", by_year.iter().map(|(y, n)| format!("{y}:{n}")).collect::<Vec<_>>().join("  "));
}
