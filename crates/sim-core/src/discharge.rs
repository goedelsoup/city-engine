//! Queue discharge at a stop line, measured from trajectories as a field count of queue
//! discharge measures it: find each queue's head, take the leading run of cars that stood
//! behind it and moved off in turn, and time them rear to rear over the line.
//!
//! An observer watches one approach lane and the lane past its line, which meet with no
//! connector length between them. It reads every vehicle after each step and judges the queues
//! once the run is over. It knows nothing of signals: a queue begins wherever a head stands at
//! the line, through a red or a blocked junction alike. A car behind a head belongs to that
//! head's queue, however near the line it stood: it heads no queue of its own until it has moved
//! off and stood again.

use std::collections::HashMap;

use crate::micro::MicroSim;
use crate::network::LaneId;

/// What makes a queue and which of its cars count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DischargeRules {
    /// Position in the queue, from 1 at the head, whose headway is the first counted.
    pub first_position: usize,
    /// A queue counts only with at least this many cars in its run.
    pub min_cars: usize,
    /// A head stands at least this long, s ...
    pub head_standing_time: f64,
    /// ... with its front within this distance of the line, m.
    pub head_distance: f64,
    /// A car counts only if it moved off within this time of the car ahead, s.
    pub move_off_within: f64,
    /// A car that stands within this time of its rear crossing the line is dropped, with every
    /// car behind it, s.
    pub held_past_line_window: f64,
    /// A car stands below this speed, m/s.
    pub standing_speed: f64,
}

#[derive(Debug, Clone, Default)]
struct Track {
    /// Start of its current standing spell, while it stands.
    standing_since: Option<f64>,
    /// Whether it has stood on the approach.
    stood: bool,
    /// Whether it has stood at the line long enough, and near enough, to head a queue.
    head_ready: bool,
    /// Whether it stands in a queue behind a head that has moved off, until it moves off itself.
    queued: bool,
    /// The last time it moved off from standing on the approach.
    moved_off: Option<f64>,
    /// The time, its rear's distance past the line, m, and its speed at the last observation.
    rear: Option<(f64, f64, f64)>,
    /// When its rear crossed the line, and its speed then.
    rear_crossed: Option<(f64, f64)>,
    /// When its front crossed the line, and its speed then.
    front_crossed: Option<(f64, f64)>,
    /// Whether it stood within the window after crossing.
    held_past_line: bool,
}

#[derive(Debug, Clone)]
struct Queue {
    /// The head, then the cars behind it on the approach when it moved off, in order, each
    /// with whether it had stood there by then.
    cars: Vec<(u64, bool)>,
}

pub struct DischargeObserver {
    rules: DischargeRules,
    approach: LaneId,
    exit: LaneId,
    /// Length of the approach, so of the distance from its upstream end to the line, m.
    line: f64,
    tracks: HashMap<u64, Track>,
    queues: Vec<Queue>,
}

impl DischargeObserver {
    /// Watches `approach`, whose line is at its downstream end, and `exit`, the lane past it.
    pub fn new(sim: &MicroSim, approach: LaneId, exit: LaneId, rules: DischargeRules) -> Self {
        assert!(sim.graph().successors(approach).contains(&exit), "the exit lane leaves the approach's line");
        assert!(rules.first_position >= 2, "a headway needs a car ahead");
        Self { rules, approach, exit, line: sim.graph().lane_length(approach), tracks: HashMap::new(), queues: Vec::new() }
    }

    /// Reads every vehicle on the two lanes; call it after each step.
    pub fn observe(&mut self, sim: &MicroSim) {
        let t = sim.time();
        let r = self.rules;
        let mut on_approach: Vec<(f64, u64)> = Vec::new();
        let mut heads_off = Vec::new();
        for veh in sim.vehicles() {
            // Each vehicle's rear by its own length: a heavy vehicle's is longer than the run's.
            let length = veh.driver().length;
            let rear = if veh.lane == self.approach {
                veh.s - self.line - length
            } else if veh.lane == self.exit {
                veh.s - length
            } else {
                continue;
            };
            let tr = self.tracks.entry(veh.id).or_default();
            let standing = veh.v < r.standing_speed;
            if veh.lane == self.approach {
                on_approach.push((veh.s, veh.id));
                match (standing, tr.standing_since) {
                    (true, None) => tr.standing_since = Some(t),
                    (true, Some(since)) => {
                        if !tr.queued && t - since >= r.head_standing_time - 1e-9 && self.line - veh.s <= r.head_distance {
                            tr.head_ready = true;
                        }
                    }
                    (false, Some(_)) => {
                        tr.standing_since = None;
                        tr.moved_off = Some(t);
                        tr.queued = false;
                        if std::mem::take(&mut tr.head_ready) {
                            heads_off.push(veh.id);
                        }
                    }
                    (false, None) => {}
                }
                tr.stood |= standing;
            }
            if let Some((t0, x0, v0)) = tr.rear {
                // The rear crosses where it reaches 0, the front where the rear reaches -length.
                let cross = |at: f64| {
                    (x0 < at && rear >= at).then(|| {
                        let f = (at - x0) / (rear - x0);
                        (t0 + (t - t0) * f, v0 + (veh.v - v0) * f)
                    })
                };
                if tr.rear_crossed.is_none() {
                    tr.rear_crossed = cross(0.0);
                }
                if tr.front_crossed.is_none() {
                    tr.front_crossed = cross(-length);
                }
            }
            if let Some((tc, _)) = tr.rear_crossed {
                if standing && t - tc <= r.held_past_line_window {
                    tr.held_past_line = true;
                }
            }
            tr.rear = Some((t, rear, veh.v));
        }
        on_approach.sort_by(|a, b| b.0.total_cmp(&a.0));
        // Heads from the line back, so that a car behind one that moved off this same step is
        // that head's queue's and heads none itself.
        heads_off.sort_by_key(|id| on_approach.iter().position(|(_, i)| i == id));
        for head in heads_off {
            if self.tracks[&head].queued {
                continue;
            }
            let behind: Vec<u64> = on_approach.iter().skip_while(|(_, id)| *id != head).map(|&(_, id)| id).collect();
            let cars = behind.iter().map(|&id| (id, id == head || self.tracks[&id].stood)).collect();
            for &id in &behind[1..] {
                let tr = self.tracks.get_mut(&id).expect("every car on the approach is tracked");
                tr.queued = true;
                tr.head_ready = false;
            }
            self.queues.push(Queue { cars });
        }
    }

    /// The counted headways of each queue that has a run long enough, s: from
    /// `first_position` on, each car's rear crossing minus the car ahead's.
    pub fn headways(&self) -> Vec<Vec<f64>> {
        let skip = self.rules.first_position - 2;
        self.runs().iter().map(|run| run.windows(2).skip(skip).map(|w| w[1].0 - w[0].0).collect()).collect()
    }

    /// The mean headway at each position, from 2 at the car behind the head, over the queues
    /// that count, with how many headways each mean has.
    pub fn headways_by_position(&self) -> Vec<(f64, usize)> {
        let mut sums: Vec<(f64, usize)> = Vec::new();
        for run in self.runs() {
            for (k, w) in run.windows(2).enumerate() {
                if sums.len() <= k {
                    sums.push((0.0, 0));
                }
                sums[k].0 += w[1].0 - w[0].0;
                sums[k].1 += 1;
            }
        }
        sums.into_iter().map(|(s, n)| (s / n as f64, n)).collect()
    }

    /// The speed at which each counted car's rear crossed the line, from `first_position` on,
    /// m/s.
    pub fn crossing_speeds(&self) -> Vec<f64> {
        let skip = self.rules.first_position - 1;
        self.runs().iter().flat_map(|run| run.iter().skip(skip).map(|c| c.1)).collect()
    }

    /// The speed at which each counted car's front crossed the line, from `first_position` on,
    /// m/s, as a field count that times fronts at the line measures it.
    pub fn front_crossing_speeds(&self) -> Vec<f64> {
        let skip = self.rules.first_position - 1;
        self.runs().iter().flat_map(|run| run.iter().skip(skip).map(|c| c.3)).collect()
    }

    /// Each counted queue's cars from `first_position` on: the position, from 1 at the head,
    /// the rear-to-rear headway behind the car ahead, s, and the speed at which the front
    /// crossed the line, m/s. The headways are `headways`'s and the speeds
    /// `front_crossing_speeds`'s, kept together by queue and position.
    pub fn counted(&self) -> Vec<Vec<(usize, f64, f64)>> {
        let first = self.rules.first_position;
        self.runs()
            .iter()
            .map(|run| run.windows(2).enumerate().skip(first - 2).map(|(k, w)| (k + 2, w[1].0 - w[0].0, w[1].3)).collect())
            .collect()
    }

    /// How long after the car ahead each counted car moved off, from the car behind the head,
    /// s. A car moves off as it passes the standing speed, as the finding times it.
    pub fn move_off_intervals(&self) -> Vec<f64> {
        self.runs().iter().flat_map(|run| run.windows(2).map(|w| w[1].2 - w[0].2).collect::<Vec<_>>()).collect()
    }

    /// Each counted queue's run, from the head: the time and speed of each car's rear crossing,
    /// when it moved off, and the speed of its front crossing.
    fn runs(&self) -> Vec<Vec<(f64, f64, f64, f64)>> {
        let r = self.rules;
        let mut out = Vec::new();
        for q in &self.queues {
            let mut run: Vec<(f64, f64, f64, f64)> = Vec::new();
            let mut ahead_off = None;
            for &(id, stood) in &q.cars {
                let tr = &self.tracks[&id];
                let (Some(off), Some(crossed), Some(front)) = (tr.moved_off, tr.rear_crossed, tr.front_crossed) else { break };
                if !stood || tr.held_past_line {
                    break;
                }
                if let Some(prev) = ahead_off {
                    if off - prev > r.move_off_within {
                        break;
                    }
                }
                ahead_off = Some(off);
                run.push((crossed.0, crossed.1, off, front.1));
            }
            if run.len() >= r.min_cars.max(r.first_position) {
                out.push(run);
            }
        }
        out
    }

    /// The mean of every counted headway, pooled over queues, and how many there were.
    pub fn mean_headway(&self) -> Option<(f64, usize)> {
        let all: Vec<f64> = self.headways().into_iter().flatten().collect();
        (!all.is_empty()).then(|| (all.iter().sum::<f64>() / all.len() as f64, all.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idm::IdmParams;
    use crate::micro::{Route, Source, StopDecision, StopLine};
    use crate::network::LaneGraph;

    fn rules() -> DischargeRules {
        DischargeRules {
            first_position: 4,
            min_cars: 4,
            head_standing_time: 3.0,
            head_distance: 10.0,
            move_off_within: 5.0,
            held_past_line_window: 10.0,
            standing_speed: 0.5,
        }
    }

    /// A 400 m approach, its line green for the first 30 s of each 60 s, and a 300 m exit,
    /// fed every `headway` seconds, watched for an hour.
    fn watch(headway: f64) -> DischargeObserver {
        watch_with_exit(headway, 300.0, false)
    }

    fn watch_with_exit(headway: f64, exit_length: f64, exit_blocked: bool) -> DischargeObserver {
        let p = IdmParams { v0: 19.99, t: 1.114, a: 3.814, b: 1.086, delta: 4.0, s0: 2.983, s1: 0.0, length: 5.0 };
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([400.0 + exit_length, 0.0]));
        let (approach, exit) = (g.add_link(a, b, 400.0, 1), g.add_link(b, c, exit_length, 1));
        let (inl, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
        g.connect(inl, out);
        let mut sim = MicroSim::new(g, p, 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        sim.add_stop_line(StopLine { lane: inl, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 30.0, amber: 0.0, hold: None });
        if exit_blocked {
            sim.add_stop_line(StopLine { lane: out, cycle: 1e9, offset: 0.0, green_start: 0.0, green_end: 0.0, amber: 0.0, hold: None });
        }
        sim.add_source(Source { lane: inl, headway, start: 0.0, route: Route::Path(vec![inl, out]) });
        let mut obs = DischargeObserver::new(&sim, inl, out, rules());
        while sim.time() < 3600.0 {
            sim.step();
            obs.observe(&sim);
        }
        obs
    }

    #[test]
    fn an_oversaturated_approach_discharges_a_counted_queue_every_green() {
        let obs = watch(2.5);
        let queues = obs.headways();
        // A queue stands at every red's end but the first, which follows an empty green.
        assert!(queues.len() >= 58, "{} queues", queues.len());
        let (mean, n) = obs.mean_headway().unwrap();
        assert!(n > 500 && mean > 1.0 && mean < 3.0, "{mean} s over {n}");
        assert!(queues.iter().flatten().all(|&h| h > 0.0));
        // The positions pool to the same mean, and a crossing speed goes with every headway.
        let by_position = obs.headways_by_position();
        let (sum, m) = by_position[2..].iter().fold((0.0, 0), |(s, m), &(h, k)| (s + h * k as f64, m + k));
        assert_eq!(m, n);
        assert!((sum / m as f64 - mean).abs() < 1e-9);
        assert_eq!(obs.crossing_speeds().len(), n);
        // Cars still gather speed over the line, so each front crosses slower than its rear.
        let fronts = obs.front_crossing_speeds();
        assert_eq!(fronts.len(), n);
        assert!(fronts.iter().zip(obs.crossing_speeds()).all(|(&f, r)| f > 0.0 && f < r), "{fronts:?}");
        // Each car behind a head moved off after the car ahead, and within the window.
        let offs = obs.move_off_intervals();
        assert_eq!(offs.len(), by_position.iter().map(|&(_, k)| k).sum::<usize>());
        assert!(offs.iter().all(|&d| d > 0.0 && d <= rules().move_off_within));
    }

    #[test]
    fn the_counted_cars_carry_each_headway_with_its_position_and_front_crossing_speed() {
        let obs = watch(2.5);
        let counted = obs.counted();
        assert_eq!(counted.len(), obs.headways().len());
        for (queue, headways) in counted.iter().zip(obs.headways()) {
            assert_eq!(queue.len(), headways.len());
            assert!(queue.iter().zip(&headways).all(|(&(_, h, _), &k)| h == k));
            assert!(queue.iter().enumerate().all(|(i, &(position, _, _))| position == rules().first_position + i));
        }
        let speeds: Vec<f64> = counted.iter().flatten().map(|&(_, _, v)| v).collect();
        assert_eq!(speeds, obs.front_crossing_speeds());
    }

    #[test]
    fn a_car_behind_a_head_belongs_to_its_queue_and_heads_none_of_its_own() {
        // The second car in a standing queue has its front within the head distance of the line
        // and stands as long as the head: it is the head's queue's second car, not the head of a
        // second queue one position on. One queue a cycle, then, and no two heads moving off
        // within one cycle of each other.
        let obs = watch(2.5);
        let cycles: Vec<u64> =
            obs.queues.iter().map(|q| (obs.tracks[&q.cars[0].0].moved_off.expect("a head moved off") / 60.0).floor() as u64).collect();
        assert!(cycles.len() >= 58 && cycles.len() <= 60, "{} queues", cycles.len());
        assert!(cycles.windows(2).all(|w| w[1] > w[0]), "{cycles:?}");
        assert_eq!(obs.headways().len(), obs.queues.len());
        // Every queue's second car stood as the queue's own, within the head distance.
        assert!(obs.queues.iter().all(|q| q.cars.len() >= 4 && q.cars[1].1));
    }

    #[test]
    fn cars_that_never_queue_four_deep_give_no_headway() {
        // One car a minute: each stops at most alone at the line.
        assert_eq!(watch(60.0).mean_headway(), None);
    }

    #[test]
    fn a_car_held_up_past_the_line_is_dropped_with_the_cars_behind_it() {
        // The exit is 40 m to a line that never turns green, so the head of every queue that
        // gets across stands just past the line, and nothing behind it counts.
        assert!(watch(2.5).mean_headway().is_some());
        assert_eq!(watch_with_exit(2.5, 40.0, true).mean_headway(), None);
    }
}
