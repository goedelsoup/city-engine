//! The speed limit control: `S` steps the limit the streets are signed with through [`LIMITS`],
//! km/h, by [`Game::set_speed_limit`]; drivers give up the gameplay default share of their
//! desired speed's excess over it, and the game splits and assigns its trips again on the new
//! speeds. `H` signs only the streets beside homes with the last of [`LIMITS`], in place of the
//! city's, by [`Game::set_street_limit`], or gives them back to the city's limit. The readout
//! gives the limits, the speed the cars and heavy vehicles then want, and the day–evening–night
//! level the average dwelling hears at its façade with the loudest home's and the loudest
//! block's, with homes or without, worked out at each
//! step. The steps are a drawing choice.

use bevy::prelude::*;
use game::{Game, NoiseExposureDefaults, NoiseHealth, SpeedLimitDefaults};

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
    /// Whether the streets beside homes are signed with the last of [`LIMITS`].
    pub homes: bool,
    /// What road noise does to the dwellings as of the last step.
    lden: Option<NoiseHealth>,
    /// Why the last step was refused, if it was.
    pub refused: Option<String>,
}

impl SpeedControl {
    /// The game's defaults under each limit, under `root`, with the streets as `game` has them:
    /// at the step of [`LIMITS`] the city is signed with, none if it is signed with none of
    /// them, and with the homes signed if every street beside them is, as a saved map may have
    /// them.
    pub fn load(root: &std::path::Path, game: &Game) -> Result<Self, String> {
        let signed: Vec<SpeedLimitDefaults> = LIMITS.iter().map(|&k| SpeedLimitDefaults::load(root, k)).collect::<Result<_, _>>()?;
        let at = signed.iter().position(|s| s.limit.map(|l| l.limit) == game.speed_limit().map(|l| l.limit)).unwrap_or(0);
        let homes = game.streets_beside_homes();
        let homes = !homes.is_empty() && homes.iter().all(|&l| game.street_limit(l).is_some());
        let mut control = SpeedControl { signed, noise: NoiseExposureDefaults::load(root)?, at, homes, lden: None, refused: None };
        control.lden = control.heard(game);
        Ok(control)
    }

    /// Steps to the next limit, back to none after the last, and signs `game`'s streets with it.
    pub fn step(&mut self, game: &mut Game) {
        let next = (self.at + 1) % LIMITS.len();
        self.refused = game.set_speed_limit(&self.signed[next]).err();
        if self.refused.is_none() {
            self.at = next;
            self.lden = self.heard(game);
        }
    }

    /// Signs the streets beside homes with the last of [`LIMITS`], or gives them back to the
    /// city's limit.
    pub fn toggle_homes(&mut self, game: &mut Game) {
        let limit = if self.homes { None } else { self.signed[LIMITS.len() - 1].limit };
        self.refused = game.set_street_limit(&game.streets_beside_homes(), limit).err();
        if self.refused.is_none() {
            self.homes = !self.homes;
            self.lden = self.heard(game);
        }
    }

    fn heard(&self, game: &Game) -> Option<NoiseHealth> {
        game.noise_health(&self.noise)
    }

    /// The readout's line, while a limit is set or a step was refused.
    pub fn text(&self, game: &Game) -> Option<String> {
        if let Some(e) = &self.refused {
            return Some(format!("\nspeed limit refused: {e}"));
        }
        let mut signed = Vec::new();
        if let Some(km_h) = LIMITS[self.at] {
            signed.push(format!("streets signed {km_h:.0} km/h: cars want {:.0} km/h", game.defaults().idm.1.v0 * 3.6));
        }
        if self.homes {
            let km_h = LIMITS[LIMITS.len() - 1].unwrap_or(f64::NAN);
            let homes = game.streets_beside_homes();
            let car = homes.first().map_or(f64::NAN, |&l| game.lens().micro().link_idm(l).v0 * 3.6);
            signed.push(format!("{} links beside homes signed {km_h:.0} km/h: cars want {car:.0} km/h on them", homes.len()));
        }
        if signed.is_empty() {
            return None;
        }
        let heavy = game.heavy().map_or(String::new(), |h| format!(", heavy vehicles {:.0} km/h", h.v0 * 3.6));
        let lden = self.lden.map_or(String::new(), |h| {
            format!(
                "; the average dwelling hears {:.1} dB Lden, the loudest home {:.1}, the loudest block {:.1}",
                h.average, h.loudest_home, h.loudest_block
            )
        });
        Some(format!("\n{}{heavy}{lden}", signed.join("; ")))
    }
}

pub struct SpeedPlugin;

impl Plugin for SpeedPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, step);
    }
}

/// `S` steps the limit; `H` signs the streets beside homes or gives them back.
fn step(input: Res<ButtonInput<KeyCode>>, mut city: ResMut<City>, mut control: ResMut<SpeedControl>) {
    if input.just_pressed(KeyCode::KeyS) {
        control.step(&mut city.game);
    }
    if input.just_pressed(KeyCode::KeyH) {
        control.toggle_homes(&mut city.game);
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
        let unsigned = control.lden.expect("the city has dwellings").average;
        assert!(control.text(&game).is_none());
        let mut last = (game.defaults().idm.1.v0, unsigned);
        for &km_h in &LIMITS[1..] {
            control.step(&mut game);
            assert_eq!(control.refused, None);
            assert_eq!(game.speed_limit().map(|l| l.limit), km_h.map(|k| k / 3.6));
            let now = (game.defaults().idm.1.v0, control.lden.unwrap().average);
            assert!(now.0 < last.0 && now.1 < last.1, "{last:?} to {now:?}");
            last = now;
        }
        assert!(control.text(&game).is_some_and(|t| t.contains("signed 30 km/h")));
        control.step(&mut game);
        assert_eq!((control.at, game.speed_limit()), (0, None));
        // Each limit settles the drive from where the last left it, to within the feedback's share
        // of the trips and not to one figure, so the unsigned level comes back to a hundredth of a dB.
        assert!((control.lden.unwrap().average - unsigned).abs() < 0.01);
    }

    #[test]
    fn h_signs_the_streets_beside_homes_alone_and_gives_them_back() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut control = SpeedControl::load(&root, &game).expect("defaults");
        let unsigned = control.lden.expect("the city has dwellings");
        let homes = game.streets_beside_homes();
        control.toggle_homes(&mut game);
        assert_eq!(control.refused, None);
        assert!(control.homes && game.speed_limit().is_none());
        assert!(homes.iter().all(|&l| game.street_limit(l).is_some_and(|s| (s.limit - 30.0 / 3.6).abs() < 1e-9)));
        let signed = control.lden.unwrap();
        assert!(signed.average < unsigned.average && signed.loudest_home < unsigned.loudest_home, "{unsigned:?} to {signed:?}");
        assert!(control.text(&game).is_some_and(|t| t.contains("beside homes signed 30 km/h") && t.contains("loudest home")));
        control.toggle_homes(&mut game);
        assert!(!control.homes && homes.iter().all(|&l| game.street_limit(l).is_none()));
        assert!(control.text(&game).is_none());
        let back = control.lden.unwrap();
        assert!(
            (back.average - unsigned.average).abs() < 1e-6
                && (back.loudest_home - unsigned.loudest_home).abs() < 1e-6
                && (back.loudest_block - unsigned.loudest_block).abs() < 1e-6
        );
    }
}
