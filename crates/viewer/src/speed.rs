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
    /// Whether the streets beside homes are signed with the last of [`LIMITS`].
    pub homes: bool,
    /// The level the average dwelling hears, the loudest block with dwellings' and the loudest
    /// block's, dB, as of the last step.
    lden: Option<(f64, f64, f64)>,
    /// Why the last step was refused, if it was.
    pub refused: Option<String>,
}

impl SpeedControl {
    /// The game's defaults under each limit, under `root`, with the streets as `game` has them,
    /// unsigned.
    pub fn load(root: &std::path::Path, game: &Game) -> Result<Self, String> {
        let signed = LIMITS.iter().map(|&k| SpeedLimitDefaults::load(root, k)).collect::<Result<_, _>>()?;
        let mut control =
            SpeedControl { signed, noise: NoiseExposureDefaults::load(root)?, at: 0, homes: false, lden: None, refused: None };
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

    fn heard(&self, game: &Game) -> Option<(f64, f64, f64)> {
        heard(game, &self.noise)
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
        let lden = self.lden.map_or(String::new(), |(average, home, loudest)| {
            format!("; the average dwelling hears {average:.1} dB Lden, the loudest home {home:.1}, the loudest block {loudest:.1}")
        });
        Some(format!("\n{}{heavy}{lden}", signed.join("; ")))
    }
}

/// The level the average dwelling in `game` hears at its façade, by `noise`, the loudest block
/// with dwellings' and the loudest block's, dB; none if the city has no dwellings.
pub fn heard(game: &Game, noise: &NoiseExposureDefaults) -> Option<(f64, f64, f64)> {
    let blocks = &game.city().demand.blocks;
    let levels = game.block_lden(noise);
    let (heard, homes, home) = levels.iter().fold((0.0, 0.0, f64::NEG_INFINITY), |(heard, homes, home), l| {
        let on: f64 = blocks.iter().filter(|b| (b.column, b.row) == (l.column, l.row)).filter_map(|b| b.dwellings).sum();
        let db = l.db.unwrap_or(0.0);
        (heard + on * db, homes + on, if on > 0.0 { home.max(db) } else { home })
    });
    let loudest = levels.iter().filter_map(|l| l.db).fold(f64::NEG_INFINITY, f64::max);
    (homes > 0.0).then(|| (heard / homes, home, loudest))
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
        let unsigned = control.lden.expect("the city has dwellings").0;
        assert!(control.text(&game).is_none());
        let mut last = (game.defaults().idm.1.v0, unsigned);
        for &km_h in &LIMITS[1..] {
            control.step(&mut game);
            assert_eq!(control.refused, None);
            assert_eq!(game.speed_limit().map(|l| l.limit), km_h.map(|k| k / 3.6));
            let now = (game.defaults().idm.1.v0, control.lden.unwrap().0);
            assert!(now.0 < last.0 && now.1 < last.1, "{last:?} to {now:?}");
            last = now;
        }
        assert!(control.text(&game).is_some_and(|t| t.contains("signed 30 km/h")));
        control.step(&mut game);
        assert_eq!((control.at, game.speed_limit()), (0, None));
        assert!((control.lden.unwrap().0 - unsigned).abs() < 1e-6);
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
        assert!(signed.0 < unsigned.0 && signed.1 < unsigned.1, "{unsigned:?} to {signed:?}");
        assert!(control.text(&game).is_some_and(|t| t.contains("beside homes signed 30 km/h") && t.contains("loudest home")));
        control.toggle_homes(&mut game);
        assert!(!control.homes && homes.iter().all(|&l| game.street_limit(l).is_none()));
        assert!(control.text(&game).is_none());
        assert!(
            (control.lden.unwrap().0 - unsigned.0).abs() < 1e-6
                && (control.lden.unwrap().1 - unsigned.1).abs() < 1e-6
                && (control.lden.unwrap().2 - unsigned.2).abs() < 1e-6
        );
    }
}
