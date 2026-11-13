//! Intelligent Driver Model (micro tier), and a single-lane ring to run it on.
//!
//! Parameters arrive in SI from the binding layer; nothing here knows where they came from.

use crate::rng::SplitMix64;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IdmParams {
    /// Desired speed v0, m/s.
    pub v0: f64,
    /// Safe time headway T, s.
    pub t: f64,
    /// Maximum acceleration a, m/s².
    pub a: f64,
    /// Comfortable deceleration b, m/s².
    pub b: f64,
    /// Acceleration exponent δ.
    pub delta: f64,
    /// Jam distance s0, m.
    pub s0: f64,
    /// Square-root jam term s1, m.
    pub s1: f64,
    /// Vehicle length, m.
    pub length: f64,
}

impl IdmParams {
    /// Desired gap s*(v, Δv). The dynamic part is floored at zero, as Treiber's group and
    /// traffic-design's idm-ring calculator both do, so a fast-closing leader never shrinks
    /// the desired gap below the jam distance.
    pub fn desired_gap(&self, v: f64, dv: f64) -> f64 {
        self.desired_gap_with(v, dv, true)
    }

    /// Desired gap, with the dynamic part floored at zero or, unfloored, as the 2000 paper
    /// writes it: there a leader pulling away fast enough makes s* negative, and its square
    /// brakes the follower.
    pub fn desired_gap_with(&self, v: f64, dv: f64, floor: bool) -> f64 {
        let dynamic = v * self.t + v * dv / (2.0 * (self.a * self.b).sqrt());
        self.s0 + self.s1 * (v / self.v0).max(0.0).sqrt() + if floor { dynamic.max(0.0) } else { dynamic }
    }

    /// Acceleration of a car at speed `v`, with bumper-to-bumper `gap` to a leader at `v_lead`.
    pub fn acceleration(&self, v: f64, gap: f64, v_lead: f64) -> f64 {
        self.acceleration_with(v, gap, v_lead, true)
    }

    /// Acceleration, with the desired gap floored or not, as [`IdmParams::desired_gap_with`].
    pub fn acceleration_with(&self, v: f64, gap: f64, v_lead: f64, floor: bool) -> f64 {
        let s_star = self.desired_gap_with(v, v - v_lead, floor);
        self.a * (1.0 - (v / self.v0).powf(self.delta) - (s_star / gap).powi(2))
    }

    /// Uniform equilibrium speed at a bumper-to-bumper gap, by bisection.
    pub fn equilibrium_speed(&self, gap: f64) -> f64 {
        if gap <= self.s0 {
            return 0.0;
        }
        let (mut lo, mut hi) = (0.0, self.v0);
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if self.acceleration(mid, gap, mid) > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }
}

/// How a signed speed limit moves the speed drivers choose on a free road: by `share` of how far
/// that speed is above the limit, and not at all below it. Signs alone bring drivers part of the
/// way to a lower limit, not to it, so the share is under one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedLimit {
    /// The signed limit, m/s.
    pub limit: f64,
    /// The share of a desired speed's excess over the limit that drivers give up.
    pub share: f64,
}

impl SpeedLimit {
    /// The speed a driver who would choose `v0` on a free road chooses under the limit, m/s.
    pub fn desired_speed(&self, v0: f64) -> f64 {
        v0 - self.share * (v0 - self.limit).max(0.0)
    }

    /// `p`, its v0 the desired speed under the limit.
    pub fn on(&self, p: &IdmParams) -> IdmParams {
        IdmParams { v0: self.desired_speed(p.v0), ..*p }
    }
}

/// The speed a vehicle can hold on a curve of a given radius, as a power of the radius:
/// V = coefficient · R^exponent, V in m/s and R in m. Drivers hold the speed, so it caps a
/// desired speed rather than moving it part of the way, as a [`SpeedLimit`] does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveSpeed {
    /// The speed at a radius of 1 m, m/s.
    pub coefficient: f64,
    /// The power the speed grows with the radius by.
    pub exponent: f64,
}

impl CurveSpeed {
    /// The speed on a curve of `radius` m, m/s.
    pub fn at(&self, radius: f64) -> f64 {
        self.coefficient * radius.powf(self.exponent)
    }

    /// `p`, its v0 no more than the speed on a curve of `radius` m.
    pub fn cap(&self, radius: f64, p: &IdmParams) -> IdmParams {
        IdmParams { v0: p.v0.min(self.at(radius)), ..*p }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RingConfig {
    pub ring_length: f64,
    pub cars: usize,
    /// Each car starts displaced by a uniform draw in ±perturbation, m.
    pub perturbation: f64,
    pub seed: u64,
    pub dt: f64,
    pub duration: f64,
    /// Final seconds over which figures are taken.
    pub window: f64,
    /// Interval between samples, s.
    pub sample_interval: f64,
    /// Below this speed, m/s, a car counts as stopped.
    pub stopped_below: f64,
}

/// Figures over the final window, SI units. Wave speed is ground-frame, negative upstream.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingResult {
    pub equilibrium_speed: f64,
    pub mean_speed: f64,
    pub speed_sd: f64,
    pub min_speed: f64,
    pub max_speed: f64,
    pub stopped_max: usize,
    pub wave_speed: f64,
    /// The Fourier mode the wave was fitted to; k evenly spaced jams put their weight in mode k.
    pub jams: usize,
    /// First sample with any car below half the equilibrium speed.
    pub onset: Option<f64>,
}

struct Sample {
    t: f64,
    mean: f64,
    sd: f64,
    min: f64,
    max: f64,
    /// Modes 1..=MODES of speed around the ring, as (re, im).
    modes: [(f64, f64); MODES],
    stopped: usize,
}

/// Fourier modes of speed tracked for the wave.
const MODES: usize = 3;

/// Cars on a single-lane ring, starting at the model's uniform equilibrium, integrated with a
/// ballistic update (a car that would reverse stops within the step instead). Each car's
/// starting displacement is a uniform draw in ±perturbation from SplitMix64 seeded with `seed`.
pub fn run_ring(p: &IdmParams, c: &RingConfig) -> RingResult {
    let mut rng = SplitMix64::new(c.seed);
    let offsets: Vec<f64> = (0..c.cars).map(|_| rng.uniform(-c.perturbation, c.perturbation)).collect();
    run_ring_from(p, c, &offsets)
}

/// As `run_ring`, with each car's starting displacement given; `c.seed` and `c.perturbation`
/// are not read. For replaying another implementation's draws.
pub fn run_ring_from(p: &IdmParams, c: &RingConfig, offsets: &[f64]) -> RingResult {
    let n = c.cars;
    assert_eq!(offsets.len(), n, "one offset per car");
    let spacing = c.ring_length / n as f64;
    let v_eq = p.equilibrium_speed(spacing - p.length);
    let mut x: Vec<f64> = (0..n).map(|i| i as f64 * spacing + offsets[i]).collect();
    let mut v = vec![v_eq; n];
    let mut acc = vec![0.0; n];

    let steps = (c.duration / c.dt).round() as usize;
    let every = (c.sample_interval / c.dt).round().max(1.0) as usize;
    let mut samples = Vec::with_capacity(steps / every + 1);

    for k in 1..=steps {
        for i in 0..n {
            let j = (i + 1) % n;
            let gap = ((x[j] - x[i]).rem_euclid(c.ring_length) - p.length).max(1e-3);
            acc[i] = p.acceleration(v[i], gap, v[j]);
        }
        for i in 0..n {
            let nv = v[i] + acc[i] * c.dt;
            if nv < 0.0 {
                x[i] += -v[i] * v[i] / (2.0 * acc[i]);
                v[i] = 0.0;
            } else {
                x[i] += 0.5 * (v[i] + nv) * c.dt;
                v[i] = nv;
            }
        }
        if k % every == 0 {
            let mean = v.iter().sum::<f64>() / n as f64;
            let sd = (v.iter().map(|u| (u - mean).powi(2)).sum::<f64>() / n as f64).sqrt();
            // Low Fourier modes of speed around the ring; the dominant one's phase tracks the wave.
            let mut modes = [(0.0, 0.0); MODES];
            for (m, mode) in modes.iter_mut().enumerate() {
                for i in 0..n {
                    let th = -2.0 * std::f64::consts::PI * (m + 1) as f64 * x[i] / c.ring_length;
                    mode.0 += v[i] * th.cos();
                    mode.1 += v[i] * th.sin();
                }
            }
            samples.push(Sample {
                t: k as f64 * c.dt,
                mean,
                sd,
                min: v.iter().cloned().fold(f64::INFINITY, f64::min),
                max: v.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                modes,
                stopped: v.iter().filter(|&&u| u < c.stopped_below).count(),
            });
        }
    }

    let onset = samples.iter().find(|s| s.min < 0.5 * v_eq).map(|s| s.t);
    let tail: Vec<&Sample> = samples.iter().filter(|s| s.t > c.duration - c.window).collect();
    let m = tail.len() as f64;
    let (wave_speed, jams) = wave_speed(&tail, c.ring_length);
    RingResult {
        equilibrium_speed: v_eq,
        mean_speed: tail.iter().map(|s| s.mean).sum::<f64>() / m,
        speed_sd: tail.iter().map(|s| s.sd).sum::<f64>() / m,
        min_speed: tail.iter().map(|s| s.min).fold(f64::INFINITY, f64::min),
        max_speed: tail.iter().map(|s| s.max).fold(f64::NEG_INFINITY, f64::max),
        stopped_max: tail.iter().map(|s| s.stopped).max().unwrap_or(0),
        wave_speed,
        jams,
        onset,
    }
}

/// Ground-frame speed of the jam pattern, and the number of jams. The pattern is the mode with
/// the largest mean amplitude over the window; the speed is the least-squares slope of its
/// unwrapped phase, divided by the mode number. Fitting the first mode alone reads noise once
/// two evenly spaced jams have moved the weight into mode 2.
fn wave_speed(tail: &[&Sample], ring_length: f64) -> (f64, usize) {
    use std::f64::consts::PI;
    let amp = |m: usize| tail.iter().map(|s| s.modes[m].0.hypot(s.modes[m].1)).sum::<f64>();
    let m = (0..MODES).max_by(|&a, &b| amp(a).total_cmp(&amp(b))).unwrap();
    let k = (m + 1) as f64;
    let arg = |s: &Sample| s.modes[m].1.atan2(s.modes[m].0);
    let mut phase = vec![arg(tail[0])];
    for w in tail.windows(2) {
        let step = (arg(w[1]) - arg(w[0]) + PI).rem_euclid(2.0 * PI) - PI;
        phase.push(phase.last().unwrap() + step);
    }
    let n = tail.len() as f64;
    let mt = tail.iter().map(|s| s.t).sum::<f64>() / n;
    let mp = phase.iter().sum::<f64>() / n;
    let (mut num, mut den) = (0.0, 0.0);
    for (s, p) in tail.iter().zip(&phase) {
        num += (s.t - mt) * (p - mp);
        den += (s.t - mt).powi(2);
    }
    (-(num / den) * ring_length / (2.0 * PI * k), m + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table_i() -> IdmParams {
        IdmParams { v0: 120.0 / 3.6, t: 1.6, a: 0.73, b: 1.67, delta: 4.0, s0: 2.0, s1: 0.0, length: 5.0 }
    }

    #[test]
    fn a_limit_takes_its_share_of_the_excess_off_a_desired_speed_and_nothing_below_it() {
        let limit = SpeedLimit { limit: 50.0 / 3.6, share: 0.4 };
        assert!((limit.desired_speed(72.0 / 3.6) - (72.0 - 0.4 * 22.0) / 3.6).abs() < 1e-12);
        assert_eq!(limit.desired_speed(40.0 / 3.6), 40.0 / 3.6);
        assert_eq!(limit.desired_speed(50.0 / 3.6), 50.0 / 3.6);
        let p = limit.on(&table_i());
        assert_eq!(IdmParams { v0: table_i().v0, ..p }, table_i());
        assert!(p.v0 < table_i().v0 && p.v0 > 50.0 / 3.6);
    }

    #[test]
    fn only_the_unfloored_desired_gap_brakes_behind_a_leader_pulling_away() {
        let p = table_i();
        // 15 m behind a leader 10 m/s faster, the dynamic part of s* is some -59 m.
        assert!(p.acceleration_with(20.0, 15.0, 30.0, true) > 0.0);
        assert!(p.acceleration_with(20.0, 15.0, 30.0, false) < -p.b);
        // Closing on a leader, the dynamic part is positive and the floor changes nothing.
        assert_eq!(p.acceleration_with(20.0, 40.0, 15.0, true), p.acceleration_with(20.0, 40.0, 15.0, false));
    }

    #[test]
    fn free_road_accelerates_at_a() {
        let p = table_i();
        assert!((p.acceleration(0.0, 1e9, 0.0) - p.a).abs() < 1e-9);
    }

    #[test]
    fn equilibrium_gap_is_about_s0_plus_vt_in_congestion() {
        let p = table_i();
        let v = p.equilibrium_speed(20.0);
        // With v ≪ v0 the free-road term vanishes and s ≈ s0 + vT.
        assert!(((p.s0 + v * p.t) - 20.0).abs() < 0.2, "v = {v}");
    }

    #[test]
    fn no_gap_beyond_jam_distance_means_standstill() {
        assert_eq!(table_i().equilibrium_speed(1.5), 0.0);
    }

    #[test]
    fn wave_is_read_from_the_dominant_mode_divided_by_its_number() {
        use std::f64::consts::PI;
        // Two jams moving at −3.5 m/s put their weight in mode 2; a weaker first-mode residue
        // moves at +40 m/s and must not be read.
        let (l, c, residue) = (230.0, -3.5, 40.0);
        let samples: Vec<Sample> = (0..600)
            .map(|i| {
                let t = i as f64 * 0.5;
                let (p1, p2) = (-2.0 * PI * residue * t / l, -2.0 * PI * 2.0 * c * t / l);
                Sample {
                    t,
                    mean: 0.0,
                    sd: 0.0,
                    min: 0.0,
                    max: 0.0,
                    modes: [(p1.cos(), p1.sin()), (10.0 * p2.cos(), 10.0 * p2.sin()), (0.0, 0.0)],
                    stopped: 0,
                }
            })
            .collect();
        let tail: Vec<&Sample> = samples.iter().collect();
        let (speed, jams) = wave_speed(&tail, l);
        assert_eq!(jams, 2);
        assert!((speed - c).abs() < 1e-9, "speed = {speed}");
    }
}
