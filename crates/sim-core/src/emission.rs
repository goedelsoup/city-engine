//! What vehicles emit as they drive (all tiers).

/// Non-exhaust PM2.5 from tyre, brake and road-surface wear, at a fixed rate per vehicle per
/// distance driven, as at Tier 1 of the EMEP/EEA guidebook, which has no speed in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NonExhaustPm25 {
    /// Road-surface wear, kg per vehicle-metre.
    pub road: f64,
    /// Tyre and brake wear together, kg per vehicle-metre.
    pub tyre_and_brake: f64,
}

impl NonExhaustPm25 {
    /// PM2.5 emitted over `vehicle_metres` of driving, kg.
    pub fn emitted(&self, vehicle_metres: f64) -> f64 {
        (self.road + self.tyre_and_brake) * vehicle_metres
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vehicle_kilometre_emits_the_sum_of_the_wear_factors() {
        let wear = NonExhaustPm25 { road: 0.0041e-6, tyre_and_brake: 0.0093e-6 };
        assert!((wear.emitted(1000.0) - 0.0134e-3).abs() < 1e-15);
        assert_eq!(wear.emitted(0.0), 0.0);
    }
}
