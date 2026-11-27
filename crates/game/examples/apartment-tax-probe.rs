//! What the property tax would levy on a flat were it taxed on urban-land-markets' apartment
//! appraised value a square foot of gross floor, at candidate gross areas a flat, beside what it
//! levies today on the single-family net taxable value (`property-tax-base`). The engine applies
//! none of this: the corpus holds a Fort Worth flat's gross area open, and the probe measures
//! what each candidate would mean for the founded city before anyone chooses one. The apartment
//! line is in 2025 dollars and the single-family line in 2024's, so the single-family figures
//! are shown in their own year and, apart, carried to 2025 by the ledger's price index; neither
//! is summed with the other. From urban-land-markets' eb5da7a the pack also carries an
//! apartment's appraised value a flat, the roll over the survey's count of flats, which the probe
//! measures the same way, beside the gross area it implies at the floor line.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example apartment-tax-probe -- [gross m² a flat ...]

use game::{Game, PriceCarry, PropertyTaxDefaults};

/// The pack's line the probe measures; the game applies no apartment value.
const APARTMENT_LINE: &str = "Fort Worth apartment appraised value per square foot of gross floor, 2025 roll";
/// The pack's line a flat, from eb5da7a; the game applies it nowhere either.
const FLAT_LINE: &str = "Fort Worth apartment appraised value per flat, 2025 roll over ACS flats";
/// Gross areas a flat to price, m²: round figures, and the sibling node's 1,000 and 1,270 ft².
const DEFAULT_AREAS: [f64; 7] = [60.0, 80.0, 92.903, 100.0, 117.987, 120.0, 150.0];
const SQUARE_FEET_A_SQUARE_METRE: f64 = 10.7639;

fn main() -> Result<(), String> {
    let areas: Vec<f64> =
        std::env::args().skip(1).map(|a| a.parse::<f64>().map_err(|_| format!("not an area in m²: {a}"))).collect::<Result<_, _>>()?;
    let areas = if areas.is_empty() { DEFAULT_AREAS.to_vec() } else { areas };
    let root = pack::repo_root()?;
    let t = PropertyTaxDefaults::load(&root)?;
    let game = Game::load(&root)?;
    let carry = PriceCarry::load(&root)?;
    let ulm = pack::load(&root.join("packs/urban-land-markets.json")).map_err(|e| e.to_string())?;
    let (a_square_metre, year, node) = binding::floor_value_line(&ulm, APARTMENT_LINE, "apartment-tax-probe")?;
    let dwellings: f64 = game.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum();
    let base_carried = carry.carry(t.value, t.year).ok_or_else(|| format!("the price index prints no {} or {}", t.year, carry.to))?;
    let tax_carried = t.rate * base_carried;

    println!("the engine applies none of this; it measures the pack's apartment line against the base the game taxes a flat on");
    println!(
        "apartment appraised value: {:.2} {year} dollars a square foot of gross floor, {a_square_metre:.2} a square metre ({node})",
        a_square_metre / SQUARE_FEET_A_SQUARE_METRE
    );
    println!("rate {:.4} per 100 ({})", t.rate * 100.0, t.nodes[0]);
    println!(
        "today's base, the single-family net taxable value: {:.0} {} dollars a flat, tax {:.2} a year; {dwellings:.0} dwellings, {:.1} thousand {} dollars a year ({})",
        t.value,
        t.year,
        t.dwelling_year(),
        dwellings * t.dwelling_year() / 1e3,
        t.year,
        t.nodes[1]
    );
    println!(
        "  carried to {} by the ledger's price index: {base_carried:.0} a flat, tax {tax_carried:.2}, {:.1} thousand {} dollars a year",
        carry.to,
        dwellings * tax_carried / 1e3,
        carry.to
    );
    println!(
        "a flat of {:.1} m² ({:.0} ft²) of gross floor at the apartment value is worth today's base carried to {}",
        base_carried / a_square_metre,
        base_carried / a_square_metre * SQUARE_FEET_A_SQUARE_METRE,
        carry.to
    );
    let (a_flat, flat_year, flat_node) = binding::dwelling_value_line(&ulm, FLAT_LINE, "apartment-tax-probe")?;
    if flat_year != year {
        return Err(format!("the flat line is in {flat_year} dollars and the floor line in {year}'s; the probe sets them side by side"));
    }
    let flat_tax = t.rate * a_flat;
    println!("apartment appraised value a flat: {a_flat:.0} {flat_year} dollars ({flat_node})");
    println!(
        "  at the floor line it is {:.1} m² ({:.0} ft²) of gross floor; tax {flat_tax:.2} a flat, {:.1} thousand {flat_year} dollars a year, {:.4} of today's base carried",
        a_flat / a_square_metre,
        a_flat / a_square_metre * SQUARE_FEET_A_SQUARE_METRE,
        dwellings * flat_tax / 1e3,
        flat_tax / tax_carried
    );
    println!("gross m² a flat    ft²  value a flat, {year} dollars  tax a flat  city a year, thousands  over today's base carried");
    for a in &areas {
        let value = a * a_square_metre;
        let tax = t.rate * value;
        println!(
            "{a:>15.1}  {:>5.0}  {value:>25.0}  {tax:>10.2}  {:>22.1}  {:>25.4}",
            a * SQUARE_FEET_A_SQUARE_METRE,
            dwellings * tax / 1e3,
            tax / tax_carried
        );
    }
    Ok(())
}
