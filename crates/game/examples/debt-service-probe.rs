//! What the city's ledger pays on its debt beside Fort Worth's debt service rate. First the
//! levied rate's split into general operating and debt service and the City Charter's cap on the
//! whole, from civic-infrastructure's pack (its `general_operating`, `debt_service` and
//! `charter_cap` design points, `DebtServiceDefaults`). Then, for the starter city with the ring
//! round the grid (`StarterCity::ring`) built at once on an empty ledger that borrows
//! (`BorrowingDefaults`) and run until its works open (`Game::run_works`), each budget year's interest booked, principal paid down and debt
//! service in carried 2025 dollars, as a share of the property tax levy and as a rate per $100
//! of the taxable base beside Fort Worth's 0.1475 of 0.6725, with the rate the spending and the
//! service together would take beside the cap, until nothing is owed, at the game's 4% and at 0
//! and 8%, booked in steps of a hundredth of a budget year; and how long the ring would take to
//! pay down if the city serviced it at Fort Worth's share of its levy instead of with its whole
//! surplus. From civic-infrastructure's 6024615 the ad-valorem line also carries the city's general
//! obligation bond terms (`go_coupon_low`, `go_coupon_high`, `go_series_2025_coupon`, `go_term`):
//! the ledger is run at each coupon as well, and the level payment that would clear the ring in
//! the bonds' term is set beside Fort Worth's debt service. The coupons are nominal rates and the
//! ledger's debt is held in 2025 dollars, so they are comparators, not a reading of its rate.
//! The debt the city's rate services and the most Texas law lets it owe are read too, the day the
//! line carries them in a stock of money (`go_outstanding`, `debt_limit`), and set beside the
//! ring's debt and the game's limit of budget years' takings. Spending is averaged over 100
//! years, as the viewer's is, and the lines are held as the ring leaves them.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example debt-service-probe

use game::{
    carried, BorrowingDefaults, BudgetDefaults, DebtServiceDefaults, Game, Ledger, LedgerDefaults, StreetBuildingDefaults, TAX_LABELS,
};

const STEP: f64 = 0.01;

/// The design point `key` on the pack's ad-valorem line, its value and tier, required in `unit`.
fn bond_term(civic: &pack::Pack, key: &str, unit: pack::units::Unit) -> Result<(f64, pack::Tier), String> {
    let p = civic
        .revenues
        .iter()
        .filter(|r| r.component == pack::model::Component::AdValorem)
        .flat_map(|r| r.design_points.iter().flatten())
        .find(|p| p.key == key)
        .ok_or_else(|| format!("the pack's ad-valorem line carries no {key}"))?;
    if p.unit != pack::PointUnit::Quantity(unit) {
        return Err(format!("{key} is in {}, not {}", p.unit, unit.symbol()));
    }
    Ok((p.value, p.tier))
}

/// The budget years paying `a_year` on `owed` at `rate` a year, compounded yearly, takes to owe
/// nothing, or `None` if the payment never clears the interest.
fn years_to_pay(owed: f64, rate: f64, a_year: f64) -> Option<f64> {
    if rate == 0.0 {
        return Some(owed / a_year);
    }
    let fraction = 1.0 - rate * owed / a_year;
    (fraction > 0.0).then(|| -fraction.ln() / (1.0 + rate).ln())
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let budget = BudgetDefaults::load(&root)?;
    let b = StreetBuildingDefaults::load(&root)?;
    let d = LedgerDefaults::load(&root)?;
    let borrowing = BorrowingDefaults::load(&root)?;
    let debt = DebtServiceDefaults::load(&root)?;
    let r = &debt.rates;
    let step = STEP * 86400.0 / d.years_per_day;
    let pct = |v: f64| 100.0 * v;
    println!(
        "Fort Worth's fiscal 2025 rate, dollars per $100 of assessed value: {:.4}, split {:.4} general operating and {:.4} debt service, read around civic-infrastructure's pack at {:?} from {}; debt service is {:.1}% of the rate",
        pct(r.levy),
        pct(r.operating),
        pct(r.debt_service),
        r.tier,
        r.nodes[0],
        pct(r.debt_service_share())
    );
    println!("  the City Charter caps the whole rate at {:.2}, debt service included, from {}", pct(r.cap), r.nodes[1]);
    println!(
        "the game levies the whole {:.4} and repays what it owes with its whole surplus; thousands of {} dollars carried by CPI-U",
        pct(r.levy),
        debt.carry.to
    );
    let mut game = Game::load(&root)?;
    let mut l = Ledger::new(game.budget(&budget, 100.0)?, &b, &d);
    l.borrow(borrowing.clone());
    game.open_ledger(l);
    let ring = game.city().ring();
    game.build(&ring, &StreetBuildingDefaults { construction: 0.0, ..b })?;
    game.run_works();
    game.set_ledger_lines(game.budget(&budget, 100.0)?);
    let l = game.ledger().ok_or("no ledger")?.clone();
    let (spends, takes) = carried(l.lines(), &debt.carry).ok_or("not carried")?;
    let levy: f64 = l
        .lines()
        .iter()
        .filter(|x| TAX_LABELS.contains(&x.label))
        .map(|x| debt.carry.carry(x.a_year, x.year).ok_or("a tax line is not carried"))
        .sum::<Result<f64, _>>()?;
    let owed = l.owed().ok_or("owes nothing")?;
    println!(
        "ring built: owed {:.1}; a year carried the city takes {:.1}, {:.1} of it the property tax levy, and spends {:.1}, so {:.1} a year can go to the debt",
        owed / 1e3,
        takes / 1e3,
        levy / 1e3,
        spends / 1e3,
        (takes - spends) / 1e3
    );
    let civic = pack::load(&root.join("packs/civic-infrastructure.json")).map_err(|e| e.to_string())?;
    let percent = pack::units::Unit::PercentPerYear;
    let (low, low_tier) = bond_term(&civic, "go_coupon_low", percent)?;
    let (high, high_tier) = bond_term(&civic, "go_coupon_high", percent)?;
    let (series, series_tier) = bond_term(&civic, "go_series_2025_coupon", percent)?;
    let (term, term_tier) = bond_term(&civic, "go_term", pack::units::Unit::Year)?;
    println!(
        "Fort Worth's general obligation bonds, from the pack's ad-valorem line: coupons {low}% to {high}% ({low_tier:?}, {high_tier:?}), the 2025 series at {series}% ({series_tier:?}), a {term}-year term ({term_tier:?}); nominal rates, beside the ledger's {:.0}% on debt held in 2025 dollars",
        pct(borrowing.rate)
    );
    for (key, what) in [("go_outstanding", "general obligation bonds outstanding"), ("debt_limit", "debt limit")] {
        let stock = civic
            .revenues
            .iter()
            .filter(|r| r.component == pack::model::Component::AdValorem)
            .flat_map(|r| r.design_points.iter().flatten())
            .find(|p| p.key == key);
        match stock {
            Some(p) if matches!(p.unit, pack::PointUnit::Stock(_)) => println!(
                "  Fort Worth's {what}: {:.1} thousand {} ({:?}), {:.1} times the ring's {:.1}; the game's limit is {} budget years of takings",
                p.unit.to_si(p.value) / 1e3,
                p.unit,
                p.tier,
                p.unit.to_si(p.value) / owed,
                owed / 1e3,
                borrowing.limit
            ),
            Some(p) => return Err(format!("{key} is in {}, not a stock of money", p.unit)),
            None => println!("  the pack carries no {key}, Fort Worth's {what}"),
        }
    }
    let mut rates = vec![borrowing.rate, 0.0, 0.08];
    for c in [low, high, series] {
        let c = c / 100.0;
        if !rates.iter().any(|&r| (r - c).abs() < 1e-12) {
            rates.push(c);
        }
    }
    let mut whole_surplus = f64::NAN;
    for rate in rates {
        let mut a = l.clone();
        a.borrow(BorrowingDefaults { rate, ..borrowing.clone() });
        println!("at {:.0}% a year:", pct(rate));
        let (mut years, mut closes) = (0.0, 0);
        while a.owed().is_some_and(|o| o > 0.0) && years < 200.0 {
            a.accrue(step);
            years += STEP;
            if a.closes().len() > closes {
                closes = a.closes().len();
                let y = debt.read(&a).ok_or("a closed year reads nothing")?;
                println!(
                    "  budget year {}: interest {:.1}, paid down {:.1}, debt service {:.1}, {:.1}% of the levy, {:.4} per $100 beside Fort Worth's {:.4}; spending and service {:.4} per $100 beside the cap's {:.2}; owed {:.1}",
                    y.year,
                    y.interest / 1e3,
                    y.principal / 1e3,
                    y.service() / 1e3,
                    pct(y.share_of_levy()),
                    pct(y.as_rate(r.levy)),
                    pct(r.debt_service),
                    pct(y.covering_rate(r.levy)),
                    pct(r.cap),
                    a.owed().unwrap_or(f64::NAN) / 1e3
                );
            }
        }
        let (interest, principal) = (a.interest_paid(), a.principal_paid());
        println!(
            "  nothing owed after {years:.2} budget years: interest {:.1} and principal {:.1}, debt service {:.1} over them, {:.1}% of the levy a year, {:.4} per $100",
            interest / 1e3,
            principal / 1e3,
            (interest + principal) / 1e3,
            pct((interest + principal) / years / levy),
            pct((interest + principal) / years / levy * r.levy)
        );
        if rate == borrowing.rate {
            whole_surplus = years;
        }
    }
    let service = r.debt_service_share() * levy;
    let at_share = |rate: f64| years_to_pay(owed, rate, service).map_or("never".to_owned(), |y| format!("{y:.2}"));
    println!(
        "serviced at Fort Worth's share of the levy instead, {:.1} a year, the ring's {:.1} would take {} budget years at {:.0}% and {} at no interest, against {whole_surplus:.2} with the whole surplus; the engine holds no such schedule, so this is arithmetic beside the ledger, not a run of it",
        service / 1e3,
        owed / 1e3,
        at_share(borrowing.rate),
        pct(borrowing.rate),
        at_share(0.0)
    );
    for c in [low, high] {
        let c = c / 100.0;
        let a_year = owed * c / (1.0 - (1.0 + c).powf(-term));
        println!(
            "  the level payment clearing the ring's {:.1} in the bonds' {term} years at {:.0}% is {:.1} a year, {:.1}% of the levy beside Fort Worth's {:.1}%; arithmetic beside the ledger",
            owed / 1e3,
            pct(c),
            a_year / 1e3,
            pct(a_year / levy),
            pct(r.debt_service_share())
        );
    }
    Ok(())
}
