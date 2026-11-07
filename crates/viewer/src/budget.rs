//! The budget readout: `M` lists what the city spends and takes in a year, each line in its own
//! price year's dollars, and the totals within each price year, from [`Game::budget`] and
//! [`by_price_year`]. It sums nothing across price years, as the engine holds no price index.
//! The span spending is averaged over is a drawing choice. It is worked out again whenever the
//! city's dwellings change, as a round of development changes them.

use bevy::prelude::*;
use game::{by_price_year, BudgetDefaults, BudgetLine, Game, Side};

use crate::City;

/// Years the budget's spending on streets and mains is averaged over.
pub const HORIZON: f64 = 100.0;

#[derive(Resource)]
pub struct Budget {
    defaults: BudgetDefaults,
    pub lines: Vec<BudgetLine>,
    /// The city's dwellings when the lines were worked out.
    dwellings: f64,
    pub on: bool,
}

fn dwellings(game: &Game) -> f64 {
    game.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum()
}

impl Budget {
    /// The readout over `game`'s city, its prices read under `root`.
    pub fn load(root: &std::path::Path, game: &Game) -> Result<Self, String> {
        let defaults = BudgetDefaults::load(root)?;
        let lines = game.budget(&defaults, HORIZON);
        Ok(Budget { defaults, lines, dwellings: dwellings(game), on: false })
    }

    /// Works the lines out again if `game`'s dwellings have changed since.
    fn refresh(&mut self, game: &Game) {
        let now = dwellings(game);
        if now != self.dwellings {
            self.lines = game.budget(&self.defaults, HORIZON);
            self.dwellings = now;
        }
    }

    /// The readout's text: a line for each of the budget's, then the totals by price year.
    pub fn text(&self) -> String {
        let mut s = format!("\nbudget, thousands of dollars a year, spending over {HORIZON:.0} years; no sum across price years");
        for l in &self.lines {
            let side = match l.side {
                Side::Spends => "spends",
                Side::Takes => "takes",
            };
            s.push_str(&format!("\n  {} {side} {:.1} in {} dollars", l.label, l.a_year / 1e3, l.year));
        }
        for (y, spends, takes) in by_price_year(&self.lines) {
            s.push_str(&format!("\n  {y}: spends {:.1}, takes {:.1}", spends / 1e3, takes / 1e3));
        }
        s
    }
}

pub struct BudgetPlugin;

impl Plugin for BudgetPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, toggle.before(crate::hud));
    }
}

/// `M` toggles the readout, which follows the city while it is on.
fn toggle(input: Res<ButtonInput<KeyCode>>, city: Res<City>, mut budget: ResMut<Budget>) {
    if input.just_pressed(KeyCode::KeyM) {
        budget.on = !budget.on;
    }
    if budget.on {
        budget.refresh(&city.game);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_readout_follows_the_city_s_dwellings_and_names_each_price_year() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut budget = Budget::load(&root, &game).expect("budget");
        let text = budget.text();
        for y in ["1990", "2002", "2023", "2024", "2025"] {
            assert!(text.contains(&format!("in {y} dollars")), "{text}");
        }
        let tax = budget.lines[3].a_year;
        budget.refresh(&game);
        assert_eq!(budget.lines[3].a_year, tax);
        crate::price::Prices::load(&root, &game).expect("prices").develop(&mut game);
        budget.refresh(&game);
        assert!(budget.lines[3].a_year > tax);
    }
}
