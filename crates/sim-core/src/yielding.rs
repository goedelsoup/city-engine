//! A movement that yields to another stream across its path (micro, meso and macro): a driver
//! takes a gap in the opposing stream no shorter than a critical gap, and drivers queued behind
//! one that went follow it at no less than a turn headway.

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
        let x = q * self.critical_gap;
        if x <= 1e-6 {
            return x * self.critical_gap / 2.0;
        }
        (x.exp() - x - 1.0) / q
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
}
