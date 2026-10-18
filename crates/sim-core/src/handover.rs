//! Meso → micro handover at the lens cordon (docs/decisions.md §2).
//!
//! A boundary link's meso state (flow q, density k) becomes micro spawns: headways from q,
//! and a spawn speed that is the micro model's own equilibrium at spacing 1/k, so a car enters
//! steady traffic instead of a shock. Vehicles are conserved; identities are not.

use crate::idm::IdmParams;

/// Speed, m/s, for a car spawned into a lane at meso density `k` (vehicles per metre).
pub fn spawn_speed(idm: &IdmParams, k: f64) -> f64 {
    if k <= 0.0 {
        return idm.v0;
    }
    idm.equilibrium_speed(1.0 / k - idm.length)
}

/// Mean headway, s, between spawns for meso flow `q` (vehicles per second); `None` if q ≤ 0.
pub fn spawn_headway(q: f64) -> Option<f64> {
    (q > 0.0).then(|| 1.0 / q)
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: IdmParams = IdmParams { v0: 50.0 / 3.6, t: 0.6, a: 1.5, b: 3.0, delta: 4.0, s0: 1.0, s1: 0.0, length: 5.0 };

    #[test]
    fn empty_link_spawns_at_desired_speed() {
        assert_eq!(spawn_speed(&P, 0.0), P.v0);
    }

    #[test]
    fn jammed_link_spawns_at_rest() {
        // Spacing equal to length + s0: no room to move.
        assert_eq!(spawn_speed(&P, 1.0 / (P.length + P.s0)), 0.0);
    }

    #[test]
    fn spawn_speed_falls_with_density() {
        assert!(spawn_speed(&P, 0.02) > spawn_speed(&P, 0.08));
    }
}
