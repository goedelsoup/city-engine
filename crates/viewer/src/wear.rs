//! The pavement wear overlay: `W` shades each link by how many years its pavement would last if
//! the ESALs it carried over the last few game minutes kept coming at that rate, day and night.
//! That is a projection from a moment of the day, not a forecast. Each link's pavement is
//! designed for its own weekday traffic, so a link wears out in its design period at the day's
//! mean rate and the overlay shows which run ahead of it now. The ESALs and each pavement's life
//! are the game's, from [`Game::link_esals`], [`Game::esals_a_day`] and [`PavementDefaults`],
//! and the window, the sampling, the projection and the colours are drawing choices. It also
//! keeps what the inspect panel shows of a link's pavement: its design and when the game's
//! improvement rule resurfaces it, over a span of years that is a drawing choice, and the water
//! main under its block and the transformer serving it, from [`Game::mains`] and
//! [`Game::transformers`].

use std::collections::VecDeque;

use bevy::prelude::*;
use game::{Game, Main, PavementDefaults, PowerDefaults, Transformer, WaterDefaults};
use sim_core::network::LinkId;
use sim_core::pavement::{Pavement, Treatment};

use crate::pm25::Pm25;
use crate::City;

/// Game seconds between samples of each link's ESALs so far.
const SAMPLE: f64 = 30.0;
/// Game seconds the overlay's rate is taken over, at most.
const WINDOW: f64 = 300.0;
/// Seconds in a year of 365.25 days.
const YEAR: f64 = 365.25 * 86_400.0;
/// The colours run over this factor either side of the design period: a link that would last
/// the period over it or less is the reddest, and one that would last the period times it or
/// more is dark.
pub const SPAN: f64 = 10.0;
/// Years of improvements the inspect panel lists.
pub const HORIZON: f64 = 60.0;

#[derive(Resource)]
pub struct Wear {
    pub pavement: PavementDefaults,
    /// Each link's weekday ESALs, by link id.
    pub a_day: Vec<f64>,
    /// Each link's pavement, by link id.
    pub pavements: Vec<Pavement>,
    /// Whether each link is classed an arterial, by link id.
    pub arterials: Vec<bool>,
    /// Each link's improvements over [`HORIZON`], with the years from new, by link id.
    pub plans: Vec<Vec<(f64, Treatment)>>,
    /// The city's water mains, one under each block.
    pub mains: Vec<Main>,
    /// The city's transformers, one serving each block.
    pub transformers: Vec<Transformer>,
    pub on: bool,
    /// Game time and each link's ESALs so far, oldest first.
    samples: VecDeque<(f64, Vec<f64>)>,
}

impl Wear {
    /// The overlay over `game`'s links, its pavement design read under `root`.
    pub fn load(root: &std::path::Path, game: &Game) -> Result<Self, String> {
        let pavement = PavementDefaults::load(root)?;
        let a_day = game.esals_a_day(&pavement);
        let pavements = a_day.iter().map(|&a| pavement.design.1.pavement(a)).collect();
        let arterials = pavement.arterials(&a_day);
        let plans = a_day.iter().zip(&arterials).map(|(&a, &arterial)| pavement.improvements(a, a, arterial, HORIZON)).collect();
        let mains = game.mains(&WaterDefaults::load(root)?);
        let transformers = game.transformers(&PowerDefaults::load(root)?);
        Ok(Wear { pavement, a_day, pavements, arterials, plans, mains, transformers, on: false, samples: VecDeque::new() })
    }

    /// The water main under link `l`'s block.
    pub fn main_under(&self, l: LinkId) -> Option<&Main> {
        self.mains.iter().find(|m| m.links.contains(&l))
    }

    /// The transformer serving link `l`'s block.
    pub fn transformer_serving(&self, l: LinkId) -> Option<&Transformer> {
        self.transformers.iter().find(|t| t.links.contains(&l))
    }

    /// Takes a sample if one is due, and lets go of those older than the window needs.
    fn sample(&mut self, game: &Game) {
        let t = game.lens().time();
        if self.samples.back().is_some_and(|&(s, _)| t < s) {
            self.samples.clear();
        }
        if self.samples.back().is_none_or(|&(s, _)| t - s >= SAMPLE) {
            self.samples.push_back((t, game.link_esals(&self.pavement)));
        }
        while self.samples.len() > 2 && t - self.samples[1].0 >= WINDOW {
            self.samples.pop_front();
        }
    }

    /// The years each link's pavement would last at the rate it carried ESALs between the
    /// oldest sample and the newest, by link id (infinite for a link that carried none), with
    /// the seconds between them; none before two samples.
    pub fn years(&self) -> Option<(Vec<f64>, f64)> {
        let ((t0, a), (t1, b)) = (self.samples.front()?, self.samples.back()?);
        let dt = t1 - t0;
        if dt <= 0.0 {
            return None;
        }
        let lives = self.pavements.iter().map(Pavement::life_esals);
        Some((a.iter().zip(b).zip(lives).map(|((a, b), life)| life / ((b - a) / dt * YEAR)).collect(), dt))
    }

    /// The years each link's pavement is designed to last.
    pub fn design_years(&self) -> f64 {
        self.pavement.design.1.years
    }
}

/// How soon a link wears out on the colours' scale, against `design` years: 1 at the design
/// period over [`SPAN`] or sooner, 0 at it times [`SPAN`] or later, and between them by the
/// logarithm of the years, a link wearing out on time at ½.
pub fn soonness(years: f64, design: f64) -> f64 {
    (0.5 - (years / design).log10() / (2.0 * SPAN.log10())).clamp(0.0, 1.0)
}

pub struct WearPlugin;

impl Plugin for WearPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sample.after(crate::step).before(crate::draw));
    }
}

/// `W` toggles the overlay, and turns the PM2.5 overlay off as it comes on; they shade the same
/// links.
fn sample(input: Res<ButtonInput<KeyCode>>, city: Res<City>, mut wear: ResMut<Wear>, mut pm: ResMut<Pm25>) {
    if input.just_pressed(KeyCode::KeyW) {
        wear.on = !wear.on;
        if wear.on {
            pm.on = false;
        }
    }
    wear.sample(&city.game);
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::LENS_MAX_SPEED;

    #[test]
    fn years_come_after_two_samples_and_follow_the_window_s_esals() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut wear = Wear::load(&root, &game).expect("pavement defaults");
        game.set_speed(LENS_MAX_SPEED);
        wear.sample(&game);
        assert!(wear.years().is_none());
        let start = game.lens().time();
        while game.lens().time() < start + 2.0 * WINDOW {
            game.frame(0.05);
            wear.sample(&game);
        }
        let (years, dt) = wear.years().expect("years");
        assert!((WINDOW..WINDOW + 2.0 * SAMPLE).contains(&dt), "{dt}");
        assert!(years.iter().all(|&y| y > 0.0));
        assert!(years.iter().any(|y| y.is_finite()));
        assert_eq!((soonness(0.5, 20.0), soonness(20.0, 20.0), soonness(400.0, 20.0), soonness(f64::INFINITY, 20.0)), (1.0, 0.5, 0.0, 0.0));
    }
}
