//! A movement that yields to another stream across its path (micro, meso and macro): a driver
//! takes a gap in the opposing stream no shorter than a critical gap, and drivers queued behind
//! one that went follow it at no less than a turn headway. A walker crossing where no signal
//! stops traffic yields too, taking a gap no shorter than the time it needs to cross.

/// The two headways of a yield.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GapAcceptance {
    /// The shortest gap in the opposing stream a driver takes, s; the same for every driver.
    pub critical_gap: f64,
    /// The least time between successive drivers going through the same gap, s.
    pub turn_headway: f64,
}

impl GapAcceptance {
    /// Vehicles a second one lane can send across an opposing stream of `q` vehicles a second
    /// arriving at random: Drew's q·e^(−q·T0) / (1 − e^(−q·H)), which tends to 1/H as q falls to
    /// none.
    pub fn capacity(&self, q: f64) -> f64 {
        let (t0, h) = (self.critical_gap, self.turn_headway);
        if q <= 1e-12 {
            return 1.0 / h;
        }
        q * (-q * t0).exp() / (1.0 - (-q * h).exp())
    }

    /// The mean seconds a driver with no one queued ahead of it waits for its gap in an opposing
    /// stream of `q` vehicles a second arriving at random: Adams' delay, (e^(q·T0) − q·T0 − 1)/q,
    /// which falls to none with the stream. The turn headway does not enter it.
    pub fn adams_delay(&self, q: f64) -> f64 {
        adams_delay(self.critical_gap, q)
    }
}

/// Adams' delay: the mean seconds one waits, with no one ahead, for a gap of `t0` seconds in a
/// stream of `q` a second arriving at random, (e^(q·T0) − q·T0 − 1)/q.
fn adams_delay(t0: f64, q: f64) -> f64 {
    let x = q * t0;
    if x <= 1e-6 {
        return x * t0 / 2.0;
    }
    (x.exp() - x - 1.0) / q
}

/// A walker's crossing where nothing stops traffic, as the HCM times it: the walker needs a
/// gap in the traffic as long as its walk across and a start-up time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PedestrianGap {
    /// The time a walker takes to start and to clear the far kerb, ts, s.
    pub start_up: f64,
}

impl PedestrianGap {
    /// The critical gap for a crossing `length` metres long walked at `speed`, tc = L/Sp + ts.
    pub fn critical_gap(&self, length: f64, speed: f64) -> f64 {
        length / speed + self.start_up
    }

    /// The mean seconds a walker arriving at random waits to cross, in traffic of `q` vehicles a
    /// second over every lane it crosses arriving at random: Adams' delay at the critical gap.
    pub fn wait(&self, length: f64, speed: f64, q: f64) -> f64 {
        adams_delay(self.critical_gap(length, speed), q)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAMBRO: GapAcceptance = GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 };

    #[test]
    fn with_no_opposing_stream_a_lane_sends_one_vehicle_every_turn_headway() {
        assert_eq!(FAMBRO.capacity(0.0), 1.0 / 2.5);
        assert!((FAMBRO.capacity(1e-6) - 1.0 / 2.5).abs() < 1e-5);
    }

    #[test]
    fn capacity_falls_as_the_opposing_stream_grows() {
        let per_hour = |q: f64| FAMBRO.capacity(q / 3600.0) * 3600.0;
        // 600 opposing vehicles an hour leave a lane about 830 an hour.
        assert!((per_hour(600.0) - 831.73).abs() < 0.01);
        assert!(per_hour(200.0) > per_hour(600.0) && per_hour(600.0) > per_hour(1000.0));
        assert!((per_hour(1800.0) - 265.90).abs() < 0.01);
    }

    #[test]
    fn a_lone_driver_waits_adams_delay_which_grows_with_the_opposing_stream() {
        // 600 opposing vehicles an hour hold a lone driver about 2.20 s.
        assert!((FAMBRO.adams_delay(600.0 / 3600.0) - 2.20).abs() < 0.005);
        assert_eq!(FAMBRO.adams_delay(0.0), 0.0);
        assert!((FAMBRO.adams_delay(1e-7) - 1e-7 * 4.5 * 4.5 / 2.0).abs() < 1e-12);
        assert!(FAMBRO.adams_delay(0.1) < FAMBRO.adams_delay(0.2) && FAMBRO.adams_delay(0.2) < FAMBRO.adams_delay(0.4));
    }

    #[test]
    fn a_walker_needs_a_gap_as_long_as_its_crossing_and_waits_steeply_longer_for_it() {
        let hcm = PedestrianGap { start_up: 3.0 };
        // NCHRP 562's two values: 24 ft and 48 ft at 4 ft/s.
        let ft = 0.3048;
        assert!((hcm.critical_gap(24.0 * ft, 4.0 * ft) - 9.0).abs() < 1e-12);
        assert!((hcm.critical_gap(48.0 * ft, 4.0 * ft) - 15.0).abs() < 1e-12);
        // Its wait is a driver's at the same gap, and doubling the crossing far more than doubles it.
        let q = 400.0 / 3600.0;
        let as_driver = GapAcceptance { critical_gap: 9.0, turn_headway: 2.5 }.adams_delay(q);
        assert!((hcm.wait(24.0 * ft, 4.0 * ft, q) - as_driver).abs() < 1e-12);
        assert!(hcm.wait(48.0 * ft, 4.0 * ft, q) > 2.0 * hcm.wait(24.0 * ft, 4.0 * ft, q));
        assert_eq!(hcm.wait(18.0, 1.07, 0.0), 0.0);
    }
}
