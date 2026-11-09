//! The budget readout: `M` lists what the city spends and takes in a year, each line in its own
//! price year's dollars, and the totals within each price year, from [`Game::budget`] and
//! [`by_price_year`]. It sums nothing across price years, as the engine holds no price index.
//! The span spending is averaged over is a drawing choice. It is worked out again whenever the
//! city's dwellings or workers change, as a round of development changes them, the tax following
//! the prices they set, its streets do, or the cordon's charge does. Under it the readout gives
//! the city's ledger ([`Ledger`]): each price year's balance since the game began, each line
//! booked as the game's time passes and the streets built charged as their works start, never
//! summed across price years either. The ledger books the lines as they are now, kept so on
//! every frame whether the readout is on or not.

use bevy::prelude::*;
use game::{by_price_year, BudgetDefaults, BudgetLine, Game, Ledger, LedgerDefaults, Side, StreetBuildingDefaults};

use crate::City;

/// Years the budget's spending on streets and mains is averaged over.
pub const HORIZON: f64 = 100.0;

#[derive(Resource)]
pub struct Budget {
    defaults: BudgetDefaults,
    pub lines: Vec<BudgetLine>,
    /// The city's dwellings, its workers, its links and the cordon's charge when the lines were
    /// worked out.
    held: (f64, f64, usize, f64),
    pub on: bool,
}

fn dwellings(game: &Game) -> f64 {
    game.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum()
}

fn charge(game: &Game) -> f64 {
    game.cordon().map_or(0.0, |c| c.charge)
}

/// What the lines are worked out again on a change of.
fn held(game: &Game) -> (f64, f64, usize, f64) {
    (dwellings(game), game.city().demand.workers, game.lens().meso().graph().link_count(), charge(game))
}

impl Budget {
    /// The readout over `game`'s city, its prices read under `root`, opening the city's ledger
    /// on its lines.
    pub fn load(root: &std::path::Path, game: &mut Game) -> Result<Self, String> {
        let defaults = BudgetDefaults::load(root)?;
        let lines = game.budget(&defaults, HORIZON)?;
        let (b, d) = (StreetBuildingDefaults::load(root)?, LedgerDefaults::load(root)?);
        game.open_ledger(Ledger::new(lines.clone(), &defaults.streets, &b, &d));
        Ok(Budget { defaults, lines, held: held(game), on: false })
    }

    /// Works the lines out again if `game`'s dwellings, workers, links or cordon charge have
    /// changed since, and has its ledger book them, keeping the last lines if they cannot be.
    fn refresh(&mut self, game: &mut Game) {
        let now = held(game);
        if now != self.held {
            if let Ok(lines) = game.budget(&self.defaults, HORIZON) {
                game.set_ledger_lines(lines.clone());
                self.lines = lines;
            }
            self.held = now;
        }
    }

    /// The readout's text: a line for each of the budget's, then the totals by price year, then
    /// `game`'s ledger, if it has one open.
    pub fn text(&self, game: &Game) -> String {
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
        if let Some(l) = game.ledger() {
            s.push_str(&format!("\nledger after {:.2} budget years, thousands of dollars", l.years()));
            for (y, balance) in l.accounts() {
                s.push_str(&format!("\n  {y}: {:+.1}", balance / 1e3));
            }
            if let Some(e) = l.entries().last() {
                s.push_str(&format!("\n  last: {} {:+.1} in {} dollars", e.label, e.amount / 1e3, e.year));
            }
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

/// `M` toggles the readout; the lines follow the city whether it is on or not, as the ledger
/// books them.
fn toggle(input: Res<ButtonInput<KeyCode>>, mut city: ResMut<City>, mut budget: ResMut<Budget>) {
    if input.just_pressed(KeyCode::KeyM) {
        budget.on = !budget.on;
    }
    budget.refresh(&mut city.game);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_readout_follows_the_city_s_dwellings_and_cordon_and_names_each_price_year() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut budget = Budget::load(&root, &mut game).expect("budget");
        let text = budget.text(&game);
        for y in ["1990", "2002", "2023", "2024", "2025"] {
            assert!(text.contains(&format!("in {y} dollars")), "{text}");
        }
        let tax = budget.lines[3].a_year;
        assert!(text.contains("ledger after 0.00 budget years"), "{text}");
        budget.refresh(&mut game);
        assert_eq!(budget.lines[3].a_year, tax);
        crate::price::Prices::load(&root, &game).expect("prices").develop(&mut game);
        budget.refresh(&mut game);
        assert!(budget.lines[3].a_year > tax);
        assert_eq!(game.ledger().expect("ledger").lines()[3].a_year, budget.lines[3].a_year, "the ledger books the lines as they are");
        assert_eq!(budget.lines[4].a_year, 0.0);
        crate::cordon::CordonControl::new(&game).step(&mut game);
        budget.refresh(&mut game);
        assert!(budget.lines[4].a_year > 0.0);
    }
}
