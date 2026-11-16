//! Each street of the starter city designed for its own traffic, as the game designs it: the
//! ESALs each link carries in a weekday (`Game::esals_a_day`), and the structural number that
//! carries them over the design period, `years` if given, else the gameplay default
//! `pavement-design-period-years`, on the game's subgrade, or `mr_psi` if given, at the game's
//! reliability and fall in serviceability. It prints the ESALs a day, the design ESALs and the
//! structural numbers over the links that carry any.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example street-design-probe -- [years [mr_psi]]

use game::{Game, PavementDefaults};

fn spread(name: &str, mut v: Vec<f64>) {
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    println!("{name}: least {:.4}, quartiles {:.4} / {:.4} / {:.4}, most {:.4}", v[0], at(0.25), at(0.5), at(0.75), v[v.len() - 1]);
}

fn main() {
    let root = pack::repo_root().expect("repo root");
    let game = Game::load(&root).expect("starter city");
    let mut p = PavementDefaults::load(&root).expect("pavement defaults");
    if let Some(years) = std::env::args().nth(1) {
        p.design.1.years = years.parse().expect("years");
    }
    if let Some(mr) = std::env::args().nth(2) {
        p.design.1.mr_psi = mr.parse().expect("mr_psi");
    }
    let design = p.design.1;
    let day = game.esals_a_day(&p);
    let used: Vec<f64> = day.iter().copied().filter(|&d| d > 0.0).collect();
    println!(
        "{} of {} links carry ESALs in a day; design over {} years at growth {} on a {} psi subgrade",
        used.len(),
        day.len(),
        design.years,
        design.growth,
        design.mr_psi
    );
    spread("ESALs a day", used.clone());
    spread("design ESALs, millions", used.iter().map(|&d| design.esals(d) / 1e6).collect());
    spread("structural number", used.iter().map(|&d| design.pavement(d).structure.sn).collect());
}
