//! What vehicles emit as they drive (all tiers).

/// Non-exhaust PM2.5 from tyre, brake and road-surface wear, as at Tier 1 or Tier 2 of the
/// EMEP/EEA guidebook.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NonExhaustPm25 {
    /// A fixed rate per vehicle per distance driven, with no speed in it.
    Tier1 {
        /// Road-surface wear, kg per vehicle-metre.
        road: f64,
        /// Tyre and brake wear together, kg per vehicle-metre.
        tyre_and_brake: f64,
    },
    /// Tyre and brake wear corrected for a trip's mean speed; road-surface wear has no speed in
    /// it.
    Tier2 {
        /// Road-surface wear, kg per vehicle-metre.
        road: f64,
        tyre: SpeedCorrected,
        brake: SpeedCorrected,
    },
}

/// A wear factor scaled by a speed correction that falls linearly with mean speed and is held
/// flat at either end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedCorrected {
    /// kg per vehicle-metre, at a correction of 1.
    pub factor: f64,
    /// The correction's line: its value at standstill, and its change per m/s.
    pub intercept: f64,
    pub slope: f64,
    /// The correction it is held at for slow trips, and for fast ones.
    pub slow: f64,
    pub fast: f64,
}

impl SpeedCorrected {
    /// The correction at mean speed `v`, m/s: the line, held between its fast and slow values.
    /// The guidebook gives the line's breakpoints in round km/h; the line meets its flat values
    /// within a km/h of them, so the clamp stands in for the breakpoints.
    pub fn correction(&self, v: f64) -> f64 {
        (self.intercept + self.slope * v).clamp(self.fast, self.slow)
    }
}

impl NonExhaustPm25 {
    /// PM2.5 emitted over `vehicle_metres` of driving at a trip mean speed of `mean_speed`,
    /// m/s, kg. Tier 1 ignores the speed.
    pub fn emitted(&self, vehicle_metres: f64, mean_speed: f64) -> f64 {
        match self {
            NonExhaustPm25::Tier1 { road, tyre_and_brake } => (road + tyre_and_brake) * vehicle_metres,
            NonExhaustPm25::Tier2 { road, tyre, brake } => {
                let wear = |w: &SpeedCorrected| w.factor * w.correction(mean_speed);
                (road + wear(tyre) + wear(brake)) * vehicle_metres
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vehicle_kilometre_emits_the_sum_of_the_wear_factors() {
        let wear = NonExhaustPm25::Tier1 { road: 0.0041e-6, tyre_and_brake: 0.0093e-6 };
        assert!((wear.emitted(1000.0, 10.0) - 0.0134e-3).abs() < 1e-15);
        assert_eq!(wear.emitted(1000.0, 10.0), wear.emitted(1000.0, 30.0));
        assert_eq!(wear.emitted(0.0, 10.0), 0.0);
    }

    #[test]
    fn tier_2_wear_falls_with_mean_speed_between_its_flat_ends() {
        let tyre = SpeedCorrected { factor: 1e-9, intercept: 1.78, slope: -0.00974 * 3.6, slow: 1.39, fast: 0.902 };
        let kmh = |v: f64| v / 3.6;
        assert_eq!(tyre.correction(kmh(10.0)), 1.39);
        assert_eq!(tyre.correction(kmh(120.0)), 0.902);
        assert!((tyre.correction(kmh(60.0)) - (1.78 - 0.00974 * 60.0)).abs() < 1e-12);
        let pm = NonExhaustPm25::Tier2 { road: 1e-9, tyre, brake: SpeedCorrected { factor: 0.0, ..tyre } };
        assert!((pm.emitted(1000.0, kmh(10.0)) - 1000.0 * (1e-9 + 1.39e-9)).abs() < 1e-18);
        assert!(pm.emitted(1000.0, kmh(30.0)) > pm.emitted(1000.0, kmh(70.0)));
    }
}
