//! What carrying a debt costs: interest at a rate a year, compounded yearly and taken over any
//! span of years, on what is owed through the span. Nothing owed costs nothing.

/// The interest on `owed` dollars held for `years` at `rate` a year: `owed` times the growth
/// `(1 + rate)^years` less one, so that spans summing to a year compound to one year's interest
/// when the interest is added to what is owed; none if nothing is owed.
pub fn interest(owed: f64, rate: f64, years: f64) -> f64 {
    if owed <= 0.0 {
        return 0.0;
    }
    owed * ((1.0 + rate).powf(years) - 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_in_steps_compounds_to_a_year_s_interest_and_nothing_owed_costs_nothing() {
        assert!((interest(100.0, 0.04, 1.0) - 4.0).abs() < 1e-12);
        let mut owed = 100.0;
        for _ in 0..365 {
            owed += interest(owed, 0.04, 1.0 / 365.0);
        }
        assert!((owed - 104.0).abs() < 1e-9, "{owed}");
        assert_eq!(interest(0.0, 0.04, 1.0), 0.0);
        assert_eq!(interest(-50.0, 0.04, 1.0), 0.0);
    }
}
