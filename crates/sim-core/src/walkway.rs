//! Walkers on a network of walkways, for the micro tier: sidewalks between waypoints, and
//! crossings a signal opens and closes. Walkers move by the social force model in
//! `social_force`; this module only gives each one the waypoint it heads for.
//!
//! Walkers come in at the walkway's ends, at each end as a Poisson process at a steady rate,
//! and each walks to another end, drawn uniformly. At each waypoint a walker takes a next way
//! on a shortest path to its end, by length, drawn uniformly among those open: a sidewalk is
//! always open, a crossing only while the caller says so. While none is open the walker waits,
//! standing where it is. A walker on a crossing finishes it whatever the signal does. A walker
//! has arrived at a waypoint within a reach of it, or within a reach of a walker waiting there,
//! so a crowd waiting at a kerb queues back from it and starts across together. A walker pushed
//! further than a reach off the way it walks goes back to the nearest point of it before going
//! on. One that arrives at its end leaves. These rules are the engine's, not a model's.

use crate::rng::SplitMix64;
use crate::social_force::{Crowd, DesiredSpeed};

type V2 = [f64; 2];

fn dist(a: V2, b: V2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The point of the segment from `a` to `b` nearest `x`.
fn nearest(x: V2, a: V2, b: V2) -> V2 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let l2 = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if l2 > 0.0 { (((x[0] - a[0]) * ab[0] + (x[1] - a[1]) * ab[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    [a[0] + t * ab[0], a[1] + t * ab[1]]
}

/// A way out of a waypoint: where it goes, how long it is, and the crossing it is, if it is
/// one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Way {
    pub to: usize,
    pub length: f64,
    pub crossing: Option<usize>,
}

/// Waypoints joined by sidewalks and crossings, the walls along them, and the ends where
/// walkers come and go.
#[derive(Debug, Clone, Default)]
pub struct Walkway {
    nodes: Vec<V2>,
    ways: Vec<Vec<Way>>,
    walls: Vec<(V2, V2)>,
    ends: Vec<usize>,
}

impl Walkway {
    pub fn new() -> Self {
        Self::default()
    }

    /// A waypoint at `at`. Returns its index.
    pub fn add_node(&mut self, at: V2) -> usize {
        self.nodes.push(at);
        self.ways.push(Vec::new());
        self.nodes.len() - 1
    }

    /// A sidewalk between two waypoints, walked either way and always open.
    pub fn add_sidewalk(&mut self, a: usize, b: usize) {
        self.join(a, b, None);
    }

    /// Crossing number `crossing` between two waypoints, walked either way, open while the
    /// caller says so.
    pub fn add_crossing(&mut self, a: usize, b: usize, crossing: usize) {
        self.join(a, b, Some(crossing));
    }

    fn join(&mut self, a: usize, b: usize, crossing: Option<usize>) {
        let length = dist(self.nodes[a], self.nodes[b]);
        self.ways[a].push(Way { to: b, length, crossing });
        self.ways[b].push(Way { to: a, length, crossing });
    }

    pub fn add_wall(&mut self, a: V2, b: V2) {
        self.walls.push((a, b));
    }

    /// Makes waypoint `node` an end, where walkers come and go.
    pub fn add_end(&mut self, node: usize) {
        self.ends.push(node);
    }

    pub fn node(&self, i: usize) -> V2 {
        self.nodes[i]
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn ways(&self, i: usize) -> &[Way] {
        &self.ways[i]
    }

    pub fn walls(&self) -> &[(V2, V2)] {
        &self.walls
    }

    pub fn ends(&self) -> &[usize] {
        &self.ends
    }

    /// Every waypoint's distance along the walkway to `to`, infinite where no way leads there.
    pub fn distances_to(&self, to: usize) -> Vec<f64> {
        let mut d = vec![f64::INFINITY; self.nodes.len()];
        let mut done = vec![false; self.nodes.len()];
        d[to] = 0.0;
        // The walkways a city lays out have a few hundred waypoints, so the nearest is found by
        // a scan rather than a heap.
        while let Some(n) = (0..d.len()).filter(|&n| !done[n] && d[n].is_finite()).min_by(|&a, &b| d[a].total_cmp(&d[b])) {
            done[n] = true;
            for w in &self.ways[n] {
                d[w.to] = d[w.to].min(d[n] + w.length);
            }
        }
        d
    }

    /// The walkers a second expected over each of `crossings` crossings, both ways together,
    /// where `rate` come in at each end a second, by the rules [`Walkers`] walks them by with
    /// every crossing open: each walks to another end drawn uniformly, first along a sidewalk,
    /// and at each waypoint takes a next way on a shortest path to it drawn uniformly. Walkers
    /// in the game take an open crossing over one that is not, which this does not weigh.
    pub fn crossing_flows(&self, rate: f64, crossings: usize) -> Vec<f64> {
        let mut flows = vec![0.0; crossings];
        let n = self.ends.len();
        if n < 2 {
            return flows;
        }
        for &to in &self.ends {
            let d = self.distances_to(to);
            let mut order: Vec<usize> = (0..self.nodes.len()).filter(|&i| d[i].is_finite()).collect();
            order.sort_by(|&a, &b| d[b].total_cmp(&d[a]));
            // Walkers setting out from each waypoint, and walkers passing it.
            let (mut start, mut pass) = (vec![0.0; self.nodes.len()], vec![0.0; self.nodes.len()]);
            for &e in self.ends.iter().filter(|&&e| e != to) {
                start[e] += rate / (n - 1) as f64;
            }
            for &i in order.iter().filter(|&&i| i != to) {
                let onward: Vec<&Way> = self.ways[i].iter().filter(|w| d[w.to] + w.length <= d[i] + 1e-6).collect();
                let sidewalks = onward.iter().filter(|w| w.crossing.is_none()).count();
                for w in &onward {
                    let mut f = pass[i] / onward.len() as f64;
                    if w.crossing.is_none() {
                        f += start[i] / sidewalks as f64;
                    }
                    pass[w.to] += f;
                    if let Some(c) = w.crossing {
                        flows[c] += f;
                    }
                }
            }
        }
        flows
    }
}

/// A crossing one walker made: which, when it stepped off the kerb, and when it reached the
/// waypoint on the far side, s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossed {
    pub crossing: usize,
    pub start: f64,
    pub end: f64,
}

/// Walkers on a walkway.
pub struct Walkers {
    crowd: Crowd,
    way: Walkway,
    desired: DesiredSpeed,
    /// Within this of a waypoint, m, a walker has arrived at it.
    reach: f64,
    /// How far either side of its first way a walker may come in, m.
    spread: f64,
    /// Walkers a second coming in at each end.
    rate: f64,
    /// For each end, every waypoint's distance to it.
    to_end: Vec<Vec<f64>>,
    /// For each walker: the waypoint it heads for and the one it set out from, the end it walks
    /// to, the crossing it is on and when it stepped onto it, and whether it is waiting.
    toward: Vec<usize>,
    from: Vec<usize>,
    end: Vec<usize>,
    on: Vec<Option<(usize, f64)>>,
    waiting: Vec<bool>,
    /// When the next walker comes in at each end.
    next: Vec<f64>,
    rng: SplitMix64,
    time: f64,
    entered: u64,
    left: u64,
    log: Vec<Crossed>,
}

impl Walkers {
    /// No walkers yet on `way`, in `crowd`, which takes the walkway's walls. Walkers draw their
    /// desired speeds from `desired`, arrive within `reach` of a waypoint, come in up to
    /// `spread` either side of their first way, and come in at `rate` a second at each end.
    pub fn new(
        mut crowd: Crowd,
        way: Walkway,
        desired: DesiredSpeed,
        reach: f64,
        spread: f64,
        rate: f64,
        seed: u64,
    ) -> Result<Self, String> {
        if way.ends.len() < 2 {
            return Err("a walkway needs two ends for walkers to walk between".into());
        }
        let to_end: Vec<Vec<f64>> = way.ends.iter().map(|&e| way.distances_to(e)).collect();
        for (k, d) in to_end.iter().enumerate() {
            if way.ends.iter().any(|&e| !d[e].is_finite()) {
                return Err(format!("no way leads from every end to end {k}"));
            }
        }
        if !(reach > 0.0 && spread >= 0.0 && rate >= 0.0) {
            return Err("a reach is positive, and a spread and a rate are at least 0".into());
        }
        for &(a, b) in &way.walls {
            crowd.add_wall(a, b);
        }
        let mut w = Walkers {
            crowd,
            next: Vec::new(),
            to_end,
            way,
            desired,
            reach,
            spread,
            rate,
            toward: Vec::new(),
            from: Vec::new(),
            end: Vec::new(),
            on: Vec::new(),
            waiting: Vec::new(),
            rng: SplitMix64::new(seed),
            time: 0.0,
            entered: 0,
            left: 0,
            log: Vec::new(),
        };
        w.next = vec![0.0; w.way.ends.len()];
        w.restart();
        Ok(w)
    }

    /// The time from one walker at an end to the next, s: exponential at the rate.
    fn gap(&mut self) -> f64 {
        if self.rate > 0.0 {
            -(1.0 - self.rng.uniform(0.0, 1.0)).ln() / self.rate
        } else {
            f64::INFINITY
        }
    }

    /// The ways out of `node` on a shortest path to end `end` that are open, by `open`.
    fn onward(&self, node: usize, end: usize, open: &impl Fn(usize) -> bool) -> Vec<Way> {
        let d = &self.to_end[end];
        self.way.ways[node].iter().filter(|w| d[w.to] + w.length <= d[node] + 1e-6 && w.crossing.is_none_or(open)).copied().collect()
    }

    /// A walker at end `e`, walking to another drawn uniformly.
    fn enter(&mut self, e: usize) {
        let n = self.way.ends.len();
        let to = (e + 1 + (self.rng.uniform(0.0, (n - 1) as f64) as usize).min(n - 2)) % n;
        let node = self.way.ends[e];
        let ways = self.onward(node, to, &|_| false);
        let w = ways[(self.rng.uniform(0.0, ways.len() as f64) as usize).min(ways.len() - 1)];
        let (a, b) = (self.way.nodes[node], self.way.nodes[w.to]);
        let across = [(a[1] - b[1]) / w.length, (b[0] - a[0]) / w.length];
        let s = self.rng.uniform(-self.spread, self.spread);
        let speed = self.desired.draw(&mut self.rng);
        self.crowd.add_walker([a[0] + s * across[0], a[1] + s * across[1]], speed, b);
        self.toward.push(w.to);
        self.from.push(node);
        self.end.push(to);
        self.on.push(None);
        self.waiting.push(false);
        self.entered += 1;
    }

    fn leave(&mut self, i: usize) {
        self.crowd.remove(i);
        self.toward.swap_remove(i);
        self.from.swap_remove(i);
        self.end.swap_remove(i);
        self.on.swap_remove(i);
        self.waiting.swap_remove(i);
    }

    /// Lets in the walkers due, moves each on from a waypoint it has reached, and advances the
    /// crowd one step. `open` says whether a crossing is open now.
    pub fn step(&mut self, open: impl Fn(usize) -> bool) {
        for e in 0..self.next.len() {
            // Walkers due within the step come in at its start.
            while self.next[e] <= self.time {
                self.enter(e);
                self.next[e] += self.gap();
            }
        }
        // Where walkers wait, by the waypoint they wait at, as the step begins.
        let mut queued: Vec<Vec<V2>> = vec![Vec::new(); self.way.nodes.len()];
        for i in (0..self.crowd.len()).filter(|&i| self.waiting[i]) {
            queued[self.toward[i]].push(self.crowd.position(i));
        }
        let mut i = 0;
        while i < self.crowd.len() {
            let node = self.toward[i];
            let x = self.crowd.position(i);
            let arrived = dist(x, self.way.nodes[node]) <= self.reach || queued[node].iter().any(|&q| dist(x, q) <= self.reach);
            if !arrived {
                // A walker pushed further than its reach off its way goes back to the nearest
                // point of it before going on, rather than straight for the waypoint across
                // whatever lies between, a road among them.
                if !self.waiting[i] {
                    let near = nearest(x, self.way.nodes[self.from[i]], self.way.nodes[node]);
                    self.crowd.set_goal(i, if dist(x, near) > self.reach { near } else { self.way.nodes[node] });
                }
                i += 1;
                continue;
            }
            if let Some((crossing, start)) = self.on[i].take() {
                self.log.push(Crossed { crossing, start, end: self.time });
            }
            if node == self.way.ends[self.end[i]] {
                self.left += 1;
                self.leave(i);
                continue;
            }
            let ways = self.onward(node, self.end[i], &open);
            self.waiting[i] = ways.is_empty();
            if ways.is_empty() {
                self.crowd.set_goal(i, x);
            } else {
                let w = ways[(self.rng.uniform(0.0, ways.len() as f64) as usize).min(ways.len() - 1)];
                self.from[i] = node;
                self.toward[i] = w.to;
                self.crowd.set_goal(i, self.way.nodes[w.to]);
                self.on[i] = w.crossing.map(|c| (c, self.time));
            }
            i += 1;
        }
        self.crowd.step();
        self.time += self.crowd.dt();
    }

    /// Takes every walker off, and starts the arrivals again from now.
    pub fn clear(&mut self) {
        while !self.crowd.is_empty() {
            self.leave(self.crowd.len() - 1);
        }
        self.restart();
    }

    /// Takes every walker off, and starts again at `time`, s, with the arrivals drawn from then.
    pub fn restart_at(&mut self, time: f64) {
        self.time = time;
        self.clear();
    }

    /// Draws each end's next walker from now.
    fn restart(&mut self) {
        for e in 0..self.next.len() {
            self.next[e] = self.time + self.gap();
        }
    }

    pub fn crowd(&self) -> &Crowd {
        &self.crowd
    }

    pub fn walkway(&self) -> &Walkway {
        &self.way
    }

    /// Whether walker `i` is waiting at a waypoint for a crossing to open.
    pub fn is_waiting(&self, i: usize) -> bool {
        self.waiting[i]
    }

    /// The crossing walker `i` is on, if it is on one.
    pub fn crossing(&self, i: usize) -> Option<usize> {
        self.on[i].map(|(c, _)| c)
    }

    /// Time walked, s.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Walkers that have come in, and that have left at their ends.
    pub fn entered(&self) -> u64 {
        self.entered
    }

    pub fn left(&self) -> u64 {
        self.left
    }

    /// Every crossing finished, in the order they were.
    pub fn log(&self) -> &[Crossed] {
        &self.log
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social_force::SocialForce;

    /// The 1995 simulation set, with an ellipse step of 2 s.
    const P: SocialForce = SocialForce {
        tau: 0.5,
        v0_repulsion: 2.1,
        sigma: 0.3,
        u0: 10.0,
        r: 0.2,
        sight_angle: 200.0 * std::f64::consts::PI / 180.0,
        c: 0.5,
        vmax_ratio: 1.3,
        ellipse_step: 2.0,
    };
    const SPEED: DesiredSpeed = DesiredSpeed { mean: 1.34, sd: 0.26 };

    /// A street 10 m wide from x = 20 to 30 with a crossing over it at y = 0, and sidewalks
    /// 40 m long either side: ends at x = −20 and 70, kerbs at 18 and 32.
    fn street(rate: f64) -> Walkers {
        let mut w = Walkway::new();
        let n: Vec<usize> = [-20.0, 18.0, 32.0, 70.0].iter().map(|&x| w.add_node([x, 0.0])).collect();
        w.add_sidewalk(n[0], n[1]);
        w.add_crossing(n[1], n[2], 0);
        w.add_sidewalk(n[2], n[3]);
        w.add_end(n[0]);
        w.add_end(n[3]);
        Walkers::new(Crowd::new(P, 0.05), w, SPEED, 1.5, 1.0, rate, 3).unwrap()
    }

    /// No walker still heading for the kerb on its own side is past the middle of the road. A
    /// crowd waiting at a kerb with no wall along it spreads into the road, as walkers pressed
    /// from behind are; that is the crowd's doing, not a walker starting across.
    fn not_across(w: &Walkers) {
        for i in 0..w.crowd().len() {
            let x = w.crowd().position(i)[0];
            let east = w.end[i] == 0;
            let own_side = if east { w.toward[i] >= 2 } else { w.toward[i] <= 1 };
            if own_side {
                assert!(if east { x > 25.0 } else { x < 25.0 }, "a walker from the {} at x = {x:.2}", if east { "east" } else { "west" });
            }
        }
    }

    #[test]
    fn every_walker_between_two_ends_crosses_and_one_sets_out_along_a_sidewalk() {
        assert_eq!(street(0.1).walkway().crossing_flows(0.1, 1), vec![0.2]);
        // A square with a crossing on each of two sides and ends at opposite corners: both ways
        // round are as short, and a walker sets out along the sidewalk, so each crossing carries
        // the walkers from one end.
        let mut w = Walkway::new();
        let n: Vec<usize> = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]].iter().map(|&x| w.add_node(x)).collect();
        w.add_sidewalk(n[0], n[1]);
        w.add_crossing(n[1], n[2], 0);
        w.add_sidewalk(n[2], n[3]);
        w.add_crossing(n[3], n[0], 1);
        w.add_end(n[0]);
        w.add_end(n[2]);
        assert_eq!(w.crossing_flows(0.1, 2), vec![0.1, 0.1]);
    }

    #[test]
    fn every_walker_who_comes_in_leaves_at_the_other_end() {
        let mut w = street(0.05);
        for _ in 0..(1800.0 / 0.05) as usize {
            w.step(|_| true);
        }
        assert!(w.entered() > 100, "{} came in", w.entered());
        assert_eq!(w.entered(), w.left() + w.crowd().len() as u64);
        assert!(w.crowd().len() < 20, "{} still walking", w.crowd().len());
        assert!(w.log().len() as u64 >= w.left());
    }

    #[test]
    fn no_walker_steps_off_while_the_crossing_is_closed() {
        let mut w = street(0.2);
        let open = |t: f64| (60.0..67.0).contains(&t.rem_euclid(90.0));
        for _ in 0..(900.0 / 0.05) as usize {
            let t = w.time();
            w.step(|_| open(t));
            not_across(&w);
        }
        assert!(!w.log().is_empty());
        for c in w.log() {
            assert!(open(c.start), "a walker stepped off at {:.2}", c.start);
        }
        // Those who stepped off late in the walk finish after it.
        assert!(w.log().iter().any(|c| !open(c.end)));
    }

    #[test]
    fn walkers_wait_at_the_kerb_while_the_crossing_is_closed() {
        let mut w = street(0.2);
        for _ in 0..(300.0 / 0.05) as usize {
            w.step(|_| false);
        }
        let waiting = (0..w.crowd().len()).filter(|&i| w.is_waiting(i)).count();
        assert!(waiting > 20, "{waiting} waiting");
        not_across(&w);
        assert!((0..w.crowd().len()).all(|i| w.crossing(i).is_none()));
        assert!(w.log().is_empty());
    }

    #[test]
    fn a_run_is_fixed_by_its_seed() {
        let run = || {
            let mut w = street(0.2);
            for k in 0..4000 {
                w.step(|_| k % 1800 < 300);
            }
            (0..w.crowd().len()).map(|i| w.crowd().position(i)).collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn a_walker_off_its_way_goes_back_to_it_before_going_on() {
        let mut w = Walkway::new();
        let (a, b) = (w.add_node([0.0, 0.0]), w.add_node([100.0, 0.0]));
        w.add_sidewalk(a, b);
        w.add_end(a);
        w.add_end(b);
        // Walkers come in up to 5 m off the sidewalk, beyond their reach of 1 m.
        let mut w = Walkers::new(Crowd::new(P, 0.05), w, SPEED, 1.0, 5.0, 0.02, 9).unwrap();
        let mut off = 0;
        for _ in 0..4000 {
            w.step(|_| true);
            for i in 0..w.crowd().len() {
                let x = w.crowd().position(i);
                if x[1].abs() > 1.1 {
                    off += 1;
                    assert!(x[0].abs().min((100.0 - x[0]).abs()) < 0.5, "walker {i} at {x:?} walks along while off its way");
                }
            }
        }
        assert!(off > 0 && w.left() > 1, "{off} steps off the way, {} left", w.left());
    }

    #[test]
    fn walkers_take_every_shortest_way_and_no_longer_one() {
        // A square of four waypoints, ends at opposite corners: both ways round are as short.
        // A fifth waypoint off one side makes a longer way that nobody takes.
        let mut w = Walkway::new();
        let n: Vec<usize> = [[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0], [-30.0, 20.0]].iter().map(|&p| w.add_node(p)).collect();
        for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (0, 4), (4, 3)] {
            w.add_sidewalk(n[a], n[b]);
        }
        w.add_end(n[0]);
        w.add_end(n[2]);
        let mut w = Walkers::new(Crowd::new(P, 0.05), w, SPEED, 1.0, 0.5, 0.1, 5).unwrap();
        let mut seen = [false; 5];
        for _ in 0..(1200.0 / 0.05) as usize {
            w.step(|_| true);
            for i in 0..w.crowd().len() {
                seen[w.toward[i]] = true;
            }
        }
        assert!(seen[1] && seen[3], "{seen:?}");
        assert!(!seen[4], "{seen:?}");
    }
}
