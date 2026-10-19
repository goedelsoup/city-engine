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
}
