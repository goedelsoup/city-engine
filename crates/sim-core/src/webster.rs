//! A fixed-time signal's cycle by Webster's rule (macro): C = (k·L + c)/(1 − Y), the cycle that
//! minimises delay at an isolated, undersaturated junction, for lost time L a cycle and the sum
//! Y of its phases' critical flow ratios, each a flow over its saturation flow. Times are s.

/// Webster's two coefficients: the lost-time multiplier k and the added constant c, s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Webster {
    pub lost_time_coefficient: f64,
    pub constant: f64,
}

impl Webster {
    /// The cycle for `lost` seconds lost a cycle and flow ratios summing to `y`; none if `y` is
    /// 1 or more, where the junction is saturated and the rule no longer applies.
    pub fn cycle(&self, lost: f64, y: f64) -> Option<f64> {
        (y < 1.0).then(|| (self.lost_time_coefficient * lost + self.constant) / (1.0 - y))
    }
}

/// The effective green of each phase when a `cycle` with `lost` seconds lost is shared in
/// proportion to the phases' critical flow ratios `ys`, each phase then as near saturation as
/// the others: (C − L)·yᵢ/Y.
pub fn split(cycle: f64, lost: f64, ys: &[f64]) -> Vec<f64> {
    let y: f64 = ys.iter().sum();
    ys.iter().map(|yi| (cycle - lost) * yi / y).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cycle_grows_steeply_as_the_junction_fills_and_the_split_fills_it() {
        let w = Webster { lost_time_coefficient: 1.5, constant: 5.0 };
        // The figures the corpus evaluates for 12 s of lost time.
        for (y, c) in [(0.65, 66.0), (0.75, 92.0), (0.85, 153.0), (0.95, 460.0)] {
            assert!((w.cycle(12.0, y).unwrap() - c).abs() < 1.0, "{y}");
        }
        assert_eq!(w.cycle(12.0, 1.0), None);
        let ys = [0.1, 0.3, 0.2];
        let c = w.cycle(12.0, 0.6).unwrap();
        let g = split(c, 12.0, &ys);
        assert!((g.iter().sum::<f64>() + 12.0 - c).abs() < 1e-9);
        // Each phase passes its flow at the same share of what its green can carry.
        let x: Vec<f64> = ys.iter().zip(&g).map(|(y, g)| y * c / g).collect();
        assert!(x.iter().all(|xi| (xi - x[0]).abs() < 1e-12));
    }
}
