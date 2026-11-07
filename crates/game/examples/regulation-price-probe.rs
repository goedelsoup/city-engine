//! What a permit does to the price of a dwelling's floor where development would build, set
//! beside urban-land-markets' pack, whose effect says land-use regulation raises sale prices. The
//! probe runs development on the starter city to its end, as the viewer's `B` would round after
//! round, with no permit and under permits letting no block hold more than a number of dwellings,
//! each a trial the level does not set, from what the mixed block holds at the start, so it
//! cannot grow, up to more than development gives it. It prints the rounds run, the city's
//! dwellings, and the mixed block's price of a dwelling's floor against the mean of the other
//! blocks with dwellings; the engine's prices are only against the city's mean, so that ratio,
//! in which the mean cancels, is all it can show. The pack exports a sign and no magnitude, so
//! nothing is fitted to it. Output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example regulation-price-probe

use game::{DevelopmentDefaults, Permit, StarterCity};

const ROUNDS: usize = 100;
const MIXED: (usize, usize) = (2, 3);

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let d = DevelopmentDefaults::load(&root)?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let start = StarterCity::parse(&text)?;
    let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
    let e = ulm.effects.iter().find(|e| e.id == "regulation-raises-sale-price").ok_or("no regulation-raises-sale-price")?;
    println!("urban-land-markets' regulation effect on sale price: {:?}, tier {:?}", e.sign, e.tier);
    let held: f64 = start.demand.blocks.iter().filter(|b| (b.column, b.row) == MIXED).filter_map(|b| b.dwellings).sum();
    println!("the mixed block {MIXED:?} holds {held} dwellings at the start");
    println!("permit, dwellings  rounds  city dwellings  mixed block's dwellings  its price against the others");
    for permit in [Some(held), Some(140.0), Some(160.0), Some(200.0), None] {
        let mut city = start.clone();
        city.demand.permit = permit.map(|p| Permit { dwellings: Some(p), floor_area: None });
        let mut rounds = 0;
        while rounds < ROUNDS {
            let (demand, grown) = d.develop(&city)?;
            if grown.is_empty() {
                break;
            }
            city.demand = demand;
            rounds += 1;
        }
        let homes: f64 = city.demand.blocks.iter().filter_map(|b| b.dwellings).sum();
        let mixed: f64 = city.demand.blocks.iter().filter(|b| (b.column, b.row) == MIXED).filter_map(|b| b.dwellings).sum();
        let values = d.values(&city)?;
        let price = values.iter().find(|b| (b.column, b.row) == MIXED).and_then(|b| b.floor_price).ok_or("the mixed block has no price")?;
        let others: Vec<f64> = values.iter().filter(|b| (b.column, b.row) != MIXED).filter_map(|b| b.floor_price).collect();
        let against = price / (others.iter().sum::<f64>() / others.len() as f64);
        let label = permit.map_or("none".to_string(), |p| format!("{p:.0}"));
        println!("{label:>17}  {rounds:>6}  {homes:>14.0}  {mixed:>23.0}  {against:>28.4}");
    }
    Ok(())
}
