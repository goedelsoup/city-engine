//! The speed limit control: `S` steps the limit the streets are signed with through [`LIMITS`],
//! km/h, by [`Game::set_speed_limit`]; drivers give up the gameplay default share of their
//! desired speed's excess over it, and the game splits and assigns its trips again on the new
//! speeds. The readout gives the limit, the speed the cars and heavy vehicles then want, and the
//! day–evening–night level the average dwelling hears at its façade, worked out at each step.
//! The steps are a drawing choice.

use bevy::prelude::*;
use game::{Game, NoiseExposureDefaults, SpeedLimitDefaults};

use crate::City;

/// The limits `S` steps through, km/h; none first.
pub const LIMITS: [Option<f64>; 4] = [None, Some(50.0), Some(40.0), Some(30.0)];

#[derive(Resource)]
pub struct SpeedControl {
    /// The game's defaults under each of [`LIMITS`], loaded once.
    signed: Vec<SpeedLimitDefaults>,
    noise: NoiseExposureDefaults,
    /// Where in [`LIMITS`] the limit is.
    pub at: usize,
    /// The level the average dwelling hears, dB, as of the last step.
    lden: Option<f64>,
    /// Why the last step was refused, if it was.
    pub refused: Option<String>,
}

impl SpeedControl {
    /// The game's defaults under each limit, under `root`, with the streets as `game` has them,
    /// unsigned.
    pub fn load(root: &std::path::Path, game: &Game) -> Result<Self, String> {
        let signed = LIMITS.iter().map(|&k| SpeedLimitDefaults::load(root, k)).collect::<Result<_, _>>()?;
        let mut control = SpeedControl { signed, noise: NoiseExposureDefaults::load(root)?, at: 0, lden: None, refused: None };
        control.lden = control.average_lden(game);
        Ok(control)
    }

    /// Steps to the next limit, back to none after the last, and signs `game`'s streets with it.
    pub fn step(&mut self, game: &mut Game) {
        let next = (self.at + 1) % LIMITS.len();
        self.refused = game.set_speed_limit(&self.signed[next]).err();
        if self.refused.is_none() {
            self.at = next;
            self.lden = self.average_lden(game);
        }
    }

    /// The level the average dwelling hears at its façade, dB; none if the city has no dwellings.
    fn average_lden(&self, game: &Game) -> Option<f64> {
        let blocks = &game.city().demand.blocks;
        let (heard, homes) = game.block_lden(&self.noise).iter().fold((0.0, 0.0), |(heard, homes), l| {
            let on: f64 = blocks.iter().filter(|b| (b.column, b.row) == (l.column, l.row)).filter_map(|b| b.dwellings).sum();
            (heard + on * l.db.unwrap_or(0.0), homes + on)
        });
        (homes > 0.0).then(|| heard / homes)
    }

    /// The readout's line, while a limit is set or a step was refused.
    pub fn text(&self, game: &Game) -> Option<String> {
        if let Some(e) = &self.refused {
            return Some(format!("\nspeed limit refused: {e}"));
        }
        let km_h = LIMITS[self.at]?;
        let heavy = game.heavy().map_or(String::new(), |h| format!(", heavy vehicles {:.0} km/h", h.v0 * 3.6));
        let lden = self.lden.map_or(String::new(), |db| format!("; the average dwelling hears {db:.1} dB Lden"));
        Some(format!("\nstreets signed {km_h:.0} km/h: cars want {:.0} km/h{heavy}{lden}", game.defaults().idm.1.v0 * 3.6))
    }
}

pub struct SpeedPlugin;

impl Plugin for SpeedPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, step);
    }
}

/// `S` steps the limit.
fn step(input: Res<ButtonInput<KeyCode>>, mut city: ResMut<City>, mut control: ResMut<SpeedControl>) {
    if input.just_pressed(KeyCode::KeyS) {
        control.step(&mut city.game);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_signs_a_lower_limit_quietens_the_dwellings_and_the_last_wraps_to_none() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut control = SpeedControl::load(&root, &game).expect("defaults");
        let unsigned = control.lden.expect("the city has dwellings");
        assert!(control.text(&game).is_none());
        let mut last = (game.defaults().idm.1.v0, unsigned);
        for &km_h in &LIMITS[1..] {
            control.step(&mut game);
            assert_eq!(control.refused, None);
            assert_eq!(game.speed_limit().map(|l| l.limit), km_h.map(|k| k / 3.6));
            let now = (game.defaults().idm.1.v0, control.lden.unwrap());
            assert!(now.0 < last.0 && now.1 < last.1, "{last:?} to {now:?}");
            last = now;
        }
        assert!(control.text(&game).is_some_and(|t| t.contains("signed 30 km/h")));
        control.step(&mut game);
        assert_eq!((control.at, game.speed_limit()), (0, None));
        assert!((control.lden.unwrap() - unsigned).abs() < 1e-6);
    }
}
