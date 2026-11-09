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

#[cfg(test)]
mod tests {
    use super::*;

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
