//! Turning a fixture's target and tolerance into an acceptance interval.
//!
//! Order: a stated band is the interval. Otherwise the target ± its tolerance, where an
//! absolute or relative tolerance also gets half the last stated digit (a target stated as
//! 7.8 cannot be held to better than ±0.05). A fixture with no tolerance takes one from
//! conformance/harness.toml, and the report names that rule.

use pack::defaults::ChoicesFile;
use pack::{Fixture, Tolerance};

pub struct Interval {
    pub lo: f64,
    pub hi: f64,
    /// How the interval was set, for the report.
    pub basis: String,
    /// The harness rule that set it, if any.
    pub rule: Option<String>,
}

impl Interval {
    pub fn holds(&self, x: f64) -> bool {
        // A hair of slack for values that land on a bound after unit conversion.
        let eps = 1e-9 * self.lo.abs().max(self.hi.abs()).max(1.0);
        x >= self.lo - eps && x <= self.hi + eps
    }
}

/// Half a unit in the last digit of a stated number: "7.8" → 0.05, "20" → 0.5.
/// None when the statement is not a numeral ("five").
pub fn half_last_digit(stated: &str) -> Option<f64> {
    let s = stated.trim();
    s.parse::<f64>().ok()?;
    let decimals = s.split_once('.').map_or(0, |(_, d)| d.len());
    Some(0.5 * 10f64.powi(-(decimals as i32)))
}

pub fn interval(f: &Fixture, rules: &ChoicesFile) -> Result<Interval, String> {
    let t = &f.target;
    if let Some([lo, hi]) = t.band {
        let node = &t.band_source.as_ref().unwrap_or(&t.source).node;
        return Ok(Interval { lo, hi, basis: format!("band stated in {node}"), rule: None });
    }
    let v = t.value.ok_or_else(|| format!("{}: target has neither a value nor a band", f.id))?;
    let half = t.stated.as_deref().and_then(half_last_digit);
    let around = |w: f64, basis: String, rule: Option<String>| Interval { lo: v - w, hi: v + w, basis, rule };
    match &f.tolerance {
        Some(Tolerance::StatedPrecision) => {
            let h = half.ok_or_else(|| format!("{}: stated-precision needs a numeral target", f.id))?;
            Ok(around(h, format!("±{h} (stated precision)"), None))
        }
        Some(Tolerance::Absolute { value, source }) => {
            let w = value + half.unwrap_or(0.0);
            Ok(around(w, format!("±{w:.3} (absolute {value}, {}, + stated precision)", source.node), None))
        }
        Some(Tolerance::Relative { value, source }) => {
            let w = value * v.abs() + half.unwrap_or(0.0);
            Ok(around(w, format!("±{w:.3} (relative {value}, {}, + stated precision)", source.node), None))
        }
        None => {
            let c = rules
                .for_fixture(&f.id)
                .ok_or_else(|| format!("{}: no tolerance in the pack and no rule in conformance/harness.toml", f.id))?;
            let x = c.as_f64().ok_or_else(|| format!("harness rule {} is not a number", c.id))?;
            let w = match c.kind.as_deref() {
                Some("relative") => x * v.abs(),
                Some("absolute") => x,
                k => return Err(format!("harness rule {}: kind must be relative or absolute, not {k:?}", c.id)),
            } + half.unwrap_or(0.0);
            Ok(around(w, format!("±{w:.3} ({} {x}, harness rule)", c.kind.as_deref().unwrap_or("")), Some(c.id.clone())))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_digit_follows_the_statement() {
        let close = |s: &str, x: f64| (half_last_digit(s).unwrap() - x).abs() < 1e-15;
        assert!(close("7.8", 0.05));
        assert!(close("1.225", 0.0005));
        assert!(close("20", 0.5));
        assert_eq!(half_last_digit("five"), None);
    }
}
