//! How a distribution transformer's insulation ages under load (macro): IEEE C57.91's thermal
//! model held at a steady load, so each rise sits at its ultimate value and no time constant
//! enters, the winding hottest-spot temperature that gives, and the aging acceleration factor
//! F_AA = exp(B/(θ_H,ref + 273) − B/(θ_H + 273)) at it. Temperatures are °C, B kelvin.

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
}
