//! What the city's budget spends on its streets beside Fort Worth's pay-as-you-go portion of its
//! property tax rate. First the PAYGo portion dedicated to street maintenance and other capital
//! needs and the most it could put on a lane-mile a year, read around civic-infrastructure's pack
//! (`street-paygo-rate`, `street-paygo-per-lane-mile`, `StreetRevenueDefaults`). Then, for the
//! starter city as founded, with the ring round the grid (`StarterCity::ring`) built at once and
//! its works not yet open, when each street they meet keeps one through lane fewer each way and
//! the ring is not laid, and with the ring open, the street improvements line in carried 2025
//! dollars as a share of the property tax levy and
//! as a rate per $100 of the taxable base beside Fort Worth's 0.0725 of 0.6725, what the portion
//! would raise on the city's base beside what the streets spend, and the spending a lane-mile
//! over the lanes the city has beside the ceiling; and for the ring, what building it charged the
//! ledger as capital, and how many years of the portion's take that is. Spending is averaged over
//! 100 years, as the viewer's is, and the lines are held as the ring leaves them.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example street-revenue-probe

use game::{carried, BudgetDefaults, Game, Ledger, LedgerDefaults, StreetBuildingDefaults, StreetRevenueDefaults};

const MILE: f64 = 1609.344;

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let budget = BudgetDefaults::load(&root)?;
    let b = StreetBuildingDefaults::load(&root)?;
    let d = LedgerDefaults::load(&root)?;
    let streets = StreetRevenueDefaults::load(&root)?;
    let r = &streets.rates;
    let pct = |v: f64| 100.0 * v;
    println!(
        "Fort Worth's fiscal 2025 rate, dollars per $100 of assessed value: {:.4}, of which the PAYGo portion for street maintenance and other capital needs is {:.4}, {:.1}% of the rate, read around civic-infrastructure's pack at {:?} from {}",
        pct(r.levy),
        pct(r.paygo),
        pct(r.paygo_share()),
        r.tier,
        r.node
    );
    println!(
        "  spread over the lane-miles the city maintained, the portion could put at most {:.1} thousand dollars a lane-mile a year on streets, and only if all of it went to them, the node's own inference",
        r.per_lane_mile / 1e3
    );
    println!(
        "the game levies the whole {:.4} and spends on its streets what HERS-ST's costs say their resurfacing and reconstruction take; thousands of {} dollars carried by CPI-U",
        pct(r.levy),
        streets.carry.to
    );
    let mut game = Game::load(&root)?;
    let report = |label: &str, game: &Game, lines: &[game::BudgetLine]| -> Result<(), String> {
        let y = streets.read(lines, game.lane_metres().iter().sum()).ok_or("the street line is not carried")?;
        let (spends, takes) = carried(lines, &streets.carry).ok_or("not carried")?;
        let lane_miles = y.lane_metres / MILE;
        println!("{label}:");
        println!(
            "  the city takes {:.1} a year, {:.1} of it the property tax levy, and spends {:.1}, {:.1} of it on street improvements",
            takes / 1e3,
            y.levy / 1e3,
            spends / 1e3,
            y.streets / 1e3
        );
        println!(
            "  street improvements are {:.1}% of the levy, {:.4} per $100 of the taxable base beside Fort Worth's PAYGo {:.4}; the portion would raise {:.1} a year on the city's base, {:.2} times what the streets spend",
            pct(y.share_of_levy()),
            pct(y.as_rate(r.levy)),
            pct(r.paygo),
            y.portion_raises(r.paygo_share()) / 1e3,
            y.portion_raises(r.paygo_share()) / y.streets
        );
        println!(
            "  over {lane_miles:.2} lane-miles ({:.1} lane-km) the streets spend {:.2} thousand a lane-mile a year beside the ceiling's {:.1}, {:.2} of it",
            y.lane_metres / 1e3,
            y.streets / 1e3 / lane_miles,
            r.per_lane_mile / 1e3,
            y.streets / lane_miles / r.per_lane_mile
        );
        Ok(())
    };
    let lines = game.budget(&budget, 100.0)?;
    report("as founded", &game, &lines)?;
    game.open_ledger(Ledger::new(lines, &b, &d));
    let ring = game.city().ring();
    game.build(&ring, &StreetBuildingDefaults { construction: 0.0, ..b })?;
    report("with the ring's works started, before they open", &game, &game.budget(&budget, 100.0)?)?;
    game.set_speed(1.0);
    while !game.works().is_empty() {
        game.frame(0.01);
    }
    game.set_ledger_lines(game.budget(&budget, 100.0)?);
    let l = game.ledger().ok_or("no ledger")?.clone();
    report("with the ring open", &game, l.lines())?;
    let y = streets.read(l.lines(), game.lane_metres().iter().sum()).ok_or("the street line is not carried")?;
    let capital: f64 = l
        .entries()
        .iter()
        .filter(|e| e.label == "building streets")
        .map(|e| streets.carry.carry(-e.amount, e.year).ok_or("a build is not carried"))
        .sum::<Result<f64, _>>()?;
    let portion = y.portion_raises(r.paygo_share());
    let left = portion - y.streets;
    let beyond = if left > 0.0 {
        format!("{:.1} years of what is left of it after the street line", capital / left)
    } else {
        format!("nothing of it is left after the street line, which it falls short of by {:.1} a year", -left / 1e3)
    };
    println!(
        "  building the ring charged {:.1} carried as capital, {:.1} years of the portion's take on the city's base, and {beyond}; the portion is for maintenance and other capital needs together, and the game puts no capital under it",
        capital / 1e3,
        capital / portion
    );
    Ok(())
}
