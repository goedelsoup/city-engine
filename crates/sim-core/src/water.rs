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

    /// The years from now, in `0..years`, at which a main `age` years old now is replaced, each
    /// time its rate reaches `rate`, by one that wears as it did from new: none if the rate is
    /// never reached, and at once if it has been.
    pub fn replacements(&self, age: f64, rate: f64, years: f64) -> Vec<f64> {
        let Some(life) = self.age_at(rate).filter(|&l| l > 0.0) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut t = (life - age).max(0.0);
        while t < years {
            out.push(t);
            t += life;
        }
        out
    }

    /// Breaks a kilometre expected from `from` years from now to `to` in a main `age` years old
    /// now, replaced as [`replacements`](Self::replacements) gives.
    pub fn between_replaced(&self, age: f64, rate: f64, from: f64, to: f64) -> f64 {
        let mut sum = 0.0;
        let (mut start, mut laid): (f64, f64) = (0.0, -age);
        for r in self.replacements(age, rate, to).into_iter().chain([to]) {
            let (a, b) = (start.max(from), r.min(to));
            if b > a {
                sum += self.between(a - laid, b - laid);
            }
            (start, laid) = (r, r);
        }
        sum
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

    #[test]
    fn a_main_is_replaced_each_time_its_rate_reaches_the_level_and_wears_again_from_new() {
        let r = BreakRate { initial: 0.02, a: 0.1 };
        let life = r.age_at(1.0).unwrap();
        let at = r.replacements(0.0, 1.0, 100.0);
        assert_eq!(at.len(), 2, "{at:?}");
        assert!(at.iter().enumerate().all(|(k, &t)| (t - (k + 1) as f64 * life).abs() < 1e-9));
        // Laid ten years ago, it is replaced ten years sooner; past the level, at once.
        assert!((r.replacements(10.0, 1.0, 100.0)[0] - (life - 10.0)).abs() < 1e-9);
        assert_eq!(r.replacements(life + 5.0, 1.0, 100.0)[0], 0.0);
        assert!(BreakRate { initial: 0.02, a: 0.0 }.replacements(0.0, 1.0, 100.0).is_empty());
        // Before the first replacement it breaks as unreplaced; each life after, as from new.
        assert!((r.between_replaced(0.0, 1.0, 0.0, life) - r.between(0.0, life)).abs() < 1e-12);
        let two = r.between_replaced(0.0, 1.0, 0.0, 2.0 * life);
        assert!((two - 2.0 * r.between(0.0, life)).abs() < 1e-9);
        let split = r.between_replaced(0.0, 1.0, 0.0, 30.0) + r.between_replaced(0.0, 1.0, 30.0, 100.0);
        assert!((split - r.between_replaced(0.0, 1.0, 0.0, 100.0)).abs() < 1e-9);
    }
}
