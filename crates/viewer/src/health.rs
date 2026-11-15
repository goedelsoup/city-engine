//! The health readout: `N` gives what road noise at the dwellings' façades does to their risk of
//! ischaemic heart disease, by urban-environment-health's effect, from [`Game::noise_health`],
//! the share of their residents it leaves highly annoyed, by Guski 2017's curve read around the
//! pack, from [`Game::noise_annoyance`], and what the walking and cycling the day's trips make
//! is worth by WHO HEAT, from [`Game::active_health`]. The figures are the game's; working the noise out again only when
//! the city's dwellings, workers, streets, speeds or cordon charge change is a drawing choice,
//! since each takes a day of routing.

use bevy::prelude::*;
use game::{Game, HeatDefaults, NoiseAnnoyance, NoiseExposureDefaults, NoiseHealth};

use crate::City;

#[derive(Resource)]
pub struct Health {
    noise: NoiseExposureDefaults,
    heat: HeatDefaults,
    pub on: bool,
    /// What the last working out found, the heart disease risk and the annoyance, with what the
    /// city stood at then.
    last: Option<(Stand, Option<NoiseHealth>, Option<NoiseAnnoyance>)>,
}

/// What the city's noise depends on, compared to see whether it must be worked out again: its
/// dwellings, its workers, its links, the cars' desired speeds on them and the cordon's charge.
#[derive(Debug, Clone, PartialEq)]
struct Stand(f64, f64, usize, Vec<f64>, f64);

fn stand(game: &Game) -> Stand {
    let city = game.city();
    let micro = game.lens().micro();
    let n = micro.graph().link_count();
    Stand(
        city.demand.blocks.iter().filter_map(|b| b.dwellings).sum(),
        city.demand.workers,
        n,
        (0..n).map(|l| micro.link_idm(sim_core::network::LinkId(l)).v0).collect(),
        game.cordon().map_or(0.0, |c| c.charge),
    )
}

impl Health {
    pub fn load(root: &std::path::Path) -> Result<Self, String> {
        Ok(Health { noise: NoiseExposureDefaults::load(root)?, heat: HeatDefaults::load(root)?, on: false, last: None })
    }

    /// Works out what road noise does to the dwellings, unless the city stands as it did when
    /// it was last worked out.
    fn update(&mut self, game: &Game) {
        let now = stand(game);
        if self.last.as_ref().is_none_or(|(s, _, _)| *s != now) {
            self.last = Some((now, game.noise_health(&self.noise), game.noise_annoyance(&self.noise)));
        }
    }

    /// The readout's lines, while it is on.
    pub fn text(&self, game: &Game) -> Option<String> {
        if !self.on {
            return None;
        }
        let (effect, ihd) = &self.noise.ihd;
        let noise = match self.last.as_ref().and_then(|(_, h, _)| *h) {
            Some(h) => format!(
                "\nroad noise: the average dwelling hears {:.1} dB Lden at its most exposed façade, the loudest home {:.1}; \
                 {:.0} of {:.0} dwellings above {:.0} dB, where heart disease risk starts to rise; \
                 risk of ischaemic heart disease over the dwellings {:.1}% above a quiet street's ({effect})",
                h.average,
                h.loudest_home,
                h.above,
                h.dwellings,
                ihd.threshold,
                100.0 * (h.relative_risk - 1.0)
            ),
            None => "\nroad noise: the city has no dwellings".to_string(),
        };
        let annoyance = match self.last.as_ref().and_then(|(_, _, a)| *a) {
            Some(a) => format!(
                "\nroad noise annoyance: {:.1}% of the dwellings' residents highly annoyed, {:.0} of {:.0} dwellings, \
                 from {:.1}% at the quietest home to {:.1}% at the loudest, by Guski 2017's curve ({}), \
                 which attributes nothing below about 50 dB",
                a.share, a.highly_annoyed, a.dwellings, a.quietest_home, a.loudest_home, self.noise.annoyance.node
            ),
            None => String::new(),
        };
        const WEEK_MIN: f64 = 7.0 * 24.0 * 60.0;
        let active = match game.active_health(&self.heat) {
            Some(a) => format!(
                "\nwalking and cycling: {:.0} of the day's {:.0} person trips walked, {:.1}%; \
                 a worker making {:.0} commutes a week at the day's mean trip walks {:.1} min and cycles {:.1} min a week; \
                 WHO HEAT takes {:.2}% and {:.2}% off all-cause mortality risk, given apart",
                a.walked,
                a.persons,
                100.0 * a.walked / a.persons,
                self.heat.commutes,
                a.walking * WEEK_MIN,
                a.cycling * WEEK_MIN,
                100.0 * a.walking_off,
                100.0 * a.cycling_off
            ),
            None => "\nwalking and cycling: the trips are not split by mode".to_string(),
        };
        Some(noise + &annoyance + &active)
    }
}

pub struct HealthPlugin;

impl Plugin for HealthPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, toggle);
    }
}

/// `N` turns the readout on and off; while it is on, it follows the city.
fn toggle(input: Res<ButtonInput<KeyCode>>, city: Res<City>, mut health: ResMut<Health>) {
    if input.just_pressed(KeyCode::KeyN) {
        health.on = !health.on;
    }
    if health.on {
        health.update(&city.game);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn n_gives_the_dwellings_heart_disease_risk_from_road_noise_and_follows_the_speeds() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut health = Health::load(&root).expect("defaults");
        assert!(health.text(&game).is_none());
        health.on = true;
        health.update(&game);
        let free = health.last.clone().and_then(|(_, h, _)| h).expect("the city has dwellings");
        let annoyed = health.last.clone().and_then(|(_, _, a)| a).expect("the city has dwellings");
        assert_eq!(Some(free), game.noise_health(&health.noise));
        assert_eq!(Some(annoyed), game.noise_annoyance(&health.noise));
        assert!(health.text(&game).is_some_and(|t| t.contains("ischaemic heart disease")
            && t.contains("road-noise-raises-ihd-incidence")
            && t.contains("highly annoyed")
            && t.contains("guski-2017-road-noise-annoyance")
            && t.contains("WHO HEAT takes")
            && t.contains("person trips walked")));
        let limit = game::SpeedLimitDefaults::load(&root, Some(30.0)).expect("a limit");
        game.set_speed_limit(&limit).expect("signed");
        health.update(&game);
        let slow = health.last.clone().and_then(|(_, h, _)| h).unwrap();
        let slow_annoyed = health.last.clone().and_then(|(_, _, a)| a).unwrap();
        assert!(slow.relative_risk < free.relative_risk && slow.average < free.average, "{free:?} to {slow:?}");
        assert!(slow_annoyed.share < annoyed.share, "{annoyed:?} to {slow_annoyed:?}");
        // A cordon charge sends the trips by other routes, and the noise is worked out again.
        let offices: Vec<(usize, usize)> =
            game.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
        game.set_cordon(game::Cordon { blocks: offices, charge: 4.0 }).expect("charged");
        let before = health.last.clone().unwrap().0;
        health.update(&game);
        assert_ne!(health.last.clone().unwrap().0, before);
    }
}
