//! The micro tier on a lane graph: IDM vehicles driving routes across junctions, fixed-time
//! stop lines, and sources that feed vehicles in at a steady headway.
//!
//! Every vehicle shares one IDM parameter set and the ballistic update of `idm::run_ring`, so a
//! ring built as a lane graph runs as the ring does. Each step reads the state at its start:
//! accelerations first, then every vehicle moves, then vehicles cross lane ends, then sources
//! insert. Positions are front bumpers, in metres from the upstream end of the lane.
//!
//! Lanes are single-file: nothing changes lane yet, and a link's lanes do not interact.

use crate::idm::IdmParams;
use crate::network::{LaneGraph, LaneId};

/// The lanes a vehicle drives.
#[derive(Debug, Clone, PartialEq)]
pub enum Route {
    /// These lanes in order, the first being the lane it is on; it leaves at the last one's end.
    Path(Vec<LaneId>),
    /// At each lane end, the lane's only successor; it leaves where there is none or several.
    Follow,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Vehicle {
    pub id: u64,
    pub lane: LaneId,
    /// Front bumper, m from the lane's upstream end.
    pub s: f64,
    /// Speed, m/s.
    pub v: f64,
    route: Route,
    /// Index of `lane` in a `Route::Path`.
    leg: usize,
    /// The lane whose red stop line this vehicle has decided to stop at.
    stopping_for: Option<LaneId>,
    /// When, standing, it saw what held it start to move: its leader moving off, or its line
    /// turning green.
    free_since: Option<f64>,
}

/// How a vehicle judges, when a line is not green, whether it can stop for it: it can if the
/// line is at least its minimum stopping distance away, x_c = v·δ + v²/(2a), the stopping
/// distance of Gazis, Herman and Maradudin's dilemma-zone model. The judgement counts the
/// reaction distance v·δ, but a vehicle that decides to stop brakes by IDM at once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StopDecision {
    /// Perception–reaction time δ, s.
    pub reaction: f64,
    /// Deceleration a, m/s².
    pub deceleration: f64,
}

impl StopDecision {
    /// x_c at speed `v`, m.
    pub fn stopping_distance(&self, v: f64) -> f64 {
        v * self.reaction + v * v / (2.0 * self.deceleration)
    }
}

/// A fixed-time signal at the downstream end of one lane. Within each cycle, which starts at
/// `offset`, the line is green from `green_start` to `green_end` seconds; a window may wrap
/// past the cycle's end. There is no amber phase: once the line is not green, a vehicle
/// stops for it if the run's `StopDecision` says it can, and otherwise goes through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StopLine {
    pub lane: LaneId,
    pub cycle: f64,
    pub offset: f64,
    pub green_start: f64,
    pub green_end: f64,
}

impl StopLine {
    pub fn is_green(&self, t: f64) -> bool {
        let u = (t - self.offset).rem_euclid(self.cycle);
        if self.green_start <= self.green_end {
            u >= self.green_start && u < self.green_end
        } else {
            u >= self.green_start || u < self.green_end
        }
    }
}

/// Feeds vehicles onto the upstream end of `lane`, one every `headway` seconds from `start`.
/// A vehicle that finds no room waits off the network, in order, until there is.
#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub lane: LaneId,
    pub headway: f64,
    pub start: f64,
    pub route: Route,
}

/// A vehicle's front passing the end of a lane with a stop line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    /// End of the step in which it crossed, s.
    pub t: f64,
    pub vehicle: u64,
    pub lane: LaneId,
    /// Speed at the end of that step, m/s.
    pub v: f64,
    /// Whether the line was red at the start of that step.
    pub on_red: bool,
}

/// What a run has done so far.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Log {
    pub crossings: Vec<Crossing>,
    pub inserted: usize,
    pub exited: usize,
    /// Smallest bumper-to-bumper gap between two vehicles at the start of any step, m.
    pub min_gap: f64,
    /// Largest deceleration any vehicle applied, m/s².
    pub max_braking: f64,
}

#[derive(Debug, Clone)]
struct Feed {
    source: Source,
    next: f64,
    waiting: usize,
}

/// What lies ahead of a front bumper: the gap to it and its speed.
struct Ahead {
    gap: f64,
    v_lead: f64,
    /// Whether what is ahead is another vehicle, rather than a stop line or open road.
    vehicle: bool,
    /// The stop line this vehicle now decides to stop at.
    latch: Option<LaneId>,
    /// Whether a line it had decided to stop at is green again.
    release: bool,
    /// Distance to a line this vehicle stops at behind a leader. It brakes for whichever of
    /// the two asks more.
    line_behind_leader: Option<f64>,
}

pub struct MicroSim {
    graph: LaneGraph,
    p: IdmParams,
    dt: f64,
    /// How a vehicle meeting a line that is no longer green judges whether it can stop.
    stop: StopDecision,
    /// How long a standing vehicle waits, once what held it moves, before it moves off, s; and
    /// the speed below which a vehicle stands, m/s.
    start_delay: (f64, f64),
    steps: u64,
    /// Far enough ahead that a leader or stop line beyond it changes acceleration by under 1%
    /// of a, even when closing on a standstill at v0.
    lookahead: f64,
    vehicles: Vec<Vehicle>,
    stop_lines: Vec<Option<StopLine>>,
    feeds: Vec<Feed>,
    next_id: u64,
    log: Log,
}

impl MicroSim {
    pub fn new(graph: LaneGraph, p: IdmParams, dt: f64, stop: StopDecision) -> Self {
        assert!(dt > 0.0, "a step needs a positive length");
        assert!(stop.deceleration > 0.0, "a stop decision needs a positive deceleration");
        assert!(stop.reaction >= 0.0, "a stop decision needs a reaction time of at least 0");
        let stop_lines = vec![None; graph.lane_count()];
        Self {
            graph,
            p,
            dt,
            stop,
            start_delay: (0.0, 0.0),
            steps: 0,
            lookahead: 10.0 * p.desired_gap(p.v0, p.v0),
            vehicles: Vec::new(),
            stop_lines,
            feeds: Vec::new(),
            next_id: 0,
            log: Log { min_gap: f64::INFINITY, ..Log::default() },
        }
    }

    pub fn graph(&self) -> &LaneGraph {
        &self.graph
    }

    pub fn time(&self) -> f64 {
        self.steps as f64 * self.dt
    }

    pub fn vehicles(&self) -> &[Vehicle] {
        &self.vehicles
    }

    /// The step length, s.
    pub fn dt(&self) -> f64 {
        self.dt
    }

    /// The length every vehicle has, m.
    pub fn vehicle_length(&self) -> f64 {
        self.p.length
    }

    pub fn log(&self) -> &Log {
        &self.log
    }

    /// Vehicles due from the sources that have not found room to enter yet.
    pub fn waiting(&self) -> usize {
        self.feeds.iter().map(|f| f.waiting).sum()
    }

    /// Makes every vehicle standing below `standing_speed` wait `delay` seconds after what
    /// held it moves, its leader reaching that speed or its line turning green, before it
    /// accelerates itself. None by default: IDM alone has no reaction time. A vehicle closing
    /// on a standstill creeps, which is why standing needs a speed.
    pub fn set_start_delay(&mut self, delay: f64, standing_speed: f64) {
        assert!(delay >= 0.0, "a start delay is at least 0");
        assert!(standing_speed > 0.0, "standing needs a positive speed");
        self.start_delay = (delay, standing_speed);
    }

    pub fn add_stop_line(&mut self, line: StopLine) {
        assert!(line.cycle > 0.0, "a signal cycle needs a positive length");
        self.stop_lines[line.lane.0] = Some(line);
    }

    pub fn add_source(&mut self, source: Source) {
        assert!(source.headway > 0.0, "a source needs a positive headway");
        self.check_route(source.lane, &source.route);
        self.feeds.push(Feed { next: source.start, source, waiting: 0 });
    }

    /// Puts a vehicle on `lane` at `s` with speed `v`, and returns its id. Panics if the route
    /// does not start on `lane` or is not a path through the graph.
    pub fn place(&mut self, lane: LaneId, s: f64, v: f64, route: Route) -> u64 {
        self.check_route(lane, &route);
        assert!((0.0..self.graph.lane_length(lane)).contains(&s), "a vehicle is placed on its lane");
        let id = self.next_id;
        self.next_id += 1;
        self.vehicles.push(Vehicle { id, lane, s, v, route, leg: 0, stopping_for: None, free_since: None });
        self.log.inserted += 1;
        id
    }

    fn check_route(&self, lane: LaneId, route: &Route) {
        if let Route::Path(path) = route {
            assert_eq!(path.first(), Some(&lane), "a path starts on the vehicle's lane");
            assert!(self.graph.is_path(path), "each lane of a path connects to the next");
        }
    }

    /// The lane after `lane`, which is `k` lanes on from the vehicle's current one.
    fn next_lane(&self, route: &Route, leg: usize, lane: LaneId, k: usize) -> Option<LaneId> {
        match route {
            Route::Path(path) => path.get(leg + k + 1).copied(),
            Route::Follow => match self.graph.successors(lane) {
                [only] => Some(*only),
                _ => None,
            },
        }
    }

    /// Vehicles on each lane, by index into `self.vehicles`, from upstream to downstream.
    fn by_lane(&self) -> Vec<Vec<usize>> {
        let mut lanes = vec![Vec::new(); self.graph.lane_count()];
        for (i, v) in self.vehicles.iter().enumerate() {
            lanes[v.lane.0].push(i);
        }
        for l in &mut lanes {
            l.sort_by(|&a, &b| self.vehicles[a].s.total_cmp(&self.vehicles[b].s));
        }
        lanes
    }

    /// What is ahead of a front bumper at `s` on `lane` moving at `v`, with `next` the index
    /// of the vehicle ahead on the same lane, if any. A line that is not green is an obstacle at
    /// speed 0 once the vehicle decides to stop for it, which it does if it can still stop
    /// short of it; the decision holds until the line is green again.
    #[allow(clippy::too_many_arguments)]
    fn ahead(
        &self,
        lanes: &[Vec<usize>],
        lane: LaneId,
        s: f64,
        v: f64,
        route: &Route,
        leg: usize,
        stopping_for: Option<LaneId>,
        next: Option<usize>,
    ) -> Ahead {
        let mut out =
            Ahead { gap: f64::INFINITY, v_lead: self.p.v0, vehicle: false, latch: None, release: false, line_behind_leader: None };
        let mut dist = self.graph.lane_length(lane) - s;
        if let Some(j) = next {
            // The decision at this lane's line is taken now, behind a leader too, so that a
            // follower does not first meet the line when its leader goes through at red.
            if self.stops_at(lane, dist, v, stopping_for, &mut out) {
                out.line_behind_leader = Some(dist);
            }
            let lead = &self.vehicles[j];
            out.gap = lead.s - s - self.p.length;
            out.v_lead = lead.v;
            out.vehicle = true;
            return out;
        }
        let mut cur = lane;
        for k in 0.. {
            if self.stops_at(cur, dist, v, stopping_for, &mut out) {
                out.gap = dist;
                out.v_lead = 0.0;
                return out;
            }
            if dist > self.lookahead {
                return out;
            }
            let Some(nxt) = self.next_lane(route, leg, cur, k) else {
                return out;
            };
            if let Some(&j) = lanes[nxt.0].first() {
                let lead = &self.vehicles[j];
                out.gap = dist + lead.s - self.p.length;
                out.v_lead = lead.v;
                out.vehicle = true;
                return out;
            }
            dist += self.graph.lane_length(nxt);
            cur = nxt;
        }
        unreachable!()
    }

    /// Whether a vehicle at speed `v`, `dist` short of the end of `cur`, stops at a line there.
    /// It stops if the line is not green and it either decided to before or can still stop
    /// short of it by the run's `StopDecision`; a new decision, or a decision a green releases, goes in `out`.
    fn stops_at(&self, cur: LaneId, dist: f64, v: f64, stopping_for: Option<LaneId>, out: &mut Ahead) -> bool {
        let Some(line) = self.stop_lines[cur.0] else {
            return false;
        };
        if line.is_green(self.time()) {
            out.release |= stopping_for == Some(cur);
            return false;
        }
        if stopping_for == Some(cur) {
            return true;
        }
        if self.stop.stopping_distance(v) <= dist {
            out.latch = Some(cur);
            return true;
        }
        false
    }

    /// Advances one step of `dt`.
    pub fn step(&mut self) {
        let t = self.time();
        let lanes = self.by_lane();
        let n = self.vehicles.len();
        let mut acc = vec![0.0; n];
        let mut latches = vec![None; n];
        let mut releases = vec![false; n];
        let mut freed = vec![false; n];
        for lane in &lanes {
            for (pos, &i) in lane.iter().enumerate() {
                let veh = &self.vehicles[i];
                let a = self.ahead(&lanes, veh.lane, veh.s, veh.v, &veh.route, veh.leg, veh.stopping_for, lane.get(pos + 1).copied());
                if a.vehicle {
                    self.log.min_gap = self.log.min_gap.min(a.gap);
                }
                acc[i] = self.p.acceleration(veh.v, a.gap.max(1e-3), a.v_lead);
                if let Some(d) = a.line_behind_leader {
                    acc[i] = acc[i].min(self.p.acceleration(veh.v, d.max(1e-3), 0.0));
                }
                latches[i] = a.latch;
                releases[i] = a.release;
                freed[i] = a.v_lead >= self.start_delay.1 && a.line_behind_leader.is_none();
            }
        }

        let dt = self.dt;
        for (i, veh) in self.vehicles.iter_mut().enumerate() {
            if releases[i] {
                veh.stopping_for = None;
            }
            if let Some(l) = latches[i] {
                veh.stopping_for = Some(l);
            }
            let (delay, standing) = self.start_delay;
            if veh.v >= standing || !freed[i] {
                veh.free_since = None;
            } else if t - *veh.free_since.get_or_insert(t) < delay - 1e-9 {
                acc[i] = acc[i].min(0.0);
            }
            let nv = veh.v + acc[i] * dt;
            if nv < 0.0 {
                veh.s += -veh.v * veh.v / (2.0 * acc[i]);
                veh.v = 0.0;
            } else {
                veh.s += 0.5 * (veh.v + nv) * dt;
                veh.v = nv;
            }
            self.log.max_braking = self.log.max_braking.max(-acc[i]);
        }

        self.steps += 1;
        let t_end = self.time();
        let mut gone = vec![false; n];
        for (i, g) in gone.iter_mut().enumerate() {
            loop {
                let (lane, s) = (self.vehicles[i].lane, self.vehicles[i].s);
                let len = self.graph.lane_length(lane);
                if s < len {
                    break;
                }
                let veh = &self.vehicles[i];
                if let Some(line) = self.stop_lines[lane.0] {
                    let on_red = !line.is_green(t);
                    self.log.crossings.push(Crossing { t: t_end, vehicle: veh.id, lane, v: veh.v, on_red });
                }
                match self.next_lane(&veh.route, veh.leg, lane, 0) {
                    Some(nxt) => {
                        let veh = &mut self.vehicles[i];
                        veh.s -= len;
                        veh.lane = nxt;
                        veh.leg += 1;
                        if veh.stopping_for == Some(lane) {
                            veh.stopping_for = None;
                        }
                    }
                    None => {
                        *g = true;
                        break;
                    }
                }
            }
        }
        let mut k = 0;
        self.vehicles.retain(|_| {
            k += 1;
            !gone[k - 1]
        });
        self.log.exited += gone.iter().filter(|&&g| g).count();

        self.feed(t_end);
    }

    /// Runs whole steps until the clock reaches `t`.
    pub fn run_until(&mut self, t: f64) {
        while self.time() + 0.5 * self.dt < t {
            self.step();
        }
    }

    /// Inserts at most one waiting vehicle per source, at the upstream end of its lane, if the
    /// gap ahead exceeds s0. It enters at the equilibrium speed for that gap, no faster than it
    /// could still brake from at b to the speed of whatever is ahead.
    fn feed(&mut self, t: f64) {
        for f in 0..self.feeds.len() {
            let feed = &mut self.feeds[f];
            while feed.next <= t + 1e-9 {
                feed.waiting += 1;
                feed.next += feed.source.headway;
            }
            if feed.waiting == 0 {
                continue;
            }
            let (lane, route) = (feed.source.lane, feed.source.route.clone());
            let lanes = self.by_lane();
            let a = self.ahead(&lanes, lane, 0.0, 0.0, &route, 0, None, lanes[lane.0].first().copied());
            if a.gap <= self.p.s0 {
                continue;
            }
            let brake = a.v_lead + (2.0 * self.p.b * (a.gap - self.p.s0)).sqrt();
            let v = self.p.equilibrium_speed(a.gap).min(brake);
            self.feeds[f].waiting -= 1;
            self.place(lane, 0.0, v, route);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idm::{run_ring_from, RingConfig};
    use crate::rng::SplitMix64;

    fn lankershim() -> IdmParams {
        IdmParams { v0: 19.99, t: 1.114, a: 3.814, b: 1.086, delta: 4.0, s0: 2.983, s1: 0.0, length: 5.0 }
    }

    fn ring_refit() -> IdmParams {
        IdmParams { v0: 50.0 / 3.6, t: 0.6, a: 1.5, b: 3.0, delta: 4.0, s0: 1.0, s1: 0.0, length: 5.0 }
    }

    /// The ring of `idm::run_ring` as a lane graph: one link from a junction back to itself.
    fn ring(p: IdmParams, c: &RingConfig, offsets: &[f64]) -> MicroSim {
        let mut g = LaneGraph::new();
        let j = g.add_junction([0.0, 0.0]);
        let link = g.add_link(j, j, c.ring_length, 1);
        let lane = g.link(link).lanes[0];
        g.connect(lane, lane);
        let spacing = c.ring_length / c.cars as f64;
        let v_eq = p.equilibrium_speed(spacing - p.length);
        let mut sim = MicroSim::new(g, p, c.dt, StopDecision { reaction: 0.0, deceleration: p.b });
        for (i, o) in offsets.iter().enumerate() {
            sim.place(lane, (i as f64 * spacing + o).rem_euclid(c.ring_length), v_eq, Route::Follow);
        }
        sim
    }

    #[test]
    fn a_ring_built_as_a_lane_graph_runs_as_the_ring_does() {
        let p = ring_refit();
        let c = RingConfig {
            ring_length: 230.0,
            cars: 22,
            perturbation: 0.1,
            seed: 1,
            dt: 0.05,
            duration: 1200.0,
            window: 300.0,
            sample_interval: 0.5,
            stopped_below: 1.0 / 3.6,
        };
        let mut rng = SplitMix64::new(c.seed);
        let offsets: Vec<f64> = (0..c.cars).map(|_| rng.uniform(-c.perturbation, c.perturbation)).collect();
        let want = run_ring_from(&p, &c, &offsets);

        let mut sim = ring(p, &c, &offsets);
        let (mut sum, mut samples, mut stopped_max) = (0.0, 0, 0);
        while sim.time() + 0.5 * c.dt < c.duration {
            sim.step();
            let t = sim.time();
            let on_sample = (t / c.sample_interval - (t / c.sample_interval).round()).abs() < 1e-6;
            if on_sample && t > c.duration - c.window {
                let v: Vec<f64> = sim.vehicles().iter().map(|v| v.v).collect();
                sum += v.iter().sum::<f64>() / v.len() as f64;
                samples += 1;
                stopped_max = stopped_max.max(v.iter().filter(|&&u| u < c.stopped_below).count());
            }
        }
        assert_eq!(sim.vehicles().len(), c.cars, "no car leaves a ring");
        assert!((sum / samples as f64 - want.mean_speed).abs() < 1e-6, "mean {} against {}", sum / samples as f64, want.mean_speed);
        assert_eq!(stopped_max, want.stopped_max);
        assert!(sim.log().min_gap > 0.0);
    }

    /// A source, a 400 m approach with a stop line, and a 300 m exit.
    fn junction(cycle: f64, green: f64, headway: f64) -> (MicroSim, LaneId) {
        junction_from(cycle, 0.0, green, headway)
    }

    fn junction_from(cycle: f64, green_start: f64, green_end: f64, headway: f64) -> (MicroSim, LaneId) {
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
        let approach = g.add_link(a, b, 400.0, 1);
        let exit = g.add_link(b, c, 300.0, 1);
        let (inl, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
        g.connect(inl, out);
        // NCHRP 731's means, as traffic-design exports them; here only a test input.
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        sim.add_stop_line(StopLine { lane: inl, cycle, offset: 0.0, green_start, green_end });
        sim.add_source(Source { lane: inl, headway, start: 0.0, route: Route::Path(vec![inl, out]) });
        (sim, inl)
    }

    #[test]
    fn red_holds_the_queue_and_only_vehicles_that_cannot_stop_go_through() {
        let (mut sim, _) = junction(60.0, 30.0, 2.5);
        sim.run_until(900.0);
        let log = sim.log();
        assert!(log.min_gap > 0.0, "min gap {}", log.min_gap);
        assert!(log.crossings.len() > 100);
        for c in log.crossings.iter().filter(|c| c.on_red) {
            // A vehicle that goes at red is one already too close to stop at b: it crosses
            // within a few seconds of the change.
            let into_red = (c.t - 30.0).rem_euclid(60.0);
            assert!(into_red < 4.0, "vehicle {} crossed {into_red:.2} s into red", c.vehicle);
        }
        assert_eq!(log.inserted, log.exited + sim.vehicles().len());
    }

    #[test]
    fn a_vehicle_alone_on_the_approach_stops_at_the_line_and_leaves_on_green() {
        // Red from 0 to 30 s: the one vehicle reaches the line before the green.
        let (mut sim, inl) = junction_from(60.0, 30.0, 60.0, 1e9);
        sim.run_until(29.0);
        let v = &sim.vehicles()[0];
        assert_eq!(v.lane, inl);
        // IDM closes on a standstill asymptotically, so the vehicle is still creeping.
        assert!(v.v < 0.2, "speed {}", v.v);
        let left = sim.graph().lane_length(inl) - v.s;
        assert!(left > 0.0 && left < lankershim().s0 + 0.5, "stopped {left} m short of the line");
        sim.run_until(120.0);
        assert_eq!(sim.log().exited, 1);
        assert!(!sim.log().crossings[0].on_red);
    }

    #[test]
    fn a_start_delay_holds_a_standing_vehicle_after_the_green() {
        // Red from 0 to 30 s; the one vehicle stands at the line by then.
        let moved_off = |delay| {
            let (mut sim, _) = junction_from(60.0, 30.0, 60.0, 1e9);
            sim.set_start_delay(delay, 0.5);
            sim.run_until(30.0);
            while sim.vehicles()[0].v < 0.5 {
                sim.step();
            }
            sim.time() - 30.0
        };
        let (none, held) = (moved_off(0.0), moved_off(1.5));
        assert!((held - none - 1.5).abs() < 0.1, "{none:.2} s against {held:.2} s");
    }

    /// One vehicle at 20 m/s, 75 m short of a line that turns red at 1 s.
    fn decide_at_75_m(stop: StopDecision) -> bool {
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
        let (approach, exit) = (g.add_link(a, b, 400.0, 1), g.add_link(b, c, 300.0, 1));
        let (inl, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
        g.connect(inl, out);
        let mut sim = MicroSim::new(g, lankershim(), 0.05, stop);
        sim.add_stop_line(StopLine { lane: inl, cycle: 1e9, offset: 0.0, green_start: 0.0, green_end: 1.0 });
        sim.place(inl, 400.0 - 75.0 - 20.0, 20.0, Route::Path(vec![inl, out]));
        sim.run_until(30.0);
        sim.log().exited == 0
    }

    #[test]
    fn the_reaction_distance_counts_in_the_stop_decision() {
        // x_c at 20 m/s: 65 m at 3.07 m/s² alone, 85 m with a 1 s reaction.
        let at = |reaction| StopDecision { reaction, deceleration: 3.07 };
        assert!((at(1.0).stopping_distance(20.0) - 85.15).abs() < 0.01);
        assert!(decide_at_75_m(at(0.0)), "65 m < 75 m: it stops");
        assert!(!decide_at_75_m(at(1.0)), "85 m > 75 m: it goes");
    }

    #[test]
    fn a_stop_line_window_may_wrap_past_the_end_of_its_cycle() {
        let l = StopLine { lane: LaneId(0), cycle: 60.0, offset: 10.0, green_start: 50.0, green_end: 20.0 };
        assert!(l.is_green(5.0)); // 55 s into the cycle
        assert!(l.is_green(25.0)); // 15 s
        assert!(!l.is_green(40.0)); // 30 s
    }
}
