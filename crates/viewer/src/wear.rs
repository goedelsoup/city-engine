//! The pavement wear overlay: `W` shades each link by how many years its pavement would last if
//! the ESALs it carried over the last few game minutes kept coming at that rate, day and night.
//! That is a projection from a moment of the day, not a forecast; the ESALs and the pavement's
//! life are the game's, from [`Game::link_esals`] and [`PavementDefaults`], and the window, the
//! sampling, the projection and the colours are drawing choices.

use std::collections::VecDeque;

use bevy::prelude::*;
use game::{Game, PavementDefaults};

use crate::pm25::Pm25;
use crate::City;

/// Game seconds between samples of each link's ESALs so far.
const SAMPLE: f64 = 30.0;
/// Game seconds the overlay's rate is taken over, at most.
const WINDOW: f64 = 300.0;
/// Seconds in a year of 365.25 days.
const YEAR: f64 = 365.25 * 86_400.0;
/// The years the colours run over: a link that would last this little or less is the reddest,
/// and one that would last as long or longer is dark.
pub const SOONEST: f64 = 10.0;
pub const LATEST: f64 = 1000.0;

#[derive(Resource)]
pub struct Wear {
    pavement: PavementDefaults,
    pub on: bool,
    /// Game time and each link's ESALs so far, oldest first.
    samples: VecDeque<(f64, Vec<f64>)>,
}

impl Wear {
    pub fn load(root: &std::path::Path) -> Result<Self, String> {
        Ok(Wear { pavement: PavementDefaults::load(root)?, on: false, samples: VecDeque::new() })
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
        let life = self.pavement.pavement.1.life_esals();
        Some((a.iter().zip(b).map(|(a, b)| life / ((b - a) / dt * YEAR)).collect(), dt))
    }

    /// The pavement's life, ESALs.
    pub fn life(&self) -> f64 {
        self.pavement.pavement.1.life_esals()
    }
}

/// How soon a link wears out on the colours' scale: 1 at [`SOONEST`] years or sooner, 0 at
/// [`LATEST`] or later, and between them by the logarithm of the years.
pub fn soonness(years: f64) -> f64 {
    ((LATEST.log10() - years.log10()) / (LATEST.log10() - SOONEST.log10())).clamp(0.0, 1.0)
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
        let mut wear = Wear::load(&root).expect("pavement defaults");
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
        assert!(years.iter().any(|y| y.is_finite()) && years.iter().any(|y| y.is_infinite()));
        assert_eq!((soonness(SOONEST / 2.0), soonness(LATEST * 2.0), soonness(f64::INFINITY)), (1.0, 0.0, 0.0));
    }
}
