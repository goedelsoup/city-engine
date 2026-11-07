//! What one round of development does to the price of a dwelling's floor on the blocks near the
//! new building and on those further off, set beside urban-land-markets' pack, whose effect says
//! new buildings lower nearby rents. A round grows the blocks where new floor pays, as the
//! viewer's `B` does, and the probe prices every block with dwellings under the quantitative city
//! before and after. Each block's distance from the nearest grown block is the straight line
//! between their centres, the grid's spacing apart. The pack's effect compares listings within
//! 250 m of a new building with listings 250 to 600 m away, so the probe sets the blocks in the
//! same two bands and gives the near band's change against the far band's, each band's the mean
//! of its blocks', the grown blocks themselves, whose older dwellings stand beside the new, both
//! in the near band and apart. The engine's prices are only against the city's mean, so that
//! ratio, in which the mean cancels, is all it can show. Nothing is fitted to the pack's
//! magnitude. Output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example new-building-probe

use game::{DevelopmentDefaults, StarterCity};

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let d = DevelopmentDefaults::load(&root)?;
    let text = std::fs::read_to_string(root.join("starter-city.toml")).map_err(|e| e.to_string())?;
    let mut city = StarterCity::parse(&text)?;
    let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
    let e = ulm.effects.iter().find(|e| e.id == "new-building-lowers-nearby-rent").ok_or("no new-building-lowers-nearby-rent")?;
    let magnitude = e.magnitude.as_ref().map_or("none".to_string(), |m| format!("{} {:?}", m.value, m.unit));
    println!("urban-land-markets' new building effect on nearby rent: {:?}, magnitude {magnitude}", e.sign);
    let before = d.values(&city)?;
    let (demand, grown) = d.develop(&city)?;
    city.demand = demand;
    let after = d.values(&city)?;
    let built: Vec<(usize, usize)> = grown.iter().filter(|g| g.living).map(|g| (g.column, g.row)).collect();
    println!("blocks with new dwellings: {built:?}");
    let spacing = city.grid.block;
    let away = |c: usize, r: usize| {
        built
            .iter()
            .map(|&(bc, br)| spacing * ((c as f64 - bc as f64).powi(2) + (r as f64 - br as f64).powi(2)).sqrt())
            .fold(f64::INFINITY, f64::min)
    };
    println!("  block   metres  price before  after   change");
    let (mut on, mut near, mut far) = (Vec::new(), Vec::new(), Vec::new());
    for (a, b) in before.iter().zip(&after) {
        let (Some(x), Some(y)) = (a.floor_price, b.floor_price) else { continue };
        let m = away(a.column, a.row);
        println!("  ({}, {})  {m:>6.0}  {x:>12.4}  {y:>6.4}  {:>+6.2}%", a.column, a.row, 100.0 * (y / x - 1.0));
        if m == 0.0 {
            on.push(y / x);
        } else if m <= 250.0 {
            near.push(y / x);
        } else if m > 250.0 && m <= 600.0 {
            far.push(y / x);
        }
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    if near.is_empty() || far.is_empty() {
        println!("no blocks in one of the bands: near {}, far {}", near.len(), far.len());
    } else {
        let against = |v: &[f64]| 100.0 * (mean(v) / mean(&far) - 1.0);
        let with: Vec<f64> = on.iter().chain(&near).copied().collect();
        println!("within 250 m: {} blocks besides the grown; 250 to 600 m: {} blocks", near.len(), far.len());
        println!(
            "against 250 to 600 m: grown blocks {:+.3}%, other blocks within 250 m {:+.3}%, all within 250 m {:+.3}%",
            against(&on),
            against(&near),
            against(&with)
        );
    }
    Ok(())
}
