//! Why development elsewhere moves the trips at a block that did not grow. Each end of the
//! city's trips sends what its own land makes, and `game::city_trips` spreads them by the
//! game's gravity model (`game::settled`): every end draws on every other in proportion to
//! what that end sends, a block's trips to the other blocks weighed by the friction factor of
//! the drive between them, and no trip ends where it started. With no friction, in an hour
//! where end i sends r_i of the R all the ends send, end j would draw r_j times the sum, over
//! the other ends i, of r_i / (R - r_i), so what an end draws hangs on what every end sends,
//! and only what it sends is its own. The probe gives how far each end's weekday arrivals
//! stray from that sum, then, round by round as the viewer's `B` runs development, counts the
//! ends whose departures held and whose arrivals rose or fell, the most either moved, how far
//! the arrivals stray, and the heavy vehicles of the day.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example distribution-draw-probe -- [rounds]

use game::{
    city_trips, end_rates, heavy_trips, DevelopmentDefaults, FleetDefaults, Game, HeavyEnds, MacroDefaults, MicroDefaults,
    PavementDefaults, Place, StarterCity,
};

/// Each end's weekday departures and arrivals, trips a day, in the order of `ends`; the most
/// any end's arrivals stray from the closed form, as a share of them; and the day's heavy trips,
/// all of them and those that run from one gate to another, across the city.
fn day(city: &StarterCity, macro_: &MacroDefaults, heavy_ends: HeavyEnds) -> (Vec<f64>, Vec<f64>, f64, f64, f64) {
    let ends = city.ends();
    let (mut sent, mut drawn, mut formula, mut heavy) = (vec![0.0; ends.len()], vec![0.0; ends.len()], vec![0.0; ends.len()], 0.0);
    let mut across = 0.0;
    let gate = |l| ends.iter().any(|e| matches!(e.place, Place::Gate(_)) && (e.on.contains(&l) || e.off.contains(&l)));
    for h in 0..24 {
        let r = end_rates(city, macro_, h);
        let total: f64 = r.iter().sum();
        let trips = city_trips(city, macro_, h);
        for t in &trips {
            let j = ends.iter().position(|e| e.off.contains(&t.destination)).expect("a trip ends at an end");
            drawn[j] += t.rate * 3600.0;
        }
        for t in heavy_trips(city, macro_, heavy_ends, h, &trips) {
            heavy += t.rate * 3600.0;
            if gate(t.origin) && gate(t.destination) {
                across += t.rate * 3600.0;
            }
        }
        for j in 0..ends.len() {
            sent[j] += r[j] * 3600.0;
            let s: f64 = (0..ends.len()).filter(|&i| i != j && r[i] > 0.0).map(|i| r[i] / (total - r[i])).sum();
            formula[j] += r[j] * s * 3600.0;
        }
    }
    let stray = drawn.iter().zip(&formula).filter(|(d, _)| **d > 0.0).map(|(d, f)| ((d - f) / d).abs()).fold(0.0, f64::max);
    (sent, drawn, stray, heavy, across)
}

fn main() -> Result<(), String> {
    let rounds: usize = std::env::args().nth(1).map_or(Ok(12), |a| a.parse().map_err(|_| format!("not a count: {a}")))?;
    let root = pack::repo_root()?;
    let macro_ = MacroDefaults::load(&root)?;
    let fleet = FleetDefaults::load(&root, &MicroDefaults::load(&root)?)?;
    let d = DevelopmentDefaults::load(&root)?;
    let p = PavementDefaults::load(&root)?;
    let mut game = Game::load(&root)?;
    game.set_demand(game.city().demand.clone(), &macro_, Some(&fleet))?;
    let city = game.city().clone();
    let (sent0, drawn0, stray, heavy0, across0) = day(&city, &macro_, fleet.ends);
    println!("{} ends; each end's weekday arrivals stray from the closed form by at most {stray:.1e} of them", sent0.len());
    let draw = |s: &[f64], a: &[f64]| a.iter().sum::<f64>() / s.iter().sum::<f64>();
    println!(
        "as founded, the city's ends draw {:.6} of what they send, {heavy0:.2} heavy trips a day, {across0:.2} of them gate to gate",
        draw(&sent0, &drawn0)
    );
    // What the game routes: the day's vehicle trips, as split by mode if they are, and the
    // vehicles crossing links a day, light and heavy, whose weighted sum is the weekday ESALs.
    let load = |game: &Game| {
        let trips: f64 = (0..24).map(|h| game.trips_in(h).0.iter().map(|t| t.rate * 3600.0).sum::<f64>()).sum();
        let part = |car, heavy| game.esals_a_day(&PavementDefaults { esal_car: car, esal_heavy: heavy, ..p.clone() }).iter().sum::<f64>();
        (trips, part(1.0, 0.0), part(0.0, 1.0))
    };
    let mut loads = vec![load(&game)];
    let mut heavies = vec![heavy0];
    println!(
        "round  ends held  drawing more  drawing less  most fall  most rise  arrivals / departures   stray  heavy a day  gate to gate"
    );
    for round in 1..=rounds {
        let (demand, grown) = d.develop(game.city())?;
        if grown.is_empty() {
            println!("round {round}: new floor pays nowhere; nothing grew");
            break;
        }
        game.set_demand(demand, &macro_, Some(&fleet))?;
        let (sent, drawn, stray, heavy, across) = day(game.city(), &macro_, fleet.ends);
        let held: Vec<usize> = (0..sent.len()).filter(|&j| (sent[j] - sent0[j]).abs() <= 1e-9 * sent0[j].max(1.0)).collect();
        let change: Vec<f64> = held.iter().filter(|&&j| drawn0[j] > 0.0).map(|&j| drawn[j] / drawn0[j] - 1.0).collect();
        let more = change.iter().filter(|&&c| c > 1e-12).count();
        let less = change.iter().filter(|&&c| c < -1e-12).count();
        let fall = change.iter().copied().fold(0.0, f64::min);
        let rise = change.iter().copied().fold(0.0, f64::max);
        println!(
            "{round:>5}  {:>9}  {more:>12}  {less:>12}  {:>8.4}%  {:>8.4}%  {:>21.6}  {stray:>6.1e}  {heavy:>11.2}  {across:>12.2}",
            held.len(),
            fall * 100.0,
            rise * 100.0,
            draw(&sent, &drawn)
        );
        loads.push(load(&game));
        heavies.push(heavy);
    }
    println!("round  vehicle trips a day  car vehicle-links  heavy vehicle-links  links per heavy trip  weekday ESALs");
    for (round, ((trips, car, heavy), h)) in loads.iter().zip(&heavies).enumerate() {
        println!(
            "{round:>5}  {trips:>19.1}  {car:>17.1}  {heavy:>19.1}  {:>20.4}  {:>13.1}",
            heavy / h,
            car * p.esal_car + heavy * p.esal_heavy
        );
    }
    Ok(())
}
