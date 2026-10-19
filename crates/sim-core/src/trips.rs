//! Site trip generation adjustments (macro tier): how far a site's vehicle trips sit from the
//! ITE estimate for its land use, given its setting. Each gives a ratio of like counts, adjusted
//! over ITE vehicle trips, so it applies to whatever ITE estimate the caller holds.

/// A log-linear adjustment, as in Handy et al.'s smart-growth models: the ratio is
/// exp(b₀ + Σ bᵢ·xᵢ), each term a coefficient and its value at the site.
pub fn log_linear_ratio(intercept: f64, terms: &[(f64, f64)]) -> f64 {
    (intercept + terms.iter().map(|(b, x)| b * x).sum::<f64>()).exp()
}

/// How a site's person trips divide, as NCHRP 758's conversion takes them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModeShares {
    /// Persons per vehicle among auto trips.
    pub occupancy: f64,
    /// Transit share of person trips.
    pub transit: f64,
    /// Walk and bike share of person trips.
    pub walk_bike: f64,
}

impl ModeShares {
    /// Vehicle trips per person trip.
    fn vehicles_per_person(&self) -> f64 {
        (1.0 - self.transit - self.walk_bike) / self.occupancy
    }
}

/// NCHRP 758's person-trip conversion: ITE vehicle trips become person trips at the baseline
/// shares, and those become vehicle trips again at the infill site's. The ratio is infill over
/// ITE vehicle trips.
pub fn person_trip_conversion_ratio(baseline: ModeShares, infill: ModeShares) -> f64 {
    infill.vehicles_per_person() / baseline.vehicles_per_person()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handy_at_mean_sgf_reduces_to_the_intercept_and_use_terms() {
        assert!((log_linear_ratio(-0.491, &[]) - 0.612).abs() < 5e-4);
        assert!((log_linear_ratio(-0.491, &[(-0.529, 1.0), (-0.2, 0.0)]) - 0.3606).abs() < 5e-4);
    }

    #[test]
    fn nchrp_conversion_matches_the_worked_dc_office() {
        let base = ModeShares { occupancy: 1.03, transit: 0.0, walk_bike: 0.0 };
        let infill = ModeShares { occupancy: 1.17, transit: 0.356, walk_bike: 0.125 };
        assert!((person_trip_conversion_ratio(base, infill) - 0.4569).abs() < 5e-4);
    }
}
