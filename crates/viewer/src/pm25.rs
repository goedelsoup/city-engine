//! The non-exhaust PM2.5 overlay: `E` shades each link by what the game says its vehicles emitted
//! on it over the last few game minutes, per kilometre of link and per hour. The figures are the
//! game's, from [`Game::link_pm25`]; the window, the sampling and the colours are drawing choices.
//! It shows emission along links, not a concentration: the engine disperses nothing.

use std::collections::VecDeque;

use bevy::prelude::*;
use game::{EnvironmentDefaults, Game};
use sim_core::emission::NonExhaustPm25;
use sim_core::network::LinkId;

use crate::City;

/// Game seconds between samples of each link's emission so far.
const SAMPLE: f64 = 30.0;
/// Game seconds the overlay's rate is taken over, at most.
const WINDOW: f64 = 300.0;

#[derive(Resource)]
pub struct Pm25 {
    pm: NonExhaustPm25,
    pub on: bool,
    /// Game time and each link's emission so far, kg, oldest first.
    samples: VecDeque<(f64, Vec<f64>)>,
}

impl Pm25 {
    pub fn load(root: &std::path::Path) -> Result<Self, String> {
        Ok(Pm25 { pm: EnvironmentDefaults::load(root)?.pm25.1, on: false, samples: VecDeque::new() })
    }

    /// Takes a sample if one is due, and lets go of those older than the window needs.
    fn sample(&mut self, game: &Game) {
        let t = game.lens().time();
        if self.samples.back().is_some_and(|&(s, _)| t < s) {
            self.samples.clear();
        }
        if self.samples.back().is_none_or(|&(s, _)| t - s >= SAMPLE) {
            self.samples.push_back((t, game.link_pm25(&self.pm)));
        }
        while self.samples.len() > 2 && t - self.samples[1].0 >= WINDOW {
            self.samples.pop_front();
        }
    }

    /// Each link's emission between the oldest sample and the newest, g per km of link per hour,
    /// by link id, with the seconds between them; none before two samples.
    pub fn rates(&self, game: &Game) -> Option<(Vec<f64>, f64)> {
        let ((t0, a), (t1, b)) = (self.samples.front()?, self.samples.back()?);
        let dt = t1 - t0;
        if dt <= 0.0 {
            return None;
        }
        let g = game.lens().micro().graph();
        let rates = (0..g.link_count())
            .map(|l| {
                let link = g.link(LinkId(l));
                let (p, q) = (g.junction(link.from).position, g.junction(link.to).position);
                let km = (q[0] - p[0]).hypot(q[1] - p[1]) / 1000.0;
                (b[l] - a[l]) * 1000.0 / km / (dt / 3600.0)
            })
            .collect();
        Some((rates, dt))
    }

    /// The city's emission so far, g.
    pub fn total(&self, game: &Game) -> f64 {
        game.pm25(&self.pm) * 1000.0
    }
}

/// A link's colour at `share` of the highest rate on any link: dark at none, through amber to
/// red.
pub fn colour(share: f64) -> Color {
    let x = share.clamp(0.0, 1.0) as f32;
    Color::hsl(50.0 * (1.0 - x), 0.85, 0.18 + 0.37 * x)
}

pub struct Pm25Plugin;

impl Plugin for Pm25Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sample.after(crate::step).before(crate::draw));
    }
}

/// `E` toggles the overlay, and turns the wear overlay off as it comes on.
fn sample(input: Res<ButtonInput<KeyCode>>, city: Res<City>, mut pm: ResMut<Pm25>, mut wear: ResMut<crate::wear::Wear>) {
    if input.just_pressed(KeyCode::KeyE) {
        pm.on = !pm.on;
        if pm.on {
            wear.on = false;
        }
    }
    pm.sample(&city.game);
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::LENS_MAX_SPEED;

    #[test]
    fn rates_come_after_two_samples_and_count_only_the_window() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut pm = Pm25::load(&root).expect("pm2.5 defaults");
        game.set_speed(LENS_MAX_SPEED);
        pm.sample(&game);
        assert!(pm.rates(&game).is_none());
        let start = game.lens().time();
        while game.lens().time() < start + 2.0 * WINDOW {
            game.frame(0.05);
            pm.sample(&game);
        }
        let (rates, dt) = pm.rates(&game).expect("rates");
        assert!((WINDOW..WINDOW + 2.0 * SAMPLE).contains(&dt), "{dt}");
        assert!(rates.iter().all(|&r| r >= 0.0) && rates.iter().any(|&r| r > 0.0));
        // The window's grams are fewer than the run's.
        let g = game.lens().micro().graph();
        let km = |l: usize| {
            let link = g.link(LinkId(l));
            let (p, q) = (g.junction(link.from).position, g.junction(link.to).position);
            (q[0] - p[0]).hypot(q[1] - p[1]) / 1000.0
        };
        let window: f64 = rates.iter().enumerate().map(|(l, r)| r * km(l) * dt / 3600.0).sum();
        assert!(window > 0.0 && window < pm.total(&game));
    }
}
