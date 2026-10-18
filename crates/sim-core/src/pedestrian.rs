//! Pedestrian speed–density relation (macro and meso tiers), and the macro capacity of a
//! level bottleneck derived from it.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeidmannParams {
    /// Free walking speed v_f, m/s.
    pub free_speed: f64,
    /// Shape constant γ, 1/m².
    pub gamma: f64,
    /// Jam density D_max, 1/m².
    pub jam_density: f64,
}

impl WeidmannParams {
    /// Mean walking speed at density `d` (persons/m²). Zero at and above jam density.
    pub fn speed(&self, d: f64) -> f64 {
        if d <= 0.0 {
            return self.free_speed;
        }
        if d >= self.jam_density {
            return 0.0;
        }
        self.free_speed * (1.0 - (-self.gamma * (1.0 / d - 1.0 / self.jam_density)).exp())
    }

    /// Specific flow L_s = v(D)·D, persons per metre per second.
    pub fn specific_flow(&self, d: f64) -> f64 {
        self.speed(d) * d
    }

    /// The peak of specific flow over (0, D_max): (flow, density, speed).
    pub fn peak(&self) -> (f64, f64, f64) {
        // Specific flow is unimodal on (0, D_max); golden-section search to 1e-10.
        let g = (5f64.sqrt() - 1.0) / 2.0;
        let (mut lo, mut hi) = (1e-9, self.jam_density);
        while hi - lo > 1e-10 {
            let m1 = hi - g * (hi - lo);
            let m2 = lo + g * (hi - lo);
            if self.specific_flow(m1) < self.specific_flow(m2) {
                lo = m1;
            } else {
                hi = m2;
            }
        }
        let d = 0.5 * (lo + hi);
        (self.specific_flow(d), d, self.speed(d))
    }
}

/// Macro capacity of a level bottleneck of clear `width` m, persons/s: the peak specific flow
/// of the speed–density relation times width. This is the engine's modelling choice for the
/// macro tier (the usual fundamental-diagram reading of capacity), not a corpus claim.
pub fn bottleneck_capacity(p: &WeidmannParams, width: f64) -> f64 {
    p.peak().0 * width
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: WeidmannParams = WeidmannParams { free_speed: 1.34, gamma: 1.913, jam_density: 5.4 };

    #[test]
    fn speed_falls_from_free_to_zero() {
        assert!((W.speed(1e-6) - 1.34).abs() < 1e-6);
        assert_eq!(W.speed(5.4), 0.0);
        assert!(W.speed(1.0) > W.speed(2.0));
    }

    #[test]
    fn capacity_is_linear_in_width() {
        let c1 = bottleneck_capacity(&W, 1.0);
        assert!((bottleneck_capacity(&W, 2.0) - 2.0 * c1).abs() < 1e-12);
    }
}
