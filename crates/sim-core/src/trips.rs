//! Site trip generation (macro tier): a site's vehicle trip ends from its size, by the ITE
//! average-rate method.
//!
//! Site trip generation adjustments (macro tier): how far a site's vehicle trips sit from the
//! ITE estimate for its land use, given its setting. Each gives a ratio of like counts, adjusted
//! over ITE vehicle trips, so it applies to whatever ITE estimate the caller holds.
//!
//! Person trips (macro): a site's ITE vehicle trips as the person trips they carry, at a
//! baseline's occupancy and mode shares.
//!
//! When trips start (macro and meso): a day's trips spread over its hours by the share that
//! start in each.
//!
//! Where trips go (macro): an origin's trips spread over destinations in proportion to what
//! each attracts, and to how little the time to it deters them.

use crate::assign::Trips;
use crate::network::LinkId;

/// What a land use's trip rate counts a site's size in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intensity {
    Dwellings,
    /// Gross floor area, m².
    FloorArea,
    /// Gross leasable area, m². Kept apart from floor area, since a rate per one applied to the
    /// other is a wrong figure with no error.
    LeasableArea,
}

/// A land use's average trip rate: vehicle trip ends a weekday per unit of its intensity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TripRate {
    pub intensity: Intensity,
    pub daily: f64,
}

impl TripRate {
    /// The ITE average-rate method: T = r × X, a site's vehicle trip ends a weekday at `size`
    /// in `intensity`. A size counted in another intensity than the rate's is refused.
    pub fn trip_ends(&self, intensity: Intensity, size: f64) -> Result<f64, String> {
        if intensity != self.intensity {
            return Err(format!("a rate per {:?} cannot take a size in {intensity:?}", self.intensity));
        }
        Ok(self.daily * size)
    }
}

/// The trips a day that leave a site of `trip_ends` vehicle trip ends, when every trip runs
/// from one site to another: each trip makes one end at each, so a site's departures are half
/// its trip ends and its arrivals the other half.
pub fn departures(trip_ends: f64) -> f64 {
    trip_ends / 2.0
}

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

/// Person trips from ITE vehicle trips at `baseline`, NCHRP 758's Eq. 1:
/// PersonTrips_base = VehTrips_ITE × Occ_base / (1 − Transit_base − WalkBike_base).
pub fn person_trips(vehicle_trips: f64, baseline: ModeShares) -> f64 {
    vehicle_trips / baseline.vehicles_per_person()
}

/// NCHRP 758's person-trip conversion: ITE vehicle trips become person trips at the baseline
/// shares, and those become vehicle trips again at the infill site's. The ratio is infill over
/// ITE vehicle trips.
pub fn person_trip_conversion_ratio(baseline: ModeShares, infill: ModeShares) -> f64 {
    infill.vehicles_per_person() / baseline.vehicles_per_person()
}

/// The share of a day's trips that start in each hour, from midnight, as a fraction:
/// Trips(h) = DailyTrips × s(h), the NTS start-time distribution's s(p, h) / 100, or ITE's
/// vehicle time-of-day s(u, h) / 100 for a land use u. Shares are as published, so they may sum
/// to a little more or less than 1.
#[derive(Debug, Clone, PartialEq)]
pub struct StartTimeProfile {
    shares: [f64; 24],
}

impl StartTimeProfile {
    pub fn new(shares: [f64; 24]) -> Self {
        assert!(shares.iter().all(|&s| s >= 0.0), "a share is at least 0");
        assert!(shares.iter().any(|&s| s > 0.0), "some trips start in some hour");
        StartTimeProfile { shares }
    }

    /// The share starting in `hour` of the day.
    pub fn share(&self, hour: usize) -> f64 {
        self.shares[hour % 24]
    }

    /// Trips starting in `hour` of a day of `daily` trips.
    pub fn trips(&self, daily: f64, hour: usize) -> f64 {
        daily * self.share(hour)
    }

    /// Trips starting in the busiest hour of a day of `daily` trips.
    pub fn busiest(&self, daily: f64) -> f64 {
        daily * self.shares.iter().copied().fold(0.0, f64::max)
    }

    /// Trips starting in `hour` as a share of those starting in the busiest hour.
    pub fn of_peak(&self, hour: usize) -> f64 {
        self.share(hour) / self.shares.iter().copied().fold(0.0, f64::max)
    }
}

/// The hour of the day, from 0, at `seconds` past midnight.
pub fn hour_of_day(seconds: f64) -> usize {
    (seconds / 3600.0).floor().rem_euclid(24.0) as usize
}

/// Each origin's trips, `(link, vehicles a second)`, spread over the destinations `allowed`
/// from it in proportion to each destination's attraction: a singly constrained gravity model
/// with no deterrence, so a near destination draws no more than a far one. An origin with
/// nowhere allowed to go, or whose destinations attract nothing, sends nothing.
pub fn distribute(origins: &[(LinkId, f64)], destinations: &[(LinkId, f64)], allowed: impl Fn(LinkId, LinkId) -> bool) -> Vec<Trips> {
    let mut trips = Vec::new();
    for &(origin, rate) in origins {
        let to: Vec<(LinkId, f64)> = destinations.iter().copied().filter(|&(d, a)| a > 0.0 && allowed(origin, d)).collect();
        let total: f64 = to.iter().map(|d| d.1).sum();
        trips.extend(to.into_iter().map(|(destination, a)| Trips { origin, destination, rate: rate * a / total }));
    }
    trips
}

/// [`distribute`]'s trips with those between the pairs `apart` gives a time for, s, falling off
/// with it: from each origin, the trips to the destinations it times keep their share of the
/// origin's trips, and spread over them in proportion to each one's attraction times
/// `falloff`(time), e^(−ν time) for a semi-elasticity ν per second, say, or a
/// [`gamma_friction`]; the trips to the destinations it gives no time for are as [`distribute`]
/// gives them. With a `falloff` that is 1 at every time they are [`distribute`]'s.
pub fn distribute_near(
    origins: &[(LinkId, f64)],
    destinations: &[(LinkId, f64)],
    allowed: impl Fn(LinkId, LinkId) -> bool,
    apart: impl Fn(LinkId, LinkId) -> Option<f64>,
    falloff: impl Fn(f64) -> f64,
) -> Vec<Trips> {
    let mut trips = Vec::new();
    for &(origin, rate) in origins {
        let to: Vec<(LinkId, f64, Option<f64>)> =
            destinations.iter().filter(|&&(d, a)| a > 0.0 && allowed(origin, d)).map(|&(d, a)| (d, a, apart(origin, d))).collect();
        let total: f64 = to.iter().map(|d| d.1).sum();
        let timed: f64 = to.iter().filter(|d| d.2.is_some()).map(|d| d.1).sum();
        let near: f64 = to.iter().filter_map(|d| d.2.map(|t| d.1 * falloff(t))).sum();
        trips.extend(to.into_iter().map(|(destination, a, t)| {
            let share = match t {
                Some(t) if near > 0.0 => timed / total * a * falloff(t) / near,
                _ => a / total,
            };
            Trips { origin, destination, rate: rate * share }
        }));
    }
    trips
}

/// How far a balanced table came to its ends: the passes made, and the most any destination's
/// trips still missed its attraction by, as a share of it, after the last pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Balanced {
    pub passes: usize,
    pub misfit: f64,
}

/// `trips` balanced to both ends, biproportionally, as the Fratar method balances a gravity
/// model's table: each pass scales every destination's trips to its attraction in
/// `destinations`, then every origin's back to what it sent in `trips`, until no destination
/// misses its attraction by more than `tolerance` of it, or for `most` passes. Each origin
/// keeps what it sends; each destination draws, as near as the passes come, what it attracts,
/// so the table is a doubly constrained gravity model's. A pair `trips` holds no trips between
/// stays without any, so a destination that only one origin may reach, or that attracts more
/// than the others send it, is not balanced and its misfit says so. Destinations `trips` ends
/// none at are left out.
pub fn balance(trips: &[Trips], destinations: &[(LinkId, f64)], tolerance: f64, most: usize) -> (Vec<Trips>, Balanced) {
    use std::collections::HashMap;
    let mut sent: HashMap<LinkId, f64> = HashMap::new();
    for t in trips {
        *sent.entry(t.origin).or_default() += t.rate;
    }
    let mut attracts: HashMap<LinkId, f64> = HashMap::new();
    for &(d, a) in destinations {
        *attracts.entry(d).or_default() += a;
    }
    let mut out = trips.to_vec();
    let sums = |out: &[Trips], by: fn(&Trips) -> LinkId| {
        let mut m: HashMap<LinkId, f64> = HashMap::new();
        for t in out {
            *m.entry(by(t)).or_default() += t.rate;
        }
        m
    };
    let misfit = |out: &[Trips]| {
        sums(out, |t| t.destination)
            .iter()
            .filter_map(|(d, &n)| attracts.get(d).filter(|&&a| a > 0.0).map(|&a| ((n - a) / a).abs()))
            .fold(0.0, f64::max)
    };
    let mut passes = 0;
    while passes < most && misfit(&out) > tolerance {
        let drawn = sums(&out, |t| t.destination);
        for t in out.iter_mut() {
            let n = drawn[&t.destination];
            if n > 0.0 {
                t.rate *= attracts.get(&t.destination).copied().unwrap_or(n) / n;
            }
        }
        let now = sums(&out, |t| t.origin);
        for t in out.iter_mut() {
            let n = now[&t.origin];
            if n > 0.0 {
                t.rate *= sent[&t.origin] / n;
            }
        }
        passes += 1;
    }
    let misfit = misfit(&out);
    (out, Balanced { passes, misfit })
}

/// The gamma friction factor of a trip `t` apart, NCHRP Report 365's F = a × t^`b` × e^(`c` × t)
/// with `c` per the unit `t` is in, its scale a left out as it cancels when an origin's trips
/// are shared among its destinations. A unit of `t` other than the minutes the report reads
/// times in scales every factor by the same amount, and so shares them the same way.
pub fn gamma_friction(t: f64, b: f64, c: f64) -> f64 {
    t.powf(b) * (c * t).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn morning_peak() -> StartTimeProfile {
        let mut shares = [0.01; 24];
        shares[8] = 0.1;
        shares[17] = 0.08;
        StartTimeProfile::new(shares)
    }

    #[test]
    fn near_trips_keep_their_share_and_fall_off_with_time_between_them() {
        let (o, near, far, gate) = (LinkId(0), LinkId(1), LinkId(2), LinkId(3));
        let to = [(near, 1.0), (far, 1.0), (gate, 2.0)];
        let apart = |_, d| [(near, 0.0), (far, 600.0)].into_iter().find(|p| p.0 == d).map(|p| p.1);
        let nu = 0.001;
        let trips = distribute_near(&[(o, 4.0)], &to, |_, _| true, apart, |t| (-nu * t).exp());
        let rate = |d| trips.iter().find(|t| t.destination == d).unwrap().rate;
        // The gate keeps half of the origin's trips, and the two timed share the other half.
        assert!((rate(gate) - 2.0).abs() < 1e-12);
        assert!((rate(near) + rate(far) - 2.0).abs() < 1e-12);
        assert!((rate(far) / rate(near) - (-0.6f64).exp()).abs() < 1e-12);
        let flat = distribute_near(&[(o, 4.0)], &to, |_, _| true, apart, |_| 1.0);
        for (a, b) in flat.iter().zip(&distribute(&[(o, 4.0)], &to, |_, _| true)) {
            assert!(a.destination == b.destination && (a.rate - b.rate).abs() < 1e-12);
        }
    }

    #[test]
    fn gamma_friction_shares_trips_the_same_in_seconds_as_in_minutes() {
        let (o, near, far) = (LinkId(0), LinkId(1), LinkId(2));
        let to = [(near, 1.0), (far, 1.0)];
        let share = |unit: f64| {
            let apart = |_, d| [(near, 2.0 * unit), (far, 5.0 * unit)].into_iter().find(|p| p.0 == d).map(|p| p.1);
            let trips = distribute_near(&[(o, 1.0)], &to, |_, _| true, apart, |t| gamma_friction(t, -1.285, -0.094 / unit));
            trips.iter().find(|t| t.destination == near).unwrap().rate
        };
        let f = |t: f64| gamma_friction(t, -1.285, -0.094);
        assert!((share(1.0) - f(2.0) / (f(2.0) + f(5.0))).abs() < 1e-12);
        assert!((share(60.0) - share(1.0)).abs() < 1e-12);
    }

    #[test]
    fn an_hour_s_trips_are_its_share_of_the_day_s() {
        let p = morning_peak();
        assert!((p.trips(2000.0, 8) - 200.0).abs() < 1e-9);
        assert!((p.trips(2000.0, 3) - 20.0).abs() < 1e-9);
        assert_eq!(p.of_peak(8), 1.0);
        assert!((p.of_peak(17) - 0.8).abs() < 1e-12);
    }

    #[test]
    fn a_site_s_trip_ends_are_its_rate_times_its_size_and_half_of_them_leave() {
        let houses = TripRate { intensity: Intensity::Dwellings, daily: 9.43 };
        assert!((houses.trip_ends(Intensity::Dwellings, 100.0).unwrap() - 943.0).abs() < 1e-9);
        assert!(houses.trip_ends(Intensity::FloorArea, 100.0).is_err());
        assert_eq!(departures(943.0), 471.5);
        assert!((morning_peak().busiest(2000.0) - 200.0).abs() < 1e-9);
    }

    #[test]
    fn hours_count_from_midnight_and_wrap_at_a_day() {
        assert_eq!(hour_of_day(0.0), 0);
        assert_eq!(hour_of_day(8.5 * 3600.0), 8);
        assert_eq!(hour_of_day(25.0 * 3600.0), 1);
        assert_eq!(morning_peak().share(32), 0.1);
    }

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

    #[test]
    fn person_trips_are_vehicle_trips_at_the_baseline_s_occupancy_and_auto_share() {
        let base = ModeShares { occupancy: 1.03, transit: 0.0, walk_bike: 0.0 };
        assert!((person_trips(100.0, base) - 103.0).abs() < 1e-9);
        let mixed = ModeShares { occupancy: 1.2, transit: 0.15, walk_bike: 0.05 };
        assert!((person_trips(100.0, mixed) - 150.0).abs() < 1e-9);
    }

    #[test]
    fn an_origin_s_trips_go_where_they_are_drawn_and_all_of_them_go() {
        let (o, d) = ([(LinkId(0), 0.3), (LinkId(1), 0.1)], [(LinkId(2), 1.0), (LinkId(3), 3.0), (LinkId(0), 2.0)]);
        // Nobody goes back out where they came in.
        let trips = distribute(&o, &d, |a, b| a != b);
        let rate = |a: usize, b: usize| trips.iter().find(|t| t.origin == LinkId(a) && t.destination == LinkId(b)).map_or(0.0, |t| t.rate);
        assert!((rate(0, 2) - 0.075).abs() < 1e-12 && (rate(0, 3) - 0.225).abs() < 1e-12);
        assert_eq!(rate(0, 0), 0.0);
        assert!((rate(1, 0) - 0.1 / 3.0).abs() < 1e-12);
        let sent = |a: usize| trips.iter().filter(|t| t.origin == LinkId(a)).map(|t| t.rate).sum::<f64>();
        assert!((sent(0) - 0.3).abs() < 1e-12 && (sent(1) - 0.1).abs() < 1e-12);
        assert!(distribute(&o, &d, |_, _| false).is_empty());
    }

    #[test]
    fn a_balanced_table_keeps_what_each_origin_sends_and_draws_what_each_destination_attracts() {
        let o = [(LinkId(0), 3.0), (LinkId(1), 2.0), (LinkId(2), 1.0)];
        let d = [(LinkId(3), 3.0), (LinkId(4), 2.0), (LinkId(5), 1.0)];
        let apart = |o: LinkId, d: LinkId| Some(60.0 * (1.0 + (o.0 as f64 - (d.0 - 3) as f64).abs()));
        let seed = distribute_near(&o, &d, |_, _| true, apart, |t| (-0.02 * t).exp());
        let drawn = |t: &[Trips], l: usize| t.iter().filter(|t| t.destination == LinkId(l)).map(|t| t.rate).sum::<f64>();
        let sent = |t: &[Trips], l: usize| t.iter().filter(|t| t.origin == LinkId(l)).map(|t| t.rate).sum::<f64>();
        // Singly constrained, the near destinations draw off their attractions.
        assert!((drawn(&seed, 5) - 1.0).abs() > 0.05);
        let (b, how) = balance(&seed, &d, 1e-9, 1000);
        assert!(how.misfit <= 1e-9 && how.passes > 1, "{how:?}");
        for (l, r) in [(0, 3.0), (1, 2.0), (2, 1.0)] {
            assert!((sent(&b, l) - r).abs() < 1e-9);
        }
        for (l, a) in [(3, 3.0), (4, 2.0), (5, 1.0)] {
            assert!((drawn(&b, l) - a).abs() < 1e-8);
        }
        // A table already balanced takes no pass.
        assert_eq!(balance(&b, &d, 1e-6, 1000).1.passes, 0);
    }
}
