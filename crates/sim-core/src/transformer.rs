//! How a distribution transformer's insulation ages under load (macro): IEEE C57.91's thermal
//! model, held at a steady load, so each rise sits at its ultimate value and no time constant
//! enters, or run over a periodic day of hourly loads, each rise approaching its ultimate value
//! exponentially with the oil and winding time constants; the winding hottest-spot temperature
//! that gives, the aging acceleration factor F_AA = exp(B/(θ_H,ref + 273) − B/(θ_H + 273)) at
//! it, and over a day F_EQA, the mean of F_AA. Temperatures are °C, B kelvin, times seconds.

/// The rated rises and exponents that carry a load to a hottest-spot temperature.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thermal {
    /// Ambient temperature, θ_A.
    pub ambient: f64,
    /// Top-oil rise over ambient at rated load, Δθ_TO,R.
    pub top_oil_rise: f64,
    /// Hottest-spot rise over top oil at rated load, Δθ_H,R.
    pub hot_spot_rise: f64,
    /// The top-oil exponent, n.
    pub n: f64,
    /// The hottest-spot exponent, m.
    pub m: f64,
}

impl Thermal {
    /// The hottest-spot temperature at a steady load `k`, per unit of rating, for a unit whose
    /// load loss is `r` times its no-load loss: θ_A + Δθ_TO,R·[(K²R + 1)/(R + 1)]^n + Δθ_H,R·K^(2m).
    pub fn hot_spot(&self, k: f64, r: f64) -> f64 {
        self.ambient + self.top_oil_rise * ((k * k * r + 1.0) / (r + 1.0)).powf(self.n) + self.hot_spot_rise * k.powf(2.0 * self.m)
    }

    /// The ultimate top-oil rise at load `k` for loss ratio `r`, Δθ_TO,R·[(K²R + 1)/(R + 1)]^n.
    pub fn top_oil_ultimate(&self, k: f64, r: f64) -> f64 {
        self.top_oil_rise * ((k * k * r + 1.0) / (r + 1.0)).powf(self.n)
    }

    /// The ultimate hottest-spot rise over top oil at load `k`, Δθ_H,R·K^(2m).
    pub fn hot_spot_ultimate(&self, k: f64) -> f64 {
        self.hot_spot_rise * k.powf(2.0 * self.m)
    }

    /// The hottest-spot temperature through a periodic day of hourly loads `hours`, per unit of
    /// rating, for loss ratio `r`: each rise approaches its ultimate value exponentially, the
    /// top-oil rise over the oil time constant `tau_oil` and the hottest-spot rise over the
    /// winding time constant `tau_winding`, both seconds, the load held through each hour. The
    /// day is stepped every `step` seconds and iterated from the first hour's ultimate rises
    /// until it is periodic, and the temperature at the end of each step of the periodic day is
    /// returned, 86400 / `step` of them. With every hour at one load it is that load's
    /// [`hot_spot`](Self::hot_spot) throughout.
    pub fn day(&self, hours: &[f64; 24], r: f64, tau_oil: f64, tau_winding: f64, step: f64) -> Vec<f64> {
        assert!(tau_oil > 0.0 && tau_winding > 0.0 && step > 0.0, "time constants and the step are positive");
        let steps = (86_400.0 / step).round() as usize;
        assert!(steps >= 24 && steps % 24 == 0, "the step divides the hour");
        let (oil, winding) = ((-step / tau_oil).exp(), (-step / tau_winding).exp());
        let (mut to, mut hs) = (self.top_oil_ultimate(hours[0], r), self.hot_spot_ultimate(hours[0]));
        let mut out = vec![0.0; steps];
        for _day in 0..1000 {
            let start = to;
            for (i, slot) in out.iter_mut().enumerate() {
                let k = hours[i * 24 / steps];
                to = self.top_oil_ultimate(k, r) + (to - self.top_oil_ultimate(k, r)) * oil;
                hs = self.hot_spot_ultimate(k) + (hs - self.hot_spot_ultimate(k)) * winding;
                *slot = self.ambient + to + hs;
            }
            if (to - start).abs() < 1e-9 {
                break;
            }
        }
        out
    }
}

/// How fast insulation ages at a hottest-spot temperature, against its normal life.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aging {
    /// B, K.
    pub b: f64,
    /// The hottest-spot temperature at which insulation ages at its normal rate, θ_H,ref.
    pub reference: f64,
    /// Normal insulation life, s.
    pub life: f64,
}

impl Aging {
    /// F_AA at hottest-spot temperature `hot_spot`: normal lives consumed per normal life's
    /// time, 1 at the reference.
    pub fn factor(&self, hot_spot: f64) -> f64 {
        (self.b / (self.reference + 273.0) - self.b / (hot_spot + 273.0)).exp()
    }

    /// Seconds a steady `hot_spot` takes to consume one normal life.
    pub fn life_at(&self, hot_spot: f64) -> f64 {
        self.life / self.factor(hot_spot)
    }

    /// F_EQA over a day of hottest-spot temperatures at equal intervals: the mean of F_AA, the
    /// normal lives consumed per normal life's time by that day repeated.
    pub fn equivalent(&self, hot_spots: &[f64]) -> f64 {
        assert!(!hot_spots.is_empty(), "a day has some hours");
        hot_spots.iter().map(|&h| self.factor(h)).sum::<f64>() / hot_spots.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rated_load_at_the_reference_ambient_ages_at_the_normal_rate_and_less_load_ages_slower() {
        let t = Thermal { ambient: 30.0, top_oil_rise: 60.0, hot_spot_rise: 20.0, n: 0.8, m: 0.8 };
        let a = Aging { b: 15_000.0, reference: 110.0, life: 7500.0 * 86_400.0 };
        assert!((t.hot_spot(1.0, 3.0) - 110.0).abs() < 1e-12);
        assert!((a.factor(110.0) - 1.0).abs() < 1e-12);
        assert!((a.life_at(110.0) - a.life).abs() < 1e-6);
        // The factor the corpus evaluates: about 17 at 140 °C, doubling about every 7 °C near 110.
        assert!((a.factor(140.0) - 17.0).abs() < 0.5, "{}", a.factor(140.0));
        assert!((a.factor(117.0) / a.factor(110.0) - 2.0).abs() < 0.1);
        let (light, heavy) = (t.hot_spot(0.85, 3.0), t.hot_spot(1.2, 3.0));
        assert!(light < 110.0 && heavy > 110.0, "{light} {heavy}");
        assert!(a.life_at(light) > a.life && a.life_at(heavy) < a.life);
        // A unit with more load loss runs hotter above rated load and cooler below it.
        assert!(t.hot_spot(1.2, 3.5) > t.hot_spot(1.2, 2.7) && t.hot_spot(0.85, 3.5) < t.hot_spot(0.85, 2.7));
    }

    #[test]
    fn a_day_at_one_load_is_that_load_s_steady_hot_spot_and_a_peaked_day_ages_between_its_levels() {
        let t = Thermal { ambient: 30.0, top_oil_rise: 60.0, hot_spot_rise: 20.0, n: 0.8, m: 0.8 };
        let a = Aging { b: 15_000.0, reference: 110.0, life: 7500.0 * 86_400.0 };
        let (tau_oil, tau_w) = (250.0 * 60.0, 5.0 * 60.0);
        let flat = t.day(&[0.85; 24], 3.0, tau_oil, tau_w, 60.0);
        assert_eq!(flat.len(), 1440);
        assert!(flat.iter().all(|&h| (h - t.hot_spot(0.85, 3.0)).abs() < 1e-9), "{:?}", &flat[..3]);
        assert!((a.equivalent(&flat) - a.factor(t.hot_spot(0.85, 3.0))).abs() < 1e-9);
        // Four hours at rated load and twenty at 0.4: the oil never reaches either ultimate rise,
        // so the day peaks below 110 °C and troughs above the 0.4 steady state, and it ages
        // between the two steady rates, nearer the low one since F_AA is a mean over the hours.
        let mut hours = [0.4; 24];
        hours[17..21].copy_from_slice(&[1.0; 4]);
        let day = t.day(&hours, 3.0, tau_oil, tau_w, 60.0);
        let (lo, hi) = (day.iter().copied().fold(f64::INFINITY, f64::min), day.iter().copied().fold(f64::NEG_INFINITY, f64::max));
        assert!(hi < 110.0 && hi > t.hot_spot(0.85, 3.0), "{hi}");
        assert!(lo > t.hot_spot(0.4, 3.0) && lo < t.hot_spot(0.85, 3.0), "{lo}");
        let eq = a.equivalent(&day);
        assert!(eq > a.factor(t.hot_spot(0.4, 3.0)) && eq < 1.0, "{eq}");
        assert!(eq < (4.0 * 1.0 + 20.0 * a.factor(t.hot_spot(0.4, 3.0))) / 24.0, "{eq}: the oil lags the peak");
        // The periodic day is the same whichever hour it starts from.
        let mut rolled = [0.0; 24];
        for h in 0..24 {
            rolled[h] = hours[(h + 6) % 24];
        }
        let again = t.day(&rolled, 3.0, tau_oil, tau_w, 60.0);
        assert!((a.equivalent(&again) - eq).abs() < 1e-9);
        assert!((again[(21 - 6) * 60 - 1] - day[21 * 60 - 1]).abs() < 1e-6);
        // A longer oil time constant damps the day: a lower peak and a higher trough.
        let slow = t.day(&hours, 3.0, 332.0 * 60.0, tau_w, 60.0);
        let shi = slow.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(shi < hi && a.equivalent(&slow) < eq, "{shi} {}", a.equivalent(&slow));
    }
}
