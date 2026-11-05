//! Karamouzas, Skinner and Guy's time-to-collision power law, as an anticipatory micro kernel
//! beside `social_force`: two walkers repel each other by how soon their discs would touch if
//! both kept their velocities, not by how near they are. The energy is E(τ) = k τ⁻² e^(−τ/τ0),
//! read per unit mass, and the push on walker i is −∇E taken over its position; τ undefined
//! (the discs never touch) gives none. Each walker also relaxes toward its preferred velocity,
//! (v_pref e − v)/ξ, as in Helbing, Farkas and Vicsek's driving force.
//!
//! Two things are the engine's, not the law's. Discs that already overlap push nothing, as
//! their first touch is past. And the push grows without bound as τ falls to zero, or as two
//! discs come to graze, so each pair's push is capped.
//!
//! Forward Euler at a fixed step, every push read from the start of the step: v += a·dt, then
//! x += v·dt. No speed cap and no walls.

/// The law's parameters, SI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ttc {
    /// Interaction strength k, m² (energy per unit mass times a time squared).
    pub k: f64,
    /// The time beyond which the interaction falls away, τ0, s.
    pub tau0: f64,
    /// A walker's disc radius R, m.
    pub radius: f64,
    /// The driving force's relaxation time ξ, s.
    pub relaxation: f64,
    /// The most one walker can push another, m/s².
    pub cap: f64,
}

type V2 = [f64; 2];

fn dot(a: V2, b: V2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// The time until two discs whose radii sum to `r` first touch, one at `p` from the other and
/// moving at `v` relative to it; None if they never do, or already overlap.
pub fn time_to_collision(p: V2, v: V2, r: f64) -> Option<f64> {
    let (a, b, c) = (dot(v, v), dot(p, v), dot(p, p) - r * r);
    if c <= 0.0 || b >= 0.0 {
        return None;
    }
    let disc = b * b - a * c;
    if disc <= 0.0 {
        return None;
    }
    // c/(−b + √disc) is the smaller root, (−b − √disc)/a, without the cancellation.
    Some(c / (-b + disc.sqrt()))
}

impl Ttc {
    /// The interaction energy per unit mass at time to collision `tau`, m²/s².
    pub fn energy(&self, tau: f64) -> f64 {
        self.k * (-tau / self.tau0).exp() / (tau * tau)
    }

    /// The push on a walker at `p` from another and moving at `v` relative to it, m/s²:
    /// k e^(−τ/τ0) τ⁻² (2/τ + 1/τ0) (p + vτ)/√((p·v)² − |v|²(|p|² − r²)), capped.
    pub fn push(&self, p: V2, v: V2) -> V2 {
        let r = 2.0 * self.radius;
        let Some(tau) = time_to_collision(p, v, r) else {
            return [0.0; 2];
        };
        let d = (dot(p, v).powi(2) - dot(v, v) * (dot(p, p) - r * r)).sqrt();
        let s = self.energy(tau) * (2.0 / tau + 1.0 / self.tau0) / d;
        let f = [s * (p[0] + v[0] * tau), s * (p[1] + v[1] * tau)];
        let m = dot(f, f).sqrt();
        if m > self.cap {
            [f[0] * self.cap / m, f[1] * self.cap / m]
        } else {
            f
        }
    }
}

/// Walkers moving under the law, each toward a goal at its preferred speed.
#[derive(Debug, Clone)]
pub struct TtcCrowd {
    p: Ttc,
    dt: f64,
    pos: Vec<V2>,
    v: Vec<V2>,
    goal: Vec<V2>,
    speed: Vec<f64>,
    a: Vec<V2>,
}

impl TtcCrowd {
    pub fn new(p: Ttc, dt: f64) -> Self {
        TtcCrowd { p, dt, pos: vec![], v: vec![], goal: vec![], speed: vec![], a: vec![] }
    }

    /// Adds a walker at `pos`, already moving toward `goal` at its preferred `speed`; returns
    /// its index.
    pub fn add_walker(&mut self, pos: V2, speed: f64, goal: V2) -> usize {
        self.pos.push(pos);
        self.goal.push(goal);
        self.speed.push(speed);
        self.v.push([0.0; 2]);
        let i = self.pos.len() - 1;
        let e = self.heading(i);
        self.v[i] = [speed * e[0], speed * e[1]];
        i
    }

    pub fn position(&self, i: usize) -> V2 {
        self.pos[i]
    }

    pub fn velocity(&self, i: usize) -> V2 {
        self.v[i]
    }

    fn heading(&self, i: usize) -> V2 {
        let d = [self.goal[i][0] - self.pos[i][0], self.goal[i][1] - self.pos[i][1]];
        let l = dot(d, d).sqrt();
        if l > 1e-9 {
            [d[0] / l, d[1] / l]
        } else {
            [0.0; 2]
        }
    }

    /// Advances every walker one step.
    pub fn step(&mut self) {
        let n = self.pos.len();
        self.a.clear();
        for i in 0..n {
            let e = self.heading(i);
            let mut a =
                [(self.speed[i] * e[0] - self.v[i][0]) / self.p.relaxation, (self.speed[i] * e[1] - self.v[i][1]) / self.p.relaxation];
            for j in (0..n).filter(|&j| j != i) {
                let f = self.p.push(
                    [self.pos[i][0] - self.pos[j][0], self.pos[i][1] - self.pos[j][1]],
                    [self.v[i][0] - self.v[j][0], self.v[i][1] - self.v[j][1]],
                );
                a = [a[0] + f[0], a[1] + f[1]];
            }
            self.a.push(a);
        }
        for i in 0..n {
            self.v[i] = [self.v[i][0] + self.a[i][0] * self.dt, self.v[i][1] + self.a[i][1] * self.dt];
            self.pos[i] = [self.pos[i][0] + self.v[i][0] * self.dt, self.pos[i][1] + self.v[i][1] * self.dt];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: Ttc = Ttc { k: 1.5, tau0: 3.0, radius: 0.1, relaxation: 0.5, cap: 2.6 };

    #[test]
    fn discs_on_a_collision_course_repel_by_how_soon_they_would_touch() {
        // Head on, 5 m apart and closing at 2 m/s: the 0.2 m of discs touch after 4.8/2 s.
        assert!((time_to_collision([-5.0, 0.0], [2.0, 0.0], 0.2).unwrap() - 2.4).abs() < 1e-12);
        assert_eq!(time_to_collision([-5.0, 0.0], [-2.0, 0.0], 0.2), None, "moving apart");
        assert_eq!(time_to_collision([-5.0, 0.0], [0.0, 0.0], 0.2), None, "keeping pace");
        assert_eq!(time_to_collision([-5.0, 0.5], [2.0, 0.0], 0.2), None, "passing wide");
        assert_eq!(time_to_collision([-0.1, 0.0], [2.0, 0.0], 0.2), None, "already touching");
        // The corpus's reading of the law: 1 s from a collision repels about 5.6 times as
        // strongly as 2 s.
        assert!((P.energy(1.0) / P.energy(2.0) - 5.58).abs() < 0.01);
        // The push is −∇E over the walker's position; check it by differences off the axis.
        let uncapped = Ttc { cap: f64::INFINITY, ..P };
        let (p, v) = ([-2.0, 0.15], [1.6, -0.1]);
        let e = |p: V2| uncapped.energy(time_to_collision(p, v, 0.2).unwrap());
        let h = 1e-6;
        let g = [(e([p[0] + h, p[1]]) - e([p[0] - h, p[1]])) / (2.0 * h), (e([p[0], p[1] + h]) - e([p[0], p[1] - h])) / (2.0 * h)];
        let f = uncapped.push(p, v);
        assert!((f[0] + g[0]).abs() < 1e-5 && (f[1] + g[1]).abs() < 1e-5, "{f:?} {g:?}");
        assert!(f[0] < 0.0 && f[1] > 0.0, "back and aside: {f:?}");
        // Near contact the push is held to the cap.
        let f = P.push([-0.25, 0.0], [2.0, 0.0]);
        assert!((dot(f, f).sqrt() - P.cap).abs() < 1e-12);
    }

    #[test]
    fn two_walkers_meeting_nearly_head_on_step_aside_before_they_meet_and_pass() {
        let mut c = TtcCrowd::new(P, 0.05);
        let a = c.add_walker([0.0, 0.0], 1.3, [20.0, 0.0]);
        let b = c.add_walker([20.0, 0.1], 1.3, [0.0, 0.1]);
        let mut nearest = f64::INFINITY;
        let mut aside_at = None;
        for _ in 0..600 {
            c.step();
            let (pa, pb) = (c.position(a), c.position(b));
            let d = ((pa[0] - pb[0]).powi(2) + (pa[1] - pb[1]).powi(2)).sqrt();
            nearest = nearest.min(d);
            if aside_at.is_none() && c.velocity(a)[1].abs() > 0.05 {
                aside_at = Some(d);
            }
        }
        assert!(nearest > 2.0 * P.radius, "they touched: {nearest}");
        let aside_at = aside_at.expect("never stepped aside");
        assert!(aside_at > 2.0, "stepped aside only {aside_at} m apart");
        assert!(c.position(a)[0] > 19.0 && c.position(b)[0] < 1.0, "{:?} {:?}", c.position(a), c.position(b));
    }
}
