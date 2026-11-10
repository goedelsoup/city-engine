//! The trial toggles: `T` picks the next of the game's switches on how the lens's vehicles
//! drive ([`game::Trial`]), and `Y` flips the one picked, by [`Game::set_trial`]; the game keeps
//! it when the city is laid again. The readout gives the one picked and those set away from how
//! the game loads them. The order and the keys are drawing choices.

use bevy::prelude::*;
use game::{Game, Trial};

use crate::City;

#[derive(Resource, Default)]
pub struct Trials {
    /// The trial picked, by index into [`Trial::ALL`], once `T` has been pressed.
    pub at: Option<usize>,
}

impl Trials {
    /// Picks the next trial, the first after none.
    pub fn next(&mut self) {
        self.at = Some(self.at.map_or(0, |a| (a + 1) % Trial::ALL.len()));
    }

    /// Flips the trial picked on `game`, if one is.
    pub fn flip(&self, game: &mut Game) {
        if let Some(a) = self.at {
            let t = Trial::ALL[a];
            let on = game.trial(t);
            game.set_trial(t, !on);
        }
    }

    /// The readout's line, once a trial is picked or while one is away from how the game loads.
    pub fn text(&self, game: &Game) -> Option<String> {
        let state = |t: Trial| if game.trial(t) { "on" } else { "off" };
        let away: Vec<String> = Trial::ALL
            .iter()
            .filter(|&&t| game.trial(t) != t.default_on(game.defaults()))
            .map(|&t| format!("{} {}", t.name(), state(t)))
            .collect();
        if self.at.is_none() && away.is_empty() {
            return None;
        }
        let mut s = match self.at {
            Some(a) => format!("\ntrial picked: {} {} (Y flips)", Trial::ALL[a].name(), state(Trial::ALL[a])),
            None => String::from("\n"),
        };
        if !away.is_empty() {
            s.push_str(&format!("{}away from the game's defaults: {}", if self.at.is_some() { "; " } else { "" }, away.join(", ")));
        }
        Some(s)
    }
}

pub struct TrialsPlugin;

impl Plugin for TrialsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Trials>().add_systems(Update, keys);
    }
}

/// `T` picks, `Y` flips.
fn keys(input: Res<ButtonInput<KeyCode>>, mut city: ResMut<City>, mut trials: ResMut<Trials>) {
    if input.just_pressed(KeyCode::KeyT) {
        trials.next();
    }
    if input.just_pressed(KeyCode::KeyY) {
        trials.flip(&mut city.game);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t_picks_each_trial_in_turn_and_y_flips_it_and_the_readout_names_those_away() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut trials = Trials::default();
        assert!(trials.text(&game).is_none());
        trials.flip(&mut game);
        assert!(Trial::ALL.iter().all(|&t| game.trial(t) == t.default_on(game.defaults())));
        trials.next();
        assert_eq!(trials.at, Some(0));
        let first = Trial::ALL[0];
        trials.flip(&mut game);
        assert!(game.trial(first) != first.default_on(game.defaults()));
        let t = trials.text(&game).expect("a trial is away");
        assert!(t.contains(&format!("trial picked: {} on", first.name())) && t.contains("away from the game's defaults"), "{t}");
        let let_in = Trial::ALL.iter().position(|&t| t == Trial::LetIn).expect("let in");
        while trials.at != Some(let_in) {
            trials.next();
        }
        trials.flip(&mut game);
        assert!(!game.trial(Trial::LetIn));
        assert!(trials.text(&game).is_some_and(|t| t.contains("let in off")));
        for _ in 0..Trial::ALL.len() {
            trials.next();
        }
        assert_eq!(trials.at, Some(let_in));
    }
}
