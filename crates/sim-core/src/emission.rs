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

/// One vehicle category's CNOSSOS-EU rolling noise, by octave band: L_WR = A_R + B_R·lg(v/v_ref),
/// dB re 10⁻¹² W, at the coefficients' reference conditions, with no correction for surface,
/// studded tyres, acceleration or air temperature.
#[derive(Debug, Clone, PartialEq)]
pub struct RollingNoise {
    pub bands: Vec<Band>,
    /// The reference speed the coefficients are given at, m/s.
    pub v_ref: f64,
}

/// An octave band's rolling-noise coefficients, dB, and its A-weighting correction, dB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    pub a: f64,
    pub b: f64,
    pub a_weighting: f64,
}

impl RollingNoise {
    /// Each band's rolling sound power level at speed `v`, m/s, which must be above 0.
    pub fn band_levels(&self, v: f64) -> Vec<f64> {
        let lg = (v / self.v_ref).log10();
        self.bands.iter().map(|b| b.a + b.b * lg).collect()
    }

    /// One vehicle's A-weighted rolling sound power level at speed `v`, m/s: the bands' levels,
    /// each with its A-weighting, summed as energy. The weighting is applied at the source, so
    /// this summarises the source and is not a level anyone hears.
    pub fn a_weighted(&self, v: f64) -> f64 {
        let energy: f64 = self.band_levels(v).iter().zip(&self.bands).map(|(l, b)| 10f64.powf((l + b.a_weighting) / 10.0)).sum();
        10.0 * energy.log10()
    }

    /// The A-weighted rolling sound power level per metre of a line of `per_metre` vehicles a
    /// metre, each at speed `v`, m/s, dB re 10⁻¹² W/m: their powers added as energy.
    pub fn per_metre(&self, v: f64, per_metre: f64) -> f64 {
        self.a_weighted(v) + 10.0 * per_metre.log10()
    }
}

/// Sound power levels, dB, each taken `weight` times, as of a level a metre over metres,
/// added as energy: dB of the same reference, or `None` if there are none.
pub fn energy_sum(levels: impl IntoIterator<Item = (f64, f64)>) -> Option<f64> {
    let energy: f64 = levels.into_iter().map(|(db, weight)| 10f64.powf(db / 10.0) * weight).sum();
    (energy > 0.0).then(|| 10.0 * energy.log10())
}

/// The A-weighted level, dB, at `d` metres, which must be above 0, from a straight road taken as
/// an endless line of incoherent sources whose sound power a metre is `per_metre`, dB re
/// 10⁻¹² W/m, on hard ground with nothing between: the power spreads over a half cylinder of
/// radius `d`, so the level is the power a metre less 10·lg(π·d). Air absorption, the ground's
/// own effect, screening and the façade's reflection are left out.
pub fn line_level(per_metre: f64, d: f64) -> f64 {
    per_metre - 10.0 * (std::f64::consts::PI * d).log10()
}

/// The day–evening–night level's periods and penalties: the hours of the day at which the day,
/// the evening and the night begin, and the dB added to the evening's and the night's hours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lden {
    pub day_from: usize,
    pub evening_from: usize,
    pub night_from: usize,
    pub evening_penalty: f64,
    pub night_penalty: f64,
}

impl Lden {
    /// The dB added to the hour beginning at `hour`, 0 to 23.
    pub fn penalty(&self, hour: usize) -> f64 {
        let within = |from: usize, to: usize| (hour + 24 - from) % 24 < (to + 24 - from) % 24;
        if within(self.evening_from, self.night_from) {
            self.evening_penalty
        } else if within(self.night_from, self.day_from) {
            self.night_penalty
        } else {
            0.0
        }
    }

    /// The day–evening–night level of 24 hourly levels, dB, the first beginning at midnight:
    /// each hour's energy with its period's penalty, averaged over the 24. An hour with no level,
    /// nothing having passed, adds no energy.
    pub fn level(&self, hourly: &[Option<f64>; 24]) -> Option<f64> {
        energy_sum(hourly.iter().enumerate().filter_map(|(h, l)| l.map(|l| (l + self.penalty(h), 1.0 / 24.0))))
    }
}

/// The share of incoming shortwave radiation an asphalt road surface reflects as it ages: its
/// reflectance when laid, and the reflectance it reaches after `aged_years`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AsphaltAlbedo {
    pub initial: f64,
    pub aged: f64,
    pub aged_years: f64,
}

impl AsphaltAlbedo {
    /// The surface's albedo `years` after it was laid: rising in a straight line from
    /// `initial` to `aged` over `aged_years`, then held at `aged`.
    pub fn at(&self, years: f64) -> f64 {
        self.initial + (self.aged - self.initial) * (years / self.aged_years).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Category 1's coefficients as urban-environment-health's pack gives them.
    fn category_1() -> RollingNoise {
        let a = [83.1, 89.2, 87.7, 93.1, 100.1, 96.7, 86.8, 76.2];
        let b = [30.0, 41.5, 38.9, 25.7, 32.5, 37.2, 39.0, 40.0];
        let w = [-26.2, -16.1, -8.6, -3.2, 0.0, 1.2, 1.0, -1.1];
        let bands = (0..8).map(|i| Band { a: a[i], b: b[i], a_weighting: w[i] }).collect();
        RollingNoise { bands, v_ref: 70.0 / 3.6 }
    }

    #[test]
    fn a_line_s_level_falls_3_db_a_doubling_of_distance_and_lden_weights_its_periods() {
        assert!((line_level(80.0, 10.0) - (80.0 - 10.0 * (std::f64::consts::PI * 10.0).log10())).abs() < 1e-12);
        assert!((line_level(80.0, 10.0) - line_level(80.0, 20.0) - 10.0 * 2f64.log10()).abs() < 1e-12);
        let periods = Lden { day_from: 7, evening_from: 19, night_from: 23, evening_penalty: 5.0, night_penalty: 10.0 };
        let penalties: Vec<f64> = (0..24).map(|h| periods.penalty(h)).collect();
        assert_eq!(penalties.iter().filter(|&&p| p == 0.0).count(), 12);
        assert_eq!(penalties.iter().filter(|&&p| p == 5.0).count(), 4);
        assert_eq!(penalties.iter().filter(|&&p| p == 10.0).count(), 8);
        assert_eq!((penalties[6], penalties[7], penalties[19], penalties[23]), (10.0, 0.0, 5.0, 10.0));
        let flat = periods.level(&[Some(60.0); 24]).unwrap();
        let expected = 10.0 * ((12.0 + 4.0 * 10f64.powf(0.5) + 8.0 * 10.0) / 24.0).log10() + 60.0;
        assert!((flat - expected).abs() < 1e-9, "{flat} against {expected}");
        assert_eq!(periods.level(&[None; 24]), None);
    }

    #[test]
    fn rolling_noise_is_a_r_at_the_reference_speed_and_falls_with_speed() {
        let n = category_1();
        let at_ref = n.band_levels(70.0 / 3.6);
        assert!(at_ref.iter().zip(&n.bands).all(|(l, b)| (l - b.a).abs() < 1e-12));
        assert!((n.a_weighted(70.0 / 3.6) - 102.580).abs() < 1e-3);
        assert!((n.a_weighted(50.0 / 3.6) - 97.635).abs() < 1e-3);
        assert!((n.per_metre(50.0 / 3.6, 0.01) - (97.635 - 20.0)).abs() < 1e-3);
        assert!((n.per_metre(50.0 / 3.6, 0.02) - n.per_metre(50.0 / 3.6, 0.01) - 10.0 * 2f64.log10()).abs() < 1e-12);
        assert!((energy_sum([(80.0, 1.0), (80.0, 1.0)]).unwrap() - 80.0 - 10.0 * 2f64.log10()).abs() < 1e-12);
        assert!((energy_sum([(70.0, 100.0)]).unwrap() - 90.0).abs() < 1e-12);
        assert_eq!(energy_sum([]), None);
    }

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

    #[test]
    fn asphalt_brightens_from_laid_to_aged_and_then_holds() {
        let a = AsphaltAlbedo { initial: 0.05, aged: 0.20, aged_years: 7.0 };
        assert_eq!(a.at(0.0), 0.05);
        assert!((a.at(3.5) - 0.125).abs() < 1e-12);
        assert_eq!(a.at(7.0), 0.20);
        assert_eq!(a.at(30.0), 0.20);
    }
}
