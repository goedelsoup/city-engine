//! The budget readout: `M` lists what the city spends and takes in a year, each line in its own
//! price year's dollars, and the totals within each price year, from [`Game::budget`] and
//! [`by_price_year`], then all of them carried into one year's dollars by the price index
//! gameplay default `ledger-price-index` names ([`carried`]), the carrying being the game's.
//! The span spending is averaged over is a drawing choice. It is worked out again whenever the
//! city's dwellings or workers change, as a round of development changes them, the tax following
//! the prices they set, its streets do, or the cordon's charge does. Under it the readout gives
//! the city's ledger ([`Ledger`]): each price year's balance since the game began, each line
//! booked as the game's time passes and the streets built charged as their works start, and the
//! accounts carried into one year's dollars the same way. The ledger books the lines as they are now, kept so on
//! every frame whether the readout is on or not. It borrows ([`BorrowingDefaults`]): the readout
//! gives what the city owes, the interest it has paid and the most it may owe after a build,
//! past which the street tool's build is refused, and the ledger's latest budget-year closes, carried
//! ([`closes`]), and, once a budget year has closed, what the ledger paid on its debt over the
//! latest one as a share of the property tax levy and as a rate per $100 of the taxable base,
//! beside Fort Worth's debt service rate and the City Charter's cap read around
//! civic-infrastructure's pack ([`DebtServiceDefaults`]), comparators and nothing in play. Under
//! the carried totals it gives what the budget spends on its streets as a share of the levy and as
//! a rate per $100 beside Fort Worth's PAYGo portion, what that portion would raise on the city's
//! base, and the spending a lane-mile beside the most the portion could put on one, read around
//! the same pack ([`StreetRevenueDefaults`]), comparators too. On a map the game saved, the ledger carries on
//! from what it had booked when it was saved.

use bevy::prelude::*;
use game::{
    by_price_year, carried, BorrowingDefaults, BudgetDefaults, BudgetLine, DebtServiceDefaults, Game, Ledger, LedgerDefaults, PriceCarry,
    Side, StreetBuildingDefaults, StreetRevenueDefaults,
};

use crate::City;

/// Years the budget's spending on streets and mains is averaged over.
pub const HORIZON: f64 = 100.0;

#[derive(Resource)]
pub struct Budget {
    defaults: BudgetDefaults,
    carry: PriceCarry,
    debt: DebtServiceDefaults,
    streets: StreetRevenueDefaults,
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
        let mut ledger = Ledger::new(lines.clone(), &b, &d);
        ledger.borrow(BorrowingDefaults::load(root)?);
        game.open_ledger(ledger);
        Ok(Budget {
            defaults,
            carry: PriceCarry::load(root)?,
            debt: DebtServiceDefaults::load(root)?,
            streets: StreetRevenueDefaults::load(root)?,
            lines,
            held: held(game),
            on: false,
        })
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
        let mut s = format!("\nbudget, thousands of dollars a year, spending over {HORIZON:.0} years");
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
        let (to, by) = (self.carry.to, &self.carry.series.label);
        let note = self.carry.note().map_or(String::new(), |n| format!("; {to}: {n}"));
        if let Some((spends, takes)) = carried(&self.lines, &self.carry) {
            s.push_str(&format!(
                "\n  all carried into {to} dollars by {by}, the game's choice, not the corpus's: spends {:.1}, takes {:.1}{note}",
                spends / 1e3,
                takes / 1e3
            ));
        }
        let r = &self.streets.rates;
        if let Some(y) = self.streets.read(&self.lines, game.lane_metres().iter().sum()) {
            let lane_miles = y.lane_metres / 1609.344;
            s.push_str(&format!(
                "\n  streets: {:.1} a year carried, {:.1}% of a levy of {:.1}, {:.4} per $100 of the taxable base beside Fort Worth's PAYGo portion {:.4} of {:.4}, read around the pack, which would raise {:.1} on the city's base; {:.2} a lane-mile over {:.1} lane-miles, beside at most {:.1} a lane-mile if all of the portion went to streets",
                y.streets / 1e3,
                100.0 * y.share_of_levy(),
                y.levy / 1e3,
                100.0 * y.as_rate(r.levy),
                100.0 * r.paygo,
                100.0 * r.levy,
                y.portion_raises(r.paygo_share()) / 1e3,
                y.streets / 1e3 / lane_miles,
                lane_miles,
                r.per_lane_mile / 1e3
            ));
        }
        if let Some(l) = game.ledger() {
            s.push_str(&format!("\nledger after {:.2} budget years, thousands of dollars", l.years()));
            for (y, balance) in l.accounts() {
                s.push_str(&format!("\n  {y}: {:+.1}", balance / 1e3));
            }
            if let Some(all) = l.carried(&self.carry) {
                s.push_str(&format!("\n  all carried into {} dollars: {:+.1}", self.carry.to, all / 1e3));
            }
            if let Some(closes) = closes(l, &self.carry) {
                s.push_str(&format!("\n  {closes}"));
            }
            if let (Some(owed), Some(limit), Some(b)) = (l.owed(), l.debt_limit(), l.borrowing()) {
                s.push_str(&format!(
                    "\n  owed {:.1}, at {}% a year, interest paid {:.1}; a build may leave it owing up to {:.1}, {} budget years of its takings, the game's limit",
                    owed / 1e3,
                    100.0 * b.rate,
                    l.interest_paid() / 1e3,
                    limit / 1e3,
                    b.limit
                ));
                let r = &self.debt.rates;
                match self.debt.read(l) {
                    Some(y) => s.push_str(&format!(
                        "\n  debt service in budget year {}: {:.1}, interest {:.1} and {:.1} paid down, {:.1}% of a levy of {:.1}; {:.4} per $100 of the taxable base beside Fort Worth's {:.4} of {:.4}, read around the pack; spending and service together would take {:.4} per $100, the Charter's cap {:.2}",
                        y.year,
                        y.service() / 1e3,
                        y.interest / 1e3,
                        y.principal / 1e3,
                        100.0 * y.share_of_levy(),
                        y.levy / 1e3,
                        100.0 * y.as_rate(r.levy),
                        100.0 * r.debt_service,
                        100.0 * r.levy,
                        100.0 * y.covering_rate(r.levy),
                        100.0 * r.cap
                    )),
                    None => s.push_str(&format!(
                        "\n  debt service: none read until a budget year closes; Fort Worth's rate is {:.4} of {:.4} per $100, read around the pack, the Charter's cap {:.2}",
                        100.0 * r.debt_service,
                        100.0 * r.levy,
                        100.0 * r.cap
                    )),
                }
            }
            if let Some(e) = l.entries().last() {
                s.push_str(&format!("\n  last: {} {:+.1} in {} dollars", e.label, e.amount / 1e3, e.year));
            }
        }
        s
    }
}

/// How many of the ledger's latest budget-year closes the readout gives; a drawing choice.
pub const CLOSES_SHOWN: usize = 8;

/// The readout's line for the ledger's latest [`CLOSES_SHOWN`] budget-year closes, each
/// carried by `c` into one year's dollars and summed, earliest first; `None` before a year has
/// closed or if a close's price year is not carried.
fn closes(l: &Ledger, c: &PriceCarry) -> Option<String> {
    let all = l.closes();
    let from = all.len().saturating_sub(CLOSES_SHOWN);
    let carried: Option<Vec<String>> = all[from..]
        .iter()
        .map(|close| close.iter().map(|&(y, v)| c.carry(v, y)).sum::<Option<f64>>().map(|v| format!("{:+.1}", v / 1e3)))
        .collect();
    let carried = carried.filter(|v| !v.is_empty())?;
    Some(format!("closed budget years {} to {}, carried into {} dollars: {}", from + 1, all.len(), c.to, carried.join(", ")))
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
        assert!(text.contains("all carried into 2025 dollars by BLS CPI-U") && text.contains("eleven months"), "{text}");
        assert!(text.contains("all carried into 2025 dollars: +0.0"), "{text}");
        assert!(text.contains("owed 0.0, at 4% a year, interest paid 0.0") && text.contains("5 budget years of its takings"), "{text}");
        assert!(
            text.contains("debt service: none read until a budget year closes; Fort Worth's rate is 0.1475 of 0.6725 per $100"),
            "{text}"
        );
        assert!(text.contains("the Charter's cap 1.90"), "{text}");
        assert!(
            text.contains("beside Fort Worth's PAYGo portion 0.0725 of 0.6725, read around the pack")
                && text.contains("beside at most 10.0 a lane-mile"),
            "{text}"
        );
        budget.refresh(&mut game);
        assert_eq!(budget.lines[3].a_year, tax);
        crate::price::Prices::load(&root, &mut game).expect("prices").develop(&mut game);
        budget.refresh(&mut game);
        assert!(budget.lines[3].a_year > tax);
        assert_eq!(game.ledger().expect("ledger").lines()[3].a_year, budget.lines[3].a_year, "the ledger books the lines as they are");
        assert_eq!(budget.lines[4].a_year, 0.0);
        crate::cordon::CordonControl::new(&game).step(&mut game);
        budget.refresh(&mut game);
        assert!(budget.lines[4].a_year > 0.0);
    }

    #[test]
    fn the_readout_gives_the_ledger_s_latest_closes_carried() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let budget = Budget::load(&root, &mut game).expect("budget");
        let mut l = game.ledger().expect("ledger").clone();
        assert_eq!(closes(&l, &budget.carry), None);
        let a_day = 86400.0 / LedgerDefaults::load(&root).expect("ledger").years_per_day;
        let mut each = Vec::new();
        for _ in 0..10 {
            l.accrue(a_day);
            each.push(format!("{:+.1}", l.carried(&budget.carry).expect("carried") / 1e3));
        }
        let line = closes(&l, &budget.carry).expect("ten years closed");
        assert_eq!(line, format!("closed budget years 3 to 10, carried into 2025 dollars: {}", each[2..].join(", ")));
    }
}
