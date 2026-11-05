//! Ciccone and Hall's density production function (macro tier): each zone's output per unit of
//! area is its employment per unit of area raised to γ, q/a = (n/a)^γ, so output per worker over
//! a set of zones is (1/N) Σ n (n/a)^(γ−1), their density index. With γ above one the index rises
//! with how densely employment is packed and with how unequally it is spread across the zones.
//!
//! The index carries the unit of area to the power 1 − γ, so only its ratios between two layouts
//! read in one unit mean anything; the probe reports nothing else. The relation is the corpus's
//! for US counties; which zones the engine sums it over is the engine's choice.

/// A zone: its employment, workers, and its area, in any unit held throughout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Zone {
    pub employment: f64,
    pub area: f64,
}

/// The relation, by its elasticity of output per unit of area to employment per unit of area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DensityProduction {
    pub elasticity: f64,
}

impl DensityProduction {
    /// A zone's output, a (n/a)^γ; none for a zone with no employment.
    pub fn output(&self, z: Zone) -> f64 {
        if z.employment > 0.0 {
            z.area * (z.employment / z.area).powf(self.elasticity)
        } else {
            0.0
        }
    }

    /// Output per worker over `zones`, the density index; zero where none has employment.
    pub fn per_worker(&self, zones: &[Zone]) -> f64 {
        let n: f64 = zones.iter().map(|z| z.employment).sum();
        if n > 0.0 {
            zones.iter().map(|&z| self.output(z)).sum::<f64>() / n
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: DensityProduction = DensityProduction { elasticity: 1.036 };

    #[test]
    fn output_per_worker_rises_with_density_by_the_elasticity_less_one() {
        let at = |n: f64| P.per_worker(&[Zone { employment: n, area: 10.0 }]);
        assert!((at(200.0) / at(100.0) - 2f64.powf(0.036)).abs() < 1e-12);
        let flat = DensityProduction { elasticity: 1.0 };
        assert_eq!(flat.per_worker(&[Zone { employment: 5.0, area: 1.0 }, Zone { employment: 1.0, area: 9.0 }]), 1.0);
        assert_eq!(P.per_worker(&[Zone { employment: 0.0, area: 1.0 }]), 0.0);
    }

    #[test]
    fn packing_the_same_workers_more_unequally_raises_the_index_whatever_the_unit_of_area() {
        let even = [Zone { employment: 50.0, area: 1.0 }, Zone { employment: 50.0, area: 1.0 }];
        let packed = [Zone { employment: 100.0, area: 1.0 }, Zone { employment: 0.0, area: 1.0 }];
        let r = P.per_worker(&packed) / P.per_worker(&even);
        assert!((r - 2f64.powf(0.036)).abs() < 1e-12);
        let scale = |zs: [Zone; 2]| zs.map(|z| Zone { area: z.area * 4046.86, ..z });
        assert!((P.per_worker(&scale(packed)) / P.per_worker(&scale(even)) - r).abs() < 1e-12);
    }
}
