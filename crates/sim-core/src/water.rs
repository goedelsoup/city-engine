//! How a water main's breaks grow with its age (macro): Shamir and Howard's exponential
//! break-rate model, λ(t) = λ(t0)·e^{a·(t−t0)}, its rate a kilometre a year, its age in years
//! from when the main was laid.

/// A main's break rate as it ages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreakRate {
    /// Breaks a kilometre a year when the main is laid, λ(t0).
    pub initial: f64,
    /// How fast the rate grows, a year.
    pub a: f64,
}

impl BreakRate {
    /// Breaks a kilometre a year at `age` years.
    pub fn at(&self, age: f64) -> f64 {
        self.initial * (self.a * age).exp()
    }

    /// Breaks a kilometre expected from `from` years of age to `to`: the rate's integral.
    pub fn between(&self, from: f64, to: f64) -> f64 {
        if self.a == 0.0 {
            return self.initial * (to - from);
        }
        self.initial / self.a * ((self.a * to).exp() - (self.a * from).exp())
    }

    /// The age at which the rate reaches `rate`, none if it never does.
    pub fn age_at(&self, rate: f64) -> Option<f64> {
        let age = (rate / self.initial).ln() / self.a;
        (age.is_finite() && age >= 0.0).then_some(age)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rate_grows_by_e_to_the_a_each_year_and_its_integral_sums_it() {
        let r = BreakRate { initial: 0.02, a: 0.1 };
        assert!((r.at(10.0) / r.at(0.0) - 1f64.exp()).abs() < 1e-12);
        // The integral over a year lies between the rates at its two ends.
        let y = r.between(20.0, 21.0);
        assert!(r.at(20.0) < y && y < r.at(21.0), "{y}");
        let sum: f64 = (0..60).map(|t| r.between(t as f64, t as f64 + 1.0)).sum();
        assert!((sum - r.between(0.0, 60.0)).abs() < 1e-12);
        assert!((r.age_at(0.04).unwrap() - 2f64.ln() / 0.1).abs() < 1e-12);
        assert_eq!(r.age_at(0.01), None);
        let flat = BreakRate { initial: 0.02, a: 0.0 };
        assert!((flat.between(0.0, 10.0) - 0.2).abs() < 1e-12);
    }
}
