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
        let dynamic = v * self.t + v * dv / (2.0 * (self.a * self.b).sqrt());
        self.s0 + self.s1 * (v / self.v0).max(0.0).sqrt() + dynamic.max(0.0)
    }

    /// Acceleration of a car at speed `v`, with bumper-to-bumper `gap` to a leader at `v_lead`.
    pub fn acceleration(&self, v: f64, gap: f64, v_lead: f64) -> f64 {
        let s_star = self.desired_gap(v, v - v_lead);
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
    /// First sample with any car below half the equilibrium speed.
    pub onset: Option<f64>,
}

struct Sample {
    t: f64,
    mean: f64,
    sd: f64,
    min: f64,
    max: f64,
    phase: f64,
    stopped: usize,
}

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
            // First Fourier mode of speed around the ring; its phase tracks the wave.
            let (mut re, mut im) = (0.0, 0.0);
            for i in 0..n {
                let th = -2.0 * std::f64::consts::PI * x[i] / c.ring_length;
                re += v[i] * th.cos();
                im += v[i] * th.sin();
            }
            samples.push(Sample {
                t: k as f64 * c.dt,
                mean,
                sd,
                min: v.iter().cloned().fold(f64::INFINITY, f64::min),
                max: v.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                phase: im.atan2(re),
                stopped: v.iter().filter(|&&u| u < c.stopped_below).count(),
            });
        }
    }

    let onset = samples.iter().find(|s| s.min < 0.5 * v_eq).map(|s| s.t);
    let tail: Vec<&Sample> = samples.iter().filter(|s| s.t > c.duration - c.window).collect();
    let m = tail.len() as f64;
    RingResult {
        equilibrium_speed: v_eq,
        mean_speed: tail.iter().map(|s| s.mean).sum::<f64>() / m,
        speed_sd: tail.iter().map(|s| s.sd).sum::<f64>() / m,
        min_speed: tail.iter().map(|s| s.min).fold(f64::INFINITY, f64::min),
        max_speed: tail.iter().map(|s| s.max).fold(f64::NEG_INFINITY, f64::max),
        stopped_max: tail.iter().map(|s| s.stopped).max().unwrap_or(0),
        wave_speed: wave_speed(&tail, c.ring_length),
        onset,
    }
}

/// Least-squares slope of the unwrapped first-mode phase, as a ground-frame speed.
fn wave_speed(tail: &[&Sample], ring_length: f64) -> f64 {
    use std::f64::consts::PI;
    let mut phase = vec![tail[0].phase];
    for w in tail.windows(2) {
        let step = (w[1].phase - w[0].phase + PI).rem_euclid(2.0 * PI) - PI;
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
    -(num / den) * ring_length / (2.0 * PI)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table_i() -> IdmParams {
        IdmParams { v0: 120.0 / 3.6, t: 1.6, a: 0.73, b: 1.67, delta: 4.0, s0: 2.0, s1: 0.0, length: 5.0 }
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
}
