//! Health effects of activity (macro tier).

/// WHO HEAT's all-cause mortality benefit of one active mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveTravelBenefit {
    /// Relative risk of all-cause mortality at the reference volume.
    pub relative_risk: f64,
    /// The reference volume the relative risk is stated at, as a share of time.
    pub reference_volume: f64,
    /// The largest risk reduction the tool allows, as a fraction.
    pub cap: f64,
}

impl ActiveTravelBenefit {
    /// Risk reduction at `volume` (a share of time, like the reference): linear in volume from
    /// (1 − RR) at the reference, and capped.
    pub fn risk_reduction(&self, volume: f64) -> f64 {
        ((1.0 - self.relative_risk) * volume / self.reference_volume).min(self.cap)
    }
}

/// A relative risk that rises by a constant ratio for each 10 dB of an exposure above a
/// threshold, and is 1 at or below it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseRisk {
    /// The relative rise in risk per 10 dB above the threshold, as a fraction.
    pub per_10_db: f64,
    /// The level, dB, above which the risk rises.
    pub threshold: f64,
}

impl NoiseRisk {
    /// The relative risk at `level`, dB: (1 + per_10_db) to the power of a tenth of the dB above
    /// the threshold, or 1 at or below it.
    pub fn relative_risk(&self, level: f64) -> f64 {
        (1.0 + self.per_10_db).powf((level - self.threshold).max(0.0) / 10.0)
    }

    /// The relative risk over a population spread across `exposed`, each a number of people (or
    /// homes) with the level they are exposed to, dB, or none where nothing is heard: each
    /// level's [`relative_risk`](Self::relative_risk), 1 where none is heard, weighted by its
    /// number; with the number exposed above the threshold. None for no population.
    pub fn over(&self, exposed: &[(f64, Option<f64>)]) -> Option<(f64, f64)> {
        let all: f64 = exposed.iter().map(|&(n, _)| n).sum();
        let risk: f64 = exposed.iter().map(|&(n, level)| n * level.map_or(1.0, |db| self.relative_risk(db))).sum();
        let above: f64 = exposed.iter().filter(|(_, level)| level.is_some_and(|db| db > self.threshold)).map(|&(n, _)| n).sum();
        (all > 0.0).then(|| (risk / all, above))
    }
}

/// The share of residents highly annoyed by a noise, as a quadratic in its level over the range
/// the curve was fitted to, with the odds ratio per 10 dB the same review pooled: Guski 2017's
/// %HA = a + b·L + c·L² for road traffic noise Lden, and 3.033 per 10 dB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Annoyance {
    /// The curve's coefficients: %HA = a + b·L + c·L², in %, %/dB and %/dB².
    pub coefficients: [f64; 3],
    /// The levels the curve was fitted between, dB; a level outside is held to the nearer end,
    /// since a quadratic turns up again below its minimum.
    pub range: (f64, f64),
    /// The odds of being highly annoyed rise this many-fold per 10 dB.
    pub odds_per_10_db: f64,
}

impl Annoyance {
    /// The share of residents highly annoyed at `level`, dB, as a percentage, the curve read at
    /// the level held within the range.
    pub fn highly_annoyed(&self, level: f64) -> f64 {
        let [a, b, c] = self.coefficients;
        let l = level.clamp(self.range.0, self.range.1);
        a + b * l + c * l * l
    }

    /// The odds of being highly annoyed at `to` over those at `from`, dB, by the pooled slope:
    /// the ratio per 10 dB to the power of a tenth of the difference.
    pub fn odds_ratio(&self, from: f64, to: f64) -> f64 {
        self.odds_per_10_db.powf((to - from) / 10.0)
    }

    /// The share highly annoyed over a population spread across `exposed`, each a number of
    /// people (or homes) with the level they are exposed to, dB, or none where nothing is heard,
    /// as a percentage, and the number it comes to: each level's
    /// [`highly_annoyed`](Self::highly_annoyed) weighted by its number, none where nothing is
    /// heard. None for no population.
    pub fn over(&self, exposed: &[(f64, Option<f64>)]) -> Option<(f64, f64)> {
        let all: f64 = exposed.iter().map(|&(n, _)| n).sum();
        let annoyed: f64 = exposed.iter().map(|&(n, level)| n * level.map_or(0.0, |db| self.highly_annoyed(db)) / 100.0).sum();
        (all > 0.0).then(|| (100.0 * annoyed / all, annoyed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guski() -> Annoyance {
        Annoyance { coefficients: [78.9270, -3.1162, 0.0342], range: (40.0, 80.0), odds_per_10_db: 3.033 }
    }

    #[test]
    fn guski_s_curve_gives_ten_percent_at_53_3_db_and_holds_outside_its_range() {
        let a = guski();
        assert!((a.highly_annoyed(53.3) - 10.0).abs() < 0.05, "{}", a.highly_annoyed(53.3));
        assert!((a.highly_annoyed(65.0) - 20.87).abs() < 0.01);
        assert!(a.highly_annoyed(45.6) < 8.0 && a.highly_annoyed(45.6) > 7.9);
        assert_eq!(a.highly_annoyed(30.0), a.highly_annoyed(40.0));
        assert_eq!(a.highly_annoyed(90.0), a.highly_annoyed(80.0));
        assert!((a.odds_ratio(60.0, 70.0) - 3.033).abs() < 1e-12);
        assert!((a.odds_ratio(70.0, 60.0) - 1.0 / 3.033).abs() < 1e-12);
        assert_eq!(a.odds_ratio(66.0, 66.0), 1.0);
    }

    #[test]
    fn annoyance_over_a_population_weights_each_level_and_counts_none_where_nothing_is_heard() {
        let a = guski();
        let (share, count) = a.over(&[(100.0, Some(65.0)), (100.0, None), (200.0, Some(60.0))]).unwrap();
        let expected = (100.0 * a.highly_annoyed(65.0) + 200.0 * a.highly_annoyed(60.0)) / 100.0;
        assert!((count - expected).abs() < 1e-9 && (share - 100.0 * expected / 400.0).abs() < 1e-9);
        assert_eq!(a.over(&[]), None);
        assert_eq!(a.over(&[(0.0, Some(65.0))]), None);
    }

    #[test]
    fn walking_reaches_its_cap_near_460_minutes_a_week() {
        let week = 7.0 * 24.0 * 60.0;
        let walk = ActiveTravelBenefit { relative_risk: 0.89, reference_volume: 168.0 / week, cap: 0.30 };
        assert!((walk.risk_reduction(168.0 / week) - 0.11).abs() < 1e-12);
        assert!(walk.risk_reduction(450.0 / week) < 0.30);
        assert_eq!(walk.risk_reduction(460.0 / week), 0.30);
    }

    #[test]
    fn noise_risk_is_one_up_to_its_threshold_and_rises_by_its_ratio_each_10_db_above() {
        let ihd = NoiseRisk { per_10_db: 0.05, threshold: 54.0 };
        assert_eq!(ihd.relative_risk(40.0), 1.0);
        assert_eq!(ihd.relative_risk(54.0), 1.0);
        assert!((ihd.relative_risk(64.0) - 1.05).abs() < 1e-12);
        assert!((ihd.relative_risk(74.0) - 1.05 * 1.05).abs() < 1e-12);
    }

    #[test]
    fn risk_over_a_population_weights_each_level_by_its_number_and_unheard_homes_are_at_one() {
        let ihd = NoiseRisk { per_10_db: 0.05, threshold: 54.0 };
        let (risk, above) = ihd.over(&[(300.0, Some(64.0)), (100.0, Some(50.0)), (100.0, None)]).unwrap();
        assert!((risk - (300.0 * 1.05 + 200.0) / 500.0).abs() < 1e-12);
        assert_eq!(above, 300.0);
        assert_eq!(ihd.over(&[]), None);
        assert_eq!(ihd.over(&[(0.0, Some(70.0))]), None);
    }
}
