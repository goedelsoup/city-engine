//! Internal trip capture (macro tier), as NCHRP 684's estimator takes it: of a mixed-use
//! development's peak-hour trips, how many run between its own uses and so never reach the
//! street. Each ordered pair of uses i → j can carry up to the share of i's exiting trips that
//! go to j, and up to the share of j's entering trips that come from i; the pair's internal
//! trips are the smaller of the two. In the PM peak both are scaled by how far apart the two
//! uses stand, for the pairs the method adjusts.
//!
//! Trips are counted in whatever unit the caller holds, person or vehicle; every step is linear
//! but the balancing, which takes the smaller of two like counts, so the shares come out the
//! same in either if one conversion applies to every use.

/// The six uses the method covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Use {
    Office,
    Retail,
    Restaurant,
    Residential,
    Cinema,
    Hotel,
}

impl Use {
    pub const ALL: [Use; 6] = [Use::Office, Use::Retail, Use::Restaurant, Use::Residential, Use::Cinema, Use::Hotel];

    /// The use's name as the method's rates are keyed by it.
    pub fn name(self) -> &'static str {
        match self {
            Use::Office => "office",
            Use::Retail => "retail",
            Use::Restaurant => "restaurant",
            Use::Residential => "residential",
            Use::Cinema => "cinema",
            Use::Hotel => "hotel",
        }
    }

    pub fn from_name(name: &str) -> Option<Use> {
        Use::ALL.into_iter().find(|u| u.name() == name)
    }

    fn i(self) -> usize {
        self as usize
    }
}

/// A peak's capture rates, as shares: `exit[i][j]` of use i's exiting trips that go to j, and
/// `enter[j][i]` of use j's entering trips that come from i. A pair the peak has no rate for
/// is zero.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CaptureRates {
    pub exit: [[f64; 6]; 6],
    pub enter: [[f64; 6]; 6],
}

impl CaptureRates {
    pub fn exit(&self, from: Use, to: Use) -> f64 {
        self.exit[from.i()][to.i()]
    }

    pub fn enter(&self, to: Use, from: Use) -> f64 {
        self.enter[to.i()][from.i()]
    }

    /// The rates with each use's exiting shares, and each use's entering shares, scaled down
    /// together wherever they sum past one, so that no use sends or receives more trips on
    /// site than it makes.
    pub fn capped(&self) -> Self {
        let scale = |m: &[[f64; 6]; 6]| {
            m.map(|row| {
                let s: f64 = row.iter().sum();
                if s > 1.0 {
                    row.map(|r| r / s)
                } else {
                    row
                }
            })
        };
        CaptureRates { exit: scale(&self.exit), enter: scale(&self.enter) }
    }
}

/// A straight line in walking distance d, m: intercept + slope·d.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub intercept: f64,
    /// Per metre.
    pub slope: f64,
}

impl Line {
    pub fn at(&self, d: f64) -> f64 {
        self.intercept + self.slope * d
    }
}

/// The PM proximity factor: how much of a pair's capture survives the walk between its uses.
/// Office or residential to retail or restaurant reads the lower of two lines, and any use to
/// residential one; each is held between `floor` and one. Every other pair keeps its whole
/// capture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Proximity {
    pub floor: f64,
    pub to_retail_restaurant: [Line; 2],
    pub to_residential: Line,
}

impl Proximity {
    /// The factor for trips from `from` to `to`, `d` metres apart.
    pub fn factor(&self, from: Use, to: Use, d: f64) -> f64 {
        let mut f = f64::INFINITY;
        if matches!(from, Use::Office | Use::Residential) && matches!(to, Use::Retail | Use::Restaurant) {
            f = f.min(self.to_retail_restaurant[0].at(d)).min(self.to_retail_restaurant[1].at(d));
        }
        if to == Use::Residential {
            f = f.min(self.to_residential.at(d));
        }
        if f.is_infinite() {
            1.0
        } else {
            f.clamp(self.floor, 1.0)
        }
    }
}

/// The method's screen: which developments it applies to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    /// The largest site, m².
    pub max_site_area: f64,
    /// The least floor space, m².
    pub min_floor_area: f64,
    /// The fewest of the six uses.
    pub min_uses: usize,
}

impl Screen {
    /// Why a development of `uses` of the six, on `site_area` m² with `floor_area` m² of floor
    /// space, falls outside the method; empty if it does not.
    pub fn refusals(&self, site_area: f64, floor_area: f64, uses: usize) -> Vec<String> {
        let mut r = Vec::new();
        if uses < self.min_uses {
            r.push(format!("{uses} of the six uses, fewer than {}", self.min_uses));
        }
        if floor_area < self.min_floor_area {
            r.push(format!("{floor_area:.0} m² of floor space, less than {:.0}", self.min_floor_area));
        }
        if site_area > self.max_site_area {
            r.push(format!("a site of {site_area:.0} m², more than {:.0}", self.max_site_area));
        }
        r
    }
}

/// A development's peak-hour trips, entering and exiting, by use.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UseTrips {
    pub enter: [f64; 6],
    pub exit: [f64; 6],
}

/// What the estimator gives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capture {
    /// `internal[i][j]`, the trips from use i to use j that stay on site.
    pub internal: [[f64; 6]; 6],
    /// Entering trips that come from off site, by use.
    pub external_enter: [f64; 6],
    /// Exiting trips that leave the site, by use.
    pub external_exit: [f64; 6],
}

impl Capture {
    /// The share of the development's trip ends that stay on site: each internal trip is an
    /// exit at one use and an entry at another.
    pub fn share(&self, trips: &UseTrips) -> f64 {
        let total: f64 = trips.enter.iter().chain(&trips.exit).sum();
        let internal: f64 = self.internal.iter().flatten().sum();
        if total > 0.0 {
            2.0 * internal / total
        } else {
            0.0
        }
    }
}

/// The PM proximity factor and the walk between two uses, m.
pub type Walk<'a> = (&'a Proximity, &'a dyn Fn(Use, Use) -> f64);

/// Balanced internal trips, I_ij = min(exit_i·r_exit(i→j)·f, enter_j·r_enter(j←i)·f), with f
/// the proximity factor at `distance(i, j)` m where `proximity` is given and one where it is not.
/// The rates are capped first (`CaptureRates::capped`), so no use's internal trips exceed its
/// own.
pub fn capture(rates: &CaptureRates, trips: &UseTrips, proximity: Option<Walk>) -> Capture {
    let r = rates.capped();
    let mut internal = [[0.0; 6]; 6];
    for i in Use::ALL {
        for j in Use::ALL.into_iter().filter(|&j| j != i) {
            let f = proximity.map_or(1.0, |(p, d)| p.factor(i, j, d(i, j)));
            internal[i.i()][j.i()] = (trips.exit[i.i()] * r.exit(i, j) * f).min(trips.enter[j.i()] * r.enter(j, i) * f);
        }
    }
    let external_exit = std::array::from_fn(|i| trips.exit[i] - internal[i].iter().sum::<f64>());
    let external_enter = std::array::from_fn(|j| trips.enter[j] - internal.iter().map(|row| row[j]).sum::<f64>());
    Capture { internal, external_enter, external_exit }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FT: f64 = 0.3048;

    #[test]
    fn a_pairs_internal_trips_are_the_fewer_of_what_one_sends_and_the_other_receives() {
        let mut r = CaptureRates::default();
        r.exit[Use::Office.i()][Use::Retail.i()] = 0.2;
        r.enter[Use::Retail.i()][Use::Office.i()] = 0.08;
        r.exit[Use::Retail.i()][Use::Office.i()] = 0.02;
        r.enter[Use::Office.i()][Use::Retail.i()] = 0.31;
        let mut t = UseTrips::default();
        (t.enter[Use::Office.i()], t.exit[Use::Office.i()]) = (20.0, 100.0);
        (t.enter[Use::Retail.i()], t.exit[Use::Retail.i()]) = (300.0, 300.0);
        let c = capture(&r, &t, None);
        // Office sends 20 and retail takes 24, so 20; retail sends 6 and office takes 6.2, so 6.
        assert!((c.internal[Use::Office.i()][Use::Retail.i()] - 20.0).abs() < 1e-12);
        assert!((c.internal[Use::Retail.i()][Use::Office.i()] - 6.0).abs() < 1e-12);
        assert!((c.external_exit[Use::Office.i()] - 80.0).abs() < 1e-12);
        assert!((c.external_enter[Use::Office.i()] - 14.0).abs() < 1e-12);
        assert!((c.share(&t) - 52.0 / 720.0).abs() < 1e-12);
    }

    #[test]
    fn a_uses_shares_past_one_are_scaled_down_together() {
        let mut r = CaptureRates::default();
        // NCHRP 684's PM rates to office sum to 124%.
        for (from, s) in [(Use::Cinema, 0.06), (Use::Residential, 0.57), (Use::Restaurant, 0.3), (Use::Retail, 0.31)] {
            r.enter[Use::Office.i()][from.i()] = s;
        }
        r.exit[Use::Retail.i()][Use::Office.i()] = 0.5;
        let c = r.capped();
        assert!((c.enter[Use::Office.i()].iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!((c.enter(Use::Office, Use::Residential) - 0.57 / 1.24).abs() < 1e-12);
        assert_eq!(c.exit, r.exit, "shares under one are kept");
    }

    #[test]
    fn the_walk_between_uses_scales_the_pairs_the_method_adjusts() {
        let p = Proximity {
            floor: 0.1,
            to_retail_restaurant: [Line { intercept: 1.06, slope: -0.0003 / FT }, Line { intercept: 1.52, slope: -0.0006 / FT }],
            to_residential: Line { intercept: 1.23, slope: -0.0003 / FT },
        };
        let at = |from, to, ft: f64| p.factor(from, to, ft * FT);
        assert_eq!(at(Use::Office, Use::Retail, 0.0), 1.0);
        assert!((at(Use::Office, Use::Retail, 1000.0) - 0.76).abs() < 1e-9, "the near line");
        assert!((at(Use::Residential, Use::Restaurant, 2000.0) - 0.32).abs() < 1e-9, "the far line");
        assert_eq!(at(Use::Office, Use::Retail, 3000.0), 0.1);
        assert!((at(Use::Retail, Use::Residential, 1000.0) - 0.93).abs() < 1e-9);
        assert_eq!(at(Use::Retail, Use::Office, 3000.0), 1.0, "a pair with no factor");
        assert_eq!(at(Use::Hotel, Use::Retail, 3000.0), 1.0, "only office and residential walk to retail");
    }

    #[test]
    fn the_screen_names_each_way_a_development_falls_outside_it() {
        let s = Screen { max_site_area: 300.0 * 4046.86, min_floor_area: 100_000.0 * FT * FT, min_uses: 3 };
        assert!(s.refusals(40.0 * 4046.86, 20_000.0, 3).is_empty());
        assert_eq!(s.refusals(400.0 * 4046.86, 5_000.0, 1).len(), 3);
    }
}
