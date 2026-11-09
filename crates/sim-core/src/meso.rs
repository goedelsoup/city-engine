//! The meso tier (docs/decisions.md §2): a cell transmission model on the lane graph, loading
//! links and queues at a fixed step.
//!
//! Each link is cut into cells at least as long as the fastest wave travels in one step, so no
//! vehicle crosses a cell in a step. Each step a cell sends what its density can demand and the
//! next cell can take; flow and density are related by one flow–density curve per lane,
//! tabulated from a car-following model's uniform equilibrium. Vehicles are counted, not
//! followed: a cell holds a number of vehicles, split by the movement each will take out of the
//! link, and a vehicle entering a link is assigned a movement by the link's turning fractions.
//! Routes are not kept past a junction.
//!
//! A link's lanes fall into lane groups: lanes that serve a movement in common are one group,
//! so a turning lane that serves only its own movement is a group of its own. Each group has
//! its own density in every cell, and cells pass flow group by group, so vehicles queued in one
//! group do not slow another. Within a group vehicles keep their order. At a junction each
//! movement draws on its group's last-cell demand in proportion to the vehicles bound for it,
//! up to its own lanes' capacity while its stop line is open, so a held movement holds the
//! others in its group back by its share of that demand, and those in other groups not at all.
//! A link takes in vehicles split by its turning shares among its groups, so it takes no more
//! than its fullest group has room for its share of. A link that several movements and sources
//! feed shares what its first cell can take in proportion to what each offers.
//!
//! A stop line is open while it is green and, if the run has a stop decision, for as much of
//! the amber as the vehicles too near the line to stop take to reach it: δ + v/(2a), at the
//! speed v of the movement's group in its last cell. Without a stop decision amber counts as
//! red. A queue that stood at the line when it turned green and has not all crossed by the
//! amber is still gathering speed, and the shorter the green the slower it is near the line:
//! while vehicles of the movement that stood queued remain, the amber used is no more than
//! [`MesoSim::leaving_queue_amber`] gives, judging each vehicle at its own speed on the curve's
//! wave of a queue leaving.
//!
//! A movement may give way to others across its path. While any of those has a line that is
//! not red, or none, each of its lanes passes no more than Drew's capacity for a lane giving
//! way by its critical gap and turn headway (see [`GapAcceptance::capacity`]) to a stream of
//! what the movements it gives way to offer in the step; and never more than the curve's
//! capacity. A run may also charge each vehicle that crosses on it then the wait of a driver
//! with no one queued ahead for a gap in that stream, [Adams'
//! delay](GapAcceptance::adams_delay), taken off the cells as a start-up is, crossing once it
//! is over; a queue its capacity cannot pass is held in the cells, and while it holds one, no
//! vehicle crossing on it is charged, since none is a lone driver.
//!
//! A run may charge vehicles the time a car-following model takes to reach speed, which a
//! curve of equilibria does not: a vehicle crossing into a link from one whose last cell runs
//! at speed v, onto a first cell that runs at w, waits for the time the model loses
//! accelerating on an empty road from v rather than from w, and only then enters the first
//! cell, as it has room, without being let in again. It counts on the link meanwhile but in none of its
//! cells, since the model's cars spread over a longer way than a cell as they gather speed; so
//! a vehicle leaving a queue pays for its start and the queue still leaves at capacity.
//! Vehicles from sources, handed back, or taken into a held link pay nothing.
//!
//! A run may also charge a queue that stood at a red line for a head that moves off slower
//! than the cars behind it (see [`HeadLag`]): while vehicles that stood there remain, the line
//! passes less than capacity, so that the queue falls behind as a released queue of the
//! car-following model does behind such a head; macro's share of the cycle a movement is open
//! falls by the same. A lag taken against a queue leaving at capacity falls once the cars behind
//! the head cross closer than capacity, and is carried past it: while it falls, the queue leaves
//! its congested cells and crosses the line that much faster than capacity, and what crosses
//! beyond the next link's capacity waits off its cells as a start does.
//!
//! A link may be held: the run does not load it, because another tier drives it. A held link
//! takes in what its caller says it has room for, and what it takes is kept for the caller to
//! collect rather than put in cells; vehicles the caller hands back onto a link that is not
//! held wait to enter its first cell as a source's do.

use crate::assign::{ControlDelay, Crosswalk, PedestrianTurns};
use crate::idm::IdmParams;
use crate::micro::{StopDecision, StopLine};
use crate::network::{LaneGraph, LinkId};
use crate::yielding::GapAcceptance;

/// Equilibrium flow against density on one lane, tabulated.
#[derive(Debug, Clone, PartialEq)]
pub struct FlowDensity {
    /// Jam density, vehicles per metre.
    jam: f64,
    /// Density at capacity, vehicles per metre.
    critical: f64,
    /// Capacity, vehicles per second.
    capacity: f64,
    /// The fastest a wave travels either way, m/s.
    wave: f64,
    /// The speed on an empty road, m/s.
    free_speed: f64,
    /// Flow at `jam·i/(n−1)`, vehicles per second.
    flows: Vec<f64>,
}

impl FlowDensity {
    const SAMPLES: usize = 2001;

    /// IDM's uniform equilibrium: at density k each car keeps spacing 1/k and drives at the
    /// equilibrium speed for its gap, 1/k less its length. Jam density is one car per length
    /// plus jam distance.
    pub fn from_idm(p: &IdmParams) -> Self {
        let jam = 1.0 / (p.length + p.s0);
        let n = Self::SAMPLES;
        let flows: Vec<f64> = (0..n)
            .map(|i| {
                let k = jam * i as f64 / (n - 1) as f64;
                if i == 0 || i == n - 1 {
                    0.0
                } else {
                    k * p.equilibrium_speed(1.0 / k - p.length)
                }
            })
            .collect();
        let peak = (0..n).max_by(|&a, &b| flows[a].total_cmp(&flows[b])).unwrap();
        let step = jam / (n - 1) as f64;
        let wave = flows.windows(2).map(|w| ((w[1] - w[0]) / step).abs()).fold(0.0, f64::max);
        FlowDensity { jam, critical: peak as f64 * step, capacity: flows[peak], wave, free_speed: p.v0, flows }
    }

    pub fn jam(&self) -> f64 {
        self.jam
    }

    pub fn critical(&self) -> f64 {
        self.critical
    }

    pub fn capacity(&self) -> f64 {
        self.capacity
    }

    /// The speed on an empty road, m/s: the car-following model's desired speed.
    pub fn free_speed(&self) -> f64 {
        self.free_speed
    }

    /// The fastest a disturbance travels, upstream or down, m/s.
    pub fn wave(&self) -> f64 {
        self.wave
    }

    /// Equilibrium flow at density `k`, vehicles per second.
    pub fn flow(&self, k: f64) -> f64 {
        let x = (k / self.jam).clamp(0.0, 1.0) * (self.flows.len() - 1) as f64;
        let i = (x as usize).min(self.flows.len() - 2);
        self.flows[i] + (x - i as f64) * (self.flows[i + 1] - self.flows[i])
    }

    /// The density `x` m behind a line `g` s after a queue standing there at jam density began
    /// to leave: the curve's rarefaction wave, on which each density lies where its wave speed
    /// q′(k) carries it in that time, x = −q′(k)·g; jam beyond the wave's reach, and at the line
    /// the critical density.
    pub fn leaving_queue(&self, x: f64, g: f64) -> f64 {
        let slope = |k: f64| {
            let h = self.jam / (self.flows.len() - 1) as f64;
            (self.flow(k + h) - self.flow(k - h)) / (2.0 * h)
        };
        let target = -x / g.max(1e-9);
        let (mut lo, mut hi) = (self.critical, self.jam);
        if slope(hi) >= target {
            return self.jam;
        }
        for _ in 0..50 {
            let mid = 0.5 * (lo + hi);
            if slope(mid) > target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    }

    /// Seconds of capacity flow in the vehicles that `stop` lets go when the amber comes `g` s
    /// after a queue standing at jam density began to leave: those on its
    /// [wave](Self::leaving_queue) within the stopping distance at their own speed there.
    pub fn leaving_queue_amber(&self, stop: &StopDecision, g: f64) -> f64 {
        let (mut x, mut n, dx) = (0.0, 0.0, 0.01);
        while x < 200.0 {
            let k = self.leaving_queue(x + 0.5 * dx, g);
            if x > stop.stopping_distance(self.flow(k) / k) {
                break;
            }
            (x, n) = (x + dx, n + k * dx);
        }
        n / self.capacity
    }

    /// What a cell at density `k` can send: its flow while uncongested, capacity once past it.
    pub fn demand(&self, k: f64) -> f64 {
        if k <= self.critical {
            self.flow(k)
        } else {
            self.capacity
        }
    }

    /// What a cell at density `k` can take: capacity while uncongested, its flow once past it.
    pub fn supply(&self, k: f64) -> f64 {
        if k >= self.critical {
            self.flow(k)
        } else {
            self.capacity
        }
    }
}

/// The seconds a car-following model loses, against driving at its desired speed, accelerating
/// on an empty road from a speed, tabulated.
#[derive(Debug, Clone, PartialEq)]
pub struct StartUp {
    /// The desired speed, m/s.
    v0: f64,
    /// Seconds lost from `v0·i/(n−1)`.
    lost: Vec<f64>,
}

impl StartUp {
    const SAMPLES: usize = 401;
    const STEP: f64 = 1e-3;

    /// IDM on an empty road, from rest until within 1e-6 of v0: the time lost from speed v is
    /// ∫(1 − v(t)/v0) dt from the moment the car reaches v.
    pub fn from_idm(p: &IdmParams) -> Self {
        // (speed, seconds lost from then on) along the run from rest, then read off by speed.
        let mut run = vec![(0.0, 0.0)];
        let mut v = 0.0;
        while v < p.v0 * (1.0 - 1e-6) {
            v += p.acceleration(v, f64::INFINITY, v) * Self::STEP;
            run.push((v.min(p.v0), 0.0));
        }
        let mut after = 0.0;
        for i in (0..run.len()).rev() {
            run[i].1 = after;
            after += (1.0 - run[i].0 / p.v0) * Self::STEP;
        }
        let n = Self::SAMPLES;
        let lost = (0..n)
            .map(|i| {
                let v = p.v0 * i as f64 / (n - 1) as f64;
                run[run.partition_point(|r| r.0 < v).min(run.len() - 1)].1
            })
            .collect();
        StartUp { v0: p.v0, lost }
    }

    /// This table with, at each speed, what IDM set `p` loses against v0 slowing from v0 to that
    /// speed on an empty road behind something standing, from so far back that the stand slows
    /// it by less than 1e-6 of a at first: the time lost from v0 is ∫(1 − v(t)/v0) dt up to the
    /// moment the car comes down to v. IDM only creeps up to a stand, so the run ends at the
    /// table's first speed above rest, and a stand is charged what reaching that speed loses;
    /// the creep after is standing, which the cells charge. A start charged from it charges
    /// too the slowing that came before the car stood or slowed to that speed.
    pub fn with_slowing(mut self, p: &IdmParams) -> Self {
        let n = self.lost.len();
        let run = Self::slowing(p, n);
        for (i, l) in self.lost.iter_mut().enumerate() {
            let v = p.v0 * i as f64 / (n - 1) as f64;
            // The first moment the car is down to v.
            *l += run[run.partition_point(|r| r.0 > v).min(run.len() - 1)].1;
        }
        self
    }

    /// What IDM set `p` loses against v0 slowing to a stand, as [`with_slowing`](Self::with_slowing)
    /// charges a start from rest on top of the start.
    pub fn slowing_to_a_stand(p: &IdmParams) -> f64 {
        Self::slowing(p, Self::SAMPLES).last().unwrap().1
    }

    /// What IDM set `p` loses against v0 on the same run down to a stand until it is within
    /// `gap` m of the stand: the slowing a vehicle does more than `gap` m behind a queue.
    pub fn slowing_back_from(p: &IdmParams, gap: f64) -> f64 {
        let run = Self::slowing(p, Self::SAMPLES);
        run[run.partition_point(|r| r.2 > gap).saturating_sub(1)].1
    }

    /// (speed, seconds lost until then, gap to the stand) along the run down from v0 behind a
    /// stand, to the first speed above rest of a table of `n` samples, stepped as the table is.
    fn slowing(p: &IdmParams, n: usize) -> Vec<(f64, f64, f64)> {
        let ahead = p.desired_gap(p.v0, p.v0) / 1e-3;
        let (mut v, mut x, mut lost) = (p.v0, 0.0, 0.0);
        let mut run = vec![(v, 0.0, ahead)];
        while v > p.v0 / (n - 1) as f64 {
            v = (v + p.acceleration(v, ahead - x, 0.0) * Self::STEP).max(0.0);
            x += v * Self::STEP;
            lost += (1.0 - v / p.v0) * Self::STEP;
            run.push((v, lost, ahead - x));
        }
        run
    }

    /// Seconds lost accelerating from `v` to the desired speed.
    pub fn lost(&self, v: f64) -> f64 {
        let x = (v / self.v0).clamp(0.0, 1.0) * (self.lost.len() - 1) as f64;
        let i = (x as usize).min(self.lost.len() - 2);
        self.lost[i] + (x - i as f64) * (self.lost[i + 1] - self.lost[i])
    }
}

/// When each of `cars` cars crosses a line, in seconds after they move off together from
/// standing s0 apart, the head's front at the line: the head by `head_a` on an empty road and
/// each car behind following the one ahead by `p`, stepped by `step` s as micro steps, ballistic.
pub fn released_queue(p: &IdmParams, head_a: f64, cars: usize, step: f64) -> Vec<f64> {
    released_queue_from(p, head_a, cars, step, 0.0)
}

/// A [released queue](released_queue) whose head's front stands `back` m short of the line.
pub fn released_queue_from(p: &IdmParams, head_a: f64, cars: usize, step: f64, back: f64) -> Vec<f64> {
    let n = cars;
    let mut x: Vec<f64> = (0..n).map(|i| -back - (i as f64) * (p.s0 + p.length)).collect();
    let (mut v, mut acc) = (vec![0.0; n], vec![0.0; n]);
    let mut crossed = vec![0.0; n];
    let mut t = 0.0;
    while x[n - 1] < 0.0 {
        acc[0] = IdmParams { a: head_a, ..*p }.acceleration(v[0], f64::INFINITY, v[0]);
        for i in 1..n {
            acc[i] = p.acceleration(v[i], (x[i - 1] - x[i] - p.length).max(1e-3), v[i - 1]);
        }
        for i in 0..n {
            let nv = v[i] + acc[i] * step;
            let before = x[i];
            if nv < 0.0 {
                x[i] += -v[i] * v[i] / (2.0 * acc[i]);
                v[i] = 0.0;
            } else {
                x[i] += 0.5 * (v[i] + nv) * step;
                v[i] = nv;
            }
            if before < 0.0 && x[i] >= 0.0 {
                crossed[i] = t + step * -before / (x[i] - before);
            }
        }
        t += step;
    }
    crossed
}

/// What a queue's head moving off slower than the cars behind it costs a released queue: how
/// much later each car crosses the line than when every car moves off by the set's a, against
/// when it crosses in that run, tabulated; or, [against capacity](Self::against_capacity), than
/// a queue leaving at the curve's capacity.
#[derive(Debug, Clone, PartialEq)]
pub struct HeadLag {
    /// (seconds after the queue began to leave that a car crosses when every car moves off by
    /// the set's a, seconds later it crosses when the head moves off by the slower a).
    lags: Vec<(f64, f64)>,
    /// Whether a line carries the lag's fall past capacity.
    past_capacity: bool,
}

impl HeadLag {
    const CARS: usize = 60;
    const STEP: f64 = 1e-3;

    /// A [released queue](released_queue) whose head moves off by `free_a`, against one whose
    /// head moves off by the set's a.
    pub fn from_idm(p: &IdmParams, free_a: f64) -> Self {
        let (slow, set) = (released_queue(p, free_a, Self::CARS, Self::STEP), released_queue(p, p.a, Self::CARS, Self::STEP));
        HeadLag { lags: set.iter().zip(&slow).map(|(&s, &f)| (s, f - s)).collect(), past_capacity: false }
    }

    /// As [`from_idm`](Self::from_idm), but the queue whose head moves off by `free_a` stands
    /// as micro's does at a red line, its head's front s0 short of it, against one at the line
    /// whose head moves off by the set's a; the head's own lag is the time it takes to reach
    /// the line, and the lag can fall while the cars behind it close up.
    pub fn from_standing_idm(p: &IdmParams, free_a: f64) -> Self {
        let slow = released_queue_from(p, free_a, Self::CARS, Self::STEP, p.s0);
        let set = released_queue(p, p.a, Self::CARS, Self::STEP);
        HeadLag { lags: set.iter().zip(&slow).map(|(&s, &f)| (s, f - s)).collect(), past_capacity: false }
    }

    /// A [released queue](released_queue) whose head moves off by `free_a`, against a queue
    /// leaving at `capacity`, vehicles a second, from when it began to leave, its k-th car
    /// crossing once k have: what a slower head and the cars behind it closing up put on a queue
    /// against the curve's capacity, which a curve of equilibria lets a queue leave at. The lag
    /// rises while the head gathers speed and falls while the cars behind it cross closer than
    /// capacity, and a line carries its fall past capacity.
    pub fn against_capacity(p: &IdmParams, free_a: f64, capacity: f64) -> Self {
        let slow = released_queue(p, free_a, Self::CARS, Self::STEP);
        let lags = slow.iter().enumerate().map(|(k, &f)| (k as f64 / capacity, f - k as f64 / capacity)).collect();
        HeadLag { lags, past_capacity: true }
    }

    /// Whether a line carries the lag's fall past capacity, as one taken
    /// [against capacity](Self::against_capacity) is carried.
    pub fn past_capacity(&self) -> bool {
        self.past_capacity
    }

    /// The lag never falling: at each car, the most any car up to it lags.
    pub fn rising(mut self) -> Self {
        let mut most = f64::NEG_INFINITY;
        for l in &mut self.lags {
            most = most.max(l.1);
            l.1 = most;
        }
        self
    }

    /// Seconds later than when every car moves off by the set's a that the car crossing `t` s
    /// after the queue began to leave crosses; past the last car tabulated, the last car's.
    pub fn at(&self, t: f64) -> f64 {
        let i = self.lags.partition_point(|l| l.0 < t);
        match (i, self.lags.get(i)) {
            (0, _) => self.lags[0].1,
            (_, None) => self.lags[i - 1].1,
            (_, Some(&(t1, l1))) => {
                let (t0, l0) = self.lags[i - 1];
                l0 + (t - t0) / (t1 - t0) * (l1 - l0)
            }
        }
    }

    /// Seconds of a green `t` s old that the lag has taken from it: the lag, or all of it while
    /// the lag is longer than the green so far.
    pub fn held_by(&self, t: f64) -> f64 {
        t.min(self.at(t))
    }
}

/// A way out of a link into the next, across their junction.
#[derive(Debug, Clone, PartialEq)]
pub struct Movement {
    pub to: LinkId,
    /// Lanes of the link that connect to `to`, each once however many of `to`'s lanes it
    /// connects to; the movement's capacity is theirs. A lane that serves two movements counts
    /// toward each.
    pub lanes: usize,
    /// The line its lanes stop at; none means it is never held.
    pub signal: Option<StopLine>,
    /// The movements it gives way to, if any, and how.
    pub yields: Option<Yield>,
}

/// Movements across a movement's path that it gives way to, as (link, link it goes on to),
/// and the headways it gives way by.
#[derive(Debug, Clone, PartialEq)]
pub struct Yield {
    pub to: Vec<(LinkId, LinkId)>,
    pub gap: GapAcceptance,
}

/// Feeds a link from off the network at one vehicle every `headway` seconds from `start`, as a
/// steady flow; an infinite headway sends nothing. What its first cell cannot take waits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Source {
    pub link: LinkId,
    pub headway: f64,
    pub start: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Log {
    /// Vehicles that have entered the network from its sources.
    pub entered: f64,
    /// Vehicles that have left it, off a link with no way on or at a sink.
    pub exited: f64,
    /// Vehicles taken into held links.
    pub handed_out: f64,
    /// Vehicles handed back that have entered a first cell.
    pub handed_in: f64,
    /// Vehicles on the network, summed over every step, times the step: s.
    pub vehicle_seconds: f64,
    /// The highest density any cell has held, as a share of jam density.
    pub peak_occupancy: f64,
    /// Metres driven on each link, summed over vehicles, by link id: a cell's length for each
    /// vehicle leaving it, so that one crossing the whole link counts its length.
    pub link_metres: Vec<f64>,
    /// Vehicles each movement has sent on, by link id and the movement's index on it.
    pub movement_sent: Vec<Vec<f64>>,
}

impl Log {
    /// The mean speed of its vehicles over the run, m/s: the metres they drove over the
    /// seconds they spent on the network; 0 before any.
    pub fn mean_speed(&self) -> f64 {
        if self.vehicle_seconds > 0.0 {
            self.link_metres.iter().sum::<f64>() / self.vehicle_seconds
        } else {
            0.0
        }
    }
}

/// Lanes of a link that serve a movement in common, and the movements they serve.
#[derive(Debug, Clone)]
struct Group {
    lanes: f64,
    classes: Vec<usize>,
}

/// A link's cells, each its vehicles by movement, held end to end in one run so that a link's
/// cells are read together.
#[derive(Debug, Clone, Default)]
struct Cells {
    v: Vec<f64>,
    classes: usize,
}

impl Cells {
    fn len(&self) -> usize {
        self.v.len() / self.classes
    }

    fn iter(&self) -> std::slice::Chunks<'_, f64> {
        self.v.chunks(self.classes)
    }

    fn first(&self) -> Option<&[f64]> {
        self.iter().next()
    }

    fn last(&self) -> Option<&[f64]> {
        self.iter().next_back()
    }

    fn last_mut(&mut self) -> Option<&mut [f64]> {
        self.v.chunks_mut(self.classes).next_back()
    }
}

impl std::ops::Index<usize> for Cells {
    type Output = [f64];

    fn index(&self, c: usize) -> &[f64] {
        &self.v[c * self.classes..(c + 1) * self.classes]
    }
}

impl std::ops::IndexMut<usize> for Cells {
    fn index_mut(&mut self, c: usize) -> &mut [f64] {
        &mut self.v[c * self.classes..(c + 1) * self.classes]
    }
}

impl<'a> IntoIterator for &'a Cells {
    type Item = &'a [f64];
    type IntoIter = std::slice::Chunks<'a, f64>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut Cells {
    type Item = &'a mut [f64];
    type IntoIter = std::slice::ChunksMut<'a, f64>;

    fn into_iter(self) -> Self::IntoIter {
        self.v.chunks_mut(self.classes)
    }
}

#[derive(Debug, Clone)]
struct LinkState {
    lanes: f64,
    cell_length: f64,
    /// The curve its cells load by, by index into the run's curves.
    curve: usize,
    movements: Vec<Movement>,
    /// The link's lane groups; one, of every lane, when the link has no way on.
    groups: Vec<Group>,
    /// Share of entering vehicles bound for each movement; empty until set. With a sink, the
    /// shares of those that stay on.
    turns: Vec<f64>,
    /// Share of entering vehicles that leave the network as they enter, if the link is a sink.
    sink: Option<f64>,
    /// Whether the link is closed to vehicles: no route enters it.
    closed: bool,
    held: bool,
    /// Vehicles a held link can take this step.
    room: f64,
}

#[derive(Clone)]
pub struct MesoSim {
    graph: LaneGraph,
    /// The curves links load by: the run's first, and any a link is given of its own after.
    curves: Vec<FlowDensity>,
    dt: f64,
    time: f64,
    links: Vec<LinkState>,
    /// Each link's vehicles, by link id, kept apart from the rest of its state so that a step
    /// takes on what it leaves of them all at once.
    now: Vec<Moved>,
    sources: Vec<(Source, f64)>,
    /// What every source's rate is multiplied by.
    demand: f64,
    /// How vehicles judge whether they can stop at a line that is no longer green; none, and
    /// amber counts as red.
    stop: Option<StopDecision>,
    /// What a vehicle crossing into a link is charged for reaching speed; none, and nothing.
    start_up: Option<StartUp>,
    /// What a queue's head moving off slower than the cars behind it costs the queue; none,
    /// and nothing.
    head_lag: Option<HeadLag>,
    /// Seconds charged, beside its start, each vehicle that stood queued at a red line as it
    /// crosses on.
    stood_slowing: f64,
    /// Seconds charged each vehicle crossing onto each link while a queue stands in its cells
    /// ahead of the first; empty, and none.
    approach_slowing: Vec<f64>,
    /// Whether a vehicle crossing on a movement that gives way is charged Adams' delay at the
    /// opposing flow it crosses.
    giving_way_delay: bool,
    /// The control delay an assignment over the movements charges at each line, or none.
    control_delay: Option<ControlDelay>,
    /// The pedestrian adjustment an assignment prices turns across a crosswalk with, or none,
    /// and the crosswalk over each link's start.
    pedestrian_turns: Option<PedestrianTurns>,
    crosswalks: Vec<Option<Crosswalk>>,
    /// Whether the crossing over each link's start and over its end is in use; a movement
    /// over one in use is held.
    walked: Vec<[bool; 2]>,
    /// When each of those crossings last ceased to be in use, and whether a queue standing at
    /// a line is held back by the head lag from then, as from a green's start.
    walk_cleared: Vec<[f64; 2]>,
    lag_after_walkers: bool,
    /// Whether a movement that gives way passes nothing while a movement it gives way to
    /// discharges a queue.
    queue_clears_first: bool,
    /// Seconds of amber a queue leaving at the start of a green of each length uses.
    leaving_amber: Vec<(usize, f64, f64)>,
    /// Whether a line has been added since the last step, whose green's length may be new.
    lines_added: bool,
    log: Log,
    /// The order offers into each link are gathered in; none once a yield or a source is set,
    /// until the next step works it out again.
    feeds: Option<Feeds>,
    /// What a step works out afresh, kept between steps so that it need not allocate.
    scratch: Scratch,
    /// Vehicles on the network as the last step left them; none once a hold or a release has
    /// changed them since, as a lens moving holds or releases many links at once.
    on: Option<f64>,
    /// How many links, in order, each of the next step's three passes has been worked out for
    /// ahead of it, and what has changed on each link since; see [`work_ahead`](Self::work_ahead).
    ahead: [usize; 3],
    touched: Vec<u8>,
}

/// A step's working figures, refilled each step: each link's own, what each link takes in, and
/// what the step leaves of each link's vehicles and of its totals in the log, until the step
/// takes them on.
#[derive(Debug, Clone, Default)]
struct Scratch {
    links: Vec<LinkScratch>,
    intake: Vec<Intake>,
    next: Vec<Moved>,
    metres: Vec<f64>,
    sent: Vec<Vec<f64>>,
    tally: Vec<Tally>,
    /// Which links the step works out each of its three passes for itself.
    redo: [Vec<bool>; 3],
}

/// The order offers into each link are gathered in, so that what a link takes in can be worked
/// out by that link alone and sums the same however the step is spread.
#[derive(Debug, Clone)]
struct Feeds {
    /// The movements into each link, as (link, movement): those that do not give way in link
    /// order, then those that do.
    into: Vec<Vec<(usize, usize)>>,
    /// Where each link's movements are in `into` of the links they go to.
    at: Vec<Vec<usize>>,
    /// The movements each in `into` gives way to, as (link, movement); none for one that does
    /// not give way.
    opposed: Vec<Vec<Vec<(usize, usize)>>>,
    /// The sources onto each link, by index.
    sources: Vec<Vec<usize>>,
    /// The links whose movements that give way give way to each link's.
    opposing: Vec<Vec<usize>>,
}

impl Feeds {
    fn new(links: &[LinkState], sources: &[(Source, f64)]) -> Self {
        let mut into = vec![Vec::new(); links.len()];
        let mut opposed = vec![Vec::new(); links.len()];
        let mut at: Vec<Vec<usize>> = links.iter().map(|l| vec![0; l.movements.len()]).collect();
        for yielding in [false, true] {
            for (i, l) in links.iter().enumerate() {
                for &m in l.groups.iter().flat_map(|g| &g.classes) {
                    let Some(mv) = l.movements.get(m) else { continue };
                    if mv.yields.is_some() == yielding {
                        at[i][m] = into[mv.to.0].len();
                        into[mv.to.0].push((i, m));
                        let movement = |&(l, to): &(LinkId, LinkId)| (l.0, links[l.0].movements.iter().position(|o| o.to == to).unwrap());
                        opposed[mv.to.0].push(mv.yields.as_ref().map_or(Vec::new(), |y| y.to.iter().map(movement).collect()));
                    }
                }
            }
        }
        let mut onto = vec![Vec::new(); links.len()];
        for (k, (s, _)) in sources.iter().enumerate() {
            onto[s.link.0].push(k);
        }
        let mut opposing = vec![Vec::new(); links.len()];
        for (j, opposed) in opposed.iter().enumerate() {
            for &(o, _) in opposed.iter().flatten() {
                if !opposing[o].contains(&j) {
                    opposing[o].push(j);
                }
            }
        }
        Feeds { into, at, opposed, sources: onto, opposing }
    }
}

/// What one link takes into its first cell in a step, worked out by that link.
#[derive(Debug, Clone, Default)]
struct Intake {
    /// Offers into the first cell, with the place in [`Feeds::into`] of the movement each comes
    /// from, if one, in the order gathered.
    offers: Vec<(usize, Offer)>,
    /// What each movement into the link sends, by its place in [`Feeds::into`].
    flows: Vec<f64>,
    /// What enters the first cell, and what crosses onto the link on a run that charges for
    /// reaching speed or giving way, when it has reached speed and when it crosses, with the
    /// place in [`Feeds::into`] of the movement it came by, or `usize::MAX` from a source.
    arriving: f64,
    lagged: Vec<(f64, f64, f64, usize)>,
    /// What its sources offered, and what it took of them.
    asked_of_sources: f64,
    from_sources: f64,
    /// The link's inbound vehicles and arrivals' density after the intake, and what it took of
    /// those handed back.
    inbound: f64,
    arrived_density: f64,
    handed_in: Option<f64>,
}

/// A step's working figures for one link.
#[derive(Debug, Clone, Default)]
struct LinkScratch {
    /// Where each movement's line is in its cycle, and whether it is red; (0, false) for a
    /// movement with no line.
    phase: Vec<(f64, bool)>,
    /// What stands queued at each movement's line once its queue at a red line is counted.
    queued: Vec<f64>,
    /// The speed of the link's first cell.
    entry_speed: f64,
    /// Whether a cell past the first is past the critical density while the first is not.
    approached: bool,
    /// What each group of each cell can send and take this step, in vehicles: group `g` cell
    /// `c` at `g · cells + c`.
    demand: Vec<f64>,
    supply: Vec<f64>,
    /// What the first cell can take.
    intake: f64,
    /// What leaves the last cell of a link with no way on.
    leaving: f64,
    /// What each movement offers, and its group's speed in the last cell and the share of the
    /// step its line is open, with the last cell's density.
    offered: Vec<f64>,
    offering: Vec<(f64, f64)>,
    last_density: f64,
    /// Whether each movement's group in the last cell is past the critical density.
    discharging: Vec<bool>,
    /// By how much each group's queue leaves past capacity, for a head lag carried past it.
    lift: Vec<f64>,
    /// What each movement sends on.
    sent: Vec<f64>,
    /// Flows between cells.
    moves: Vec<f64>,
}

/// The part of a link's state a step changes.
#[derive(Debug, Clone, Default)]
struct Moved {
    /// Vehicles in each cell, by movement; one class when the link has no way on.
    cells: Cells,
    /// Vehicles of each movement that stood queued at its line when it last turned green and
    /// have not yet crossed it.
    queued: Vec<f64>,
    /// Vehicles crossed onto the link, or giving way to cross it, and not yet in its first
    /// cell, in the order they reach speed: when each batch has, and when it crosses, with the
    /// place in [`Feeds::into`] of the movement it came by, or `usize::MAX` from a source.
    starting: Vec<(f64, f64, f64, usize)>,
    /// Vehicles handed back onto the link, waiting to enter its first cell.
    inbound: f64,
    /// Vehicles a held link has taken since they were last collected, and those vehicles
    /// times the density of the cells or sources they came from.
    arrived: (f64, f64),
}

/// What a step adds to the log's network-wide figures for one link, kept together so that
/// they are summed in one short pass: vehicles on the link after the step and its highest cell
/// density as a share of jam, vehicles exited off a link with no way on, vehicles taken in by a
/// held link, and vehicles handed back that entered it.
#[derive(Debug, Clone, Copy, Default)]
struct Tally {
    vehicles: f64,
    peak: f64,
    exited: Option<f64>,
    sunk: Option<f64>,
    handed_out: Option<f64>,
    handed_in: Option<f64>,
}

/// Where a link's second pass leaves what the step ends with: its vehicles, its totals in the
/// log, and its share of the network-wide figures.
struct After<'a> {
    state: &'a mut Moved,
    metres: &'a mut f64,
    sent: &'a mut Vec<f64>,
    tally: &'a mut Tally,
}

impl MesoSim {
    /// Every link is cut into whole cells no shorter than `fd.wave()·dt`. Panics if a link is
    /// shorter than one cell, since a vehicle could then cross it in a step.
    pub fn new(graph: LaneGraph, fd: FlowDensity, dt: f64) -> Self {
        let reach = fd.wave() * dt;
        let link_count = graph.link_count();
        let (links, now) = (0..link_count)
            .map(|i| {
                let link = graph.link(LinkId(i));
                let n = (link.length / reach).floor() as usize;
                assert!(n > 0, "link {i} is {} m, shorter than one {reach:.1} m cell", link.length);
                let mut movements: Vec<Movement> = Vec::new();
                // The movements each lane serves, by index.
                let mut serves: Vec<Vec<usize>> = vec![Vec::new(); link.lanes.len()];
                for (i, &lane) in link.lanes.iter().enumerate() {
                    for &next in graph.successors(lane) {
                        let to = graph.lane(next).link;
                        let m = movements.iter().position(|m| m.to == to).unwrap_or_else(|| {
                            movements.push(Movement { to, lanes: 0, signal: None, yields: None });
                            movements.len() - 1
                        });
                        if !serves[i].contains(&m) {
                            serves[i].push(m);
                            movements[m].lanes += 1;
                        }
                    }
                }
                let groups = lane_groups(&serves, movements.len());
                let classes = movements.len().max(1);
                let state = LinkState {
                    lanes: link.lanes.len() as f64,
                    cell_length: link.length / n as f64,
                    curve: 0,
                    movements,
                    groups,
                    turns: Vec::new(),
                    sink: None,
                    closed: false,
                    held: false,
                    room: 0.0,
                };
                let moved = Moved {
                    cells: Cells { v: vec![0.0; classes * n], classes },
                    queued: vec![0.0; classes],
                    starting: Vec::new(),
                    inbound: 0.0,
                    arrived: (0.0, 0.0),
                };
                (state, moved)
            })
            .unzip();
        let mut sim = MesoSim {
            graph,
            curves: vec![fd],
            dt,
            time: 0.0,
            links,
            now,
            sources: Vec::new(),
            demand: 1.0,
            stop: None,
            start_up: None,
            head_lag: None,
            stood_slowing: 0.0,
            approach_slowing: Vec::new(),
            giving_way_delay: false,
            control_delay: None,
            pedestrian_turns: None,
            crosswalks: vec![None; link_count],
            walked: vec![[false; 2]; link_count],
            walk_cleared: vec![[f64::NEG_INFINITY; 2]; link_count],
            lag_after_walkers: false,
            queue_clears_first: false,
            leaving_amber: Vec::new(),
            lines_added: true,
            feeds: None,
            scratch: Scratch::default(),
            on: Some(0.0),
            ahead: [0; 3],
            touched: vec![0; link_count],
            log: Log { link_metres: vec![0.0; link_count], movement_sent: vec![Vec::new(); link_count], ..Log::default() },
        };
        sim.on = Some(sim.count());
        sim
    }

    pub fn graph(&self) -> &LaneGraph {
        &self.graph
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    /// Starts the clock at `time`, s, for a run that carries on another's; refused once it has
    /// stepped.
    pub fn start_at(&mut self, time: f64) {
        assert!(self.time == 0.0, "only a run not yet started starts later");
        self.time = time;
    }

    pub fn dt(&self) -> f64 {
        self.dt
    }

    /// The run's curve, which every link loads by but those given one of their own.
    pub fn flow_density(&self) -> &FlowDensity {
        &self.curves[0]
    }

    /// The curve `link` loads by.
    pub fn link_flow_density(&self, link: LinkId) -> &FlowDensity {
        &self.curves[self.links[link.0].curve]
    }

    pub fn log(&self) -> &Log {
        &self.log
    }

    pub fn movements(&self, link: LinkId) -> &[Movement] {
        &self.links[link.0].movements
    }

    /// Lets vehicles too near a line to stop when it turns amber go through, judged by `stop`
    /// as a micro vehicle judges it.
    pub fn set_stop_decision(&mut self, stop: StopDecision) {
        self.stop = Some(stop);
        self.restart();
    }

    /// Charges each vehicle crossing into a link the time `start_up` loses accelerating from the
    /// speed it leaves at rather than the speed of the cell it enters.
    pub fn set_start_up(&mut self, start_up: StartUp) {
        self.start_up = Some(start_up);
        self.restart();
    }

    /// Holds back a queue that stood at a red line as `lag` says a slower head holds back the
    /// cars behind it: from the green's start, while vehicles that stood queued remain, the line
    /// passes the movement's capacity less the rate at which the lag grows, so that by τ s
    /// into the green it has passed what it would have by τ less the lag. A lag that is carried
    /// [past capacity](HeadLag::past_capacity) also passes more than capacity while it falls:
    /// the last cell sends that much more of what stood there, and the link it crosses onto
    /// takes the excess beside what its first cell can, to wait off the cells as a start does
    /// and enter them no faster than its lanes' capacity.
    pub fn set_head_lag(&mut self, lag: HeadLag) {
        self.head_lag = Some(lag);
        self.leaving_amber.clear();
        self.lines_added = true;
        self.restart();
    }

    /// Charges each vehicle that stood queued at a red line, as it crosses on, `seconds` beside
    /// its start, taken off the cells as a start-up is: what slowing to the stand lost, which
    /// the cells, a fluid, do not charge a vehicle coming to rest in them. Vehicles that slowed
    /// in the cells without standing at the line are not charged; zero charges none.
    pub fn set_stood_slowing(&mut self, seconds: f64) {
        self.stood_slowing = seconds;
        self.restart();
    }

    /// Charges each vehicle crossing on a movement that gives way, while a movement it gives way
    /// to is not held, the mean wait of a driver with no one queued ahead of it for a gap in the
    /// flow those movements offer that step, taken as random: [Adams'
    /// delay](GapAcceptance::adams_delay). The wait is taken off the cells, as a start-up is, and
    /// added to it, and the vehicle crosses once it is over, so vehicles that cross meanwhile
    /// are not held behind it. A queue the movement's capacity cannot pass is held in the cells,
    /// so the charge is a lone driver's, not the queue's, and while the movement offers more
    /// than its capacity passes, no vehicle on it is charged.
    pub fn set_giving_way_delay(&mut self, on: bool) {
        self.giving_way_delay = on;
        self.restart();
    }

    /// Whether vehicles giving way are charged the wait for their gap; see
    /// [`set_giving_way_delay`](Self::set_giving_way_delay).
    pub fn giving_way_delay(&self) -> bool {
        self.giving_way_delay
    }

    /// Has an assignment over the movements charge each one with a line `delay`'s control delay
    /// at its own flow in place of BPR's slowing and its lone driver's wait at red, or, with
    /// none, those (see [`assign::arcs_at`](crate::assign::arcs_at)). Meso itself runs nothing
    /// differently.
    pub fn set_control_delay(&mut self, delay: Option<ControlDelay>) {
        self.control_delay = delay;
    }

    /// The control delay an assignment charges at each line; see
    /// [`set_control_delay`](Self::set_control_delay).
    pub fn control_delay(&self) -> Option<ControlDelay> {
        self.control_delay
    }

    /// Has an assignment over the movements price each movement across a crosswalk with `turns`
    /// (see [`assign::arcs_at`](crate::assign::arcs_at)), or none. Meso itself runs nothing
    /// differently.
    pub fn set_pedestrian_turns(&mut self, turns: Option<PedestrianTurns>) {
        self.pedestrian_turns = turns;
    }

    /// The pedestrian adjustment an assignment prices turns with; see
    /// [`set_pedestrian_turns`](Self::set_pedestrian_turns).
    pub fn pedestrian_turns(&self) -> Option<PedestrianTurns> {
        self.pedestrian_turns
    }

    /// Puts `crosswalk` over `link`'s start, for an assignment to price the movements into it
    /// across, or none.
    pub fn set_crosswalk(&mut self, link: LinkId, crosswalk: Option<Crosswalk>) {
        self.crosswalks[link.0] = crosswalk;
    }

    /// The crosswalk over `link`'s start; see [`set_crosswalk`](Self::set_crosswalk).
    pub fn crosswalk(&self, link: LinkId) -> Option<Crosswalk> {
        self.crosswalks[link.0]
    }

    /// Marks the crossing over `link` at the junction it ends at, if `at_end`, or starts from,
    /// as in use or not. A movement out of a link over whose end, or into a link over whose
    /// start, a crossing is in use sends nothing while it is, as a micro vehicle that can still
    /// stop holds for it; see [`MicroSim::set_crossing_in_use`](crate::micro::MicroSim::set_crossing_in_use).
    /// Being a flow, meso holds the whole movement at once, and has no vehicle that can no
    /// longer stop.
    pub fn set_crossing_in_use(&mut self, link: LinkId, at_end: bool, in_use: bool) {
        let flag = &mut self.walked[link.0][usize::from(at_end)];
        if *flag == in_use {
            return;
        }
        *flag = in_use;
        if !in_use {
            self.walk_cleared[link.0][usize::from(at_end)] = self.time;
        }
        if at_end {
            self.touch(link.0, CHANGED_STATE);
        } else {
            for i in 0..self.links.len() {
                if self.links[i].movements.iter().any(|m| m.to == link) {
                    self.touch(i, CHANGED_STATE);
                }
            }
        }
    }

    /// With a [head lag](Self::set_head_lag), holds back a queue standing at a line when the
    /// crossings holding its movement cease to be in use, with its line green, as from the
    /// green's start: a queue is there while the group's density in the last cell is past the
    /// critical, and the lag runs from the latest crossing over the movement to clear. Off, the
    /// head lag runs from the green's start alone.
    pub fn set_lag_after_walkers(&mut self, on: bool) {
        self.lag_after_walkers = on;
        self.restart();
    }

    /// Gives a movement that gives way no capacity while any movement it gives way to sends on
    /// with its group in the last cell past the critical density: while a queue, standing at a
    /// red line or held for a crossing, discharges across it. Once the queue is through, the
    /// movement passes its gap acceptance's capacity at the flow offered, which that capacity
    /// takes as random. Off, the capacity is given from the step the queue is released.
    pub fn set_queue_clears_first(&mut self, on: bool) {
        self.queue_clears_first = on;
        self.restart();
    }

    /// Whether the crossing over `link` at its end, if `at_end`, or its start is in use; see
    /// [`set_crossing_in_use`](Self::set_crossing_in_use).
    pub fn crossing_walked(&self, link: LinkId, at_end: bool) -> bool {
        self.walked[link.0][usize::from(at_end)]
    }

    /// Vehicles on `link` reaching speed, not yet in its cells.
    pub fn starting(&self, link: LinkId) -> f64 {
        self.now[link.0].starting.iter().map(|s| s.1).sum()
    }

    /// Vehicles on `link` reaching speed, not yet in its cells, that crossed onto it from
    /// `from`: those charged beyond the line for a start, slowing or giving way on the way in.
    pub fn starting_from(&self, link: LinkId, from: LinkId) -> f64 {
        let Some(feeds) = self.feeds.as_ref() else {
            return 0.0;
        };
        let into = &feeds.into[link.0];
        self.now[link.0].starting.iter().filter(|s| into.get(s.3).is_some_and(|&(i, _)| i == from.0)).map(|s| s.1).sum()
    }

    /// The speed at capacity on the curve `link` loads by, m/s.
    pub fn capacity_speed(&self, link: LinkId) -> f64 {
        let fd = self.link_flow_density(link);
        fd.capacity() / fd.critical()
    }

    /// Seconds of `line`'s amber that vehicles arriving at speed `v` go through: those within
    /// the stopping distance δ·v + v²/(2a) when it comes on, who reach the line within
    /// δ + v/(2a). None without a stop decision.
    pub fn amber_used(&self, line: &StopLine, v: f64) -> f64 {
        amber_used(self.stop, line, v)
    }

    /// Seconds of the amber a queue that stood at `line` when it turned green uses, by the
    /// stop decision: those within the stopping distance at their own speed on the curve's wave
    /// of a queue leaving go, counted as capacity flow. Nearer the line those vehicles are
    /// slower, the more so the shorter the green, so it is no more than
    /// [`amber_used`](Self::amber_used) at the curve's speed at capacity. None without a stop
    /// decision. With a hold, it is the amber after the line's last green.
    pub fn leaving_queue_amber(&self, line: &StopLine) -> f64 {
        let g = line.greens().last().map_or(0.0, |(a, b)| (b - a).rem_euclid(line.cycle));
        self.leaving_queue_amber_after(line, g)
    }

    /// Seconds of `line`'s amber a queue that stood at it when it turned green uses, after a
    /// green of `g` seconds, as in [`leaving_queue_amber`](Self::leaving_queue_amber).
    fn leaving_queue_amber_after(&self, line: &StopLine, g: f64) -> f64 {
        let Some(stop) = self.stop else {
            return 0.0;
        };
        let fd = self.link_flow_density(self.graph.lane(line.lane).link);
        let g = g - self.head_lag.as_ref().map_or(0.0, |h| h.held_by(g));
        fd.leaving_queue_amber(&stop, g.max(0.0)).min(self.amber_used(line, fd.capacity() / fd.critical()))
    }

    /// The share of the cycle a movement passes flow when its vehicles arrive at the speed at
    /// capacity on the curve of the link it leaves: its greens and the amber it uses after each
    /// at that speed, less what a queue's head costs over each green with a head lag; 1 if it
    /// has no line.
    pub fn open_share(&self, movement: &Movement) -> f64 {
        movement.signal.map_or(1.0, |s| {
            let used = self.amber_used(&s, self.capacity_speed(self.graph.lane(s.lane).link));
            let lag = |g: f64| self.head_lag.as_ref().map_or(0.0, |h| h.held_by(g));
            s.green_share() + s.greens().map(|(a, b)| used - lag((b - a).rem_euclid(s.cycle))).sum::<f64>() / s.cycle
        })
    }

    /// Holds every movement out of the line's lane to its signal. The lanes of one movement
    /// must share a line; panics if they do not.
    pub fn add_stop_line(&mut self, line: StopLine) {
        let link = self.graph.lane(line.lane).link;
        let outs: Vec<LinkId> = self.graph.successors(line.lane).iter().map(|&l| self.graph.lane(l).link).collect();
        for m in &mut self.links[link.0].movements {
            if outs.contains(&m.to) {
                if let Some(held) = m.signal {
                    let same = StopLine { lane: line.lane, ..held } == line;
                    assert!(same, "the lanes from link {} to link {} stop at different lines", link.0, m.to.0);
                }
                m.signal = Some(line);
                self.lines_added = true;
            }
        }
    }

    /// Makes the movement from `link` to `to` give way to the movements `yield_to`, as
    /// (link, link it goes on to), by `gap`. Panics if any movement named is not one.
    pub fn set_yield(&mut self, link: LinkId, to: LinkId, yield_to: &[(LinkId, LinkId)], gap: GapAcceptance) {
        assert!(
            gap.critical_gap >= 0.0 && gap.turn_headway > 0.0,
            "a yield needs a critical gap of at least 0 and a positive turn headway"
        );
        for &(l, m) in yield_to {
            assert!(self.links[l.0].movements.iter().any(|mv| mv.to == m), "link {} has no movement to link {}", l.0, m.0);
            assert!((l, m) != (link, to), "a movement does not give way to itself");
        }
        let mv = self.links[link.0].movements.iter_mut().find(|mv| mv.to == to);
        let mv = mv.unwrap_or_else(|| panic!("link {} has no movement to link {}", link.0, to.0));
        mv.yields = Some(Yield { to: yield_to.to_vec(), gap });
        self.feeds = None;
        self.restart();
    }

    /// The share of vehicles entering `link` bound for each link out of it. Every movement out
    /// of the link must be given, but one into a closed link, which takes none whatever it is
    /// given, and the shares are scaled to sum to one.
    pub fn set_turns(&mut self, link: LinkId, shares: &[(LinkId, f64)]) {
        let closed: Vec<bool> = self.links[link.0].movements.iter().map(|m| self.links[m.to.0].closed).collect();
        let state = &mut self.links[link.0];
        let share = |(m, closed): (&Movement, &bool)| match shares.iter().find(|s| s.0 == m.to) {
            _ if *closed => 0.0,
            Some(s) => s.1,
            None => panic!("no share from link {} to link {}", link.0, m.to.0),
        };
        let given: Vec<f64> = state.movements.iter().zip(&closed).map(share).collect();
        let total: f64 = given.iter().sum();
        assert!(total > 0.0, "link {} needs a positive share", link.0);
        state.turns = given.into_iter().map(|s| s / total).collect();
        self.touch(link.0, CHANGED_STATE);
    }

    /// Closes `link` to vehicles, or opens it again: once closed, the assignment's arcs give no
    /// way into it ([`arcs_at`](crate::assign::arcs_at)) and no turning share sends a vehicle
    /// into it, from the next shares set out of each link before it. Vehicles already on it, or
    /// bound for it by shares set before, drive on; a source on it runs at its rate, which its
    /// caller sets to 0.
    pub fn set_closed(&mut self, link: LinkId, closed: bool) {
        self.links[link.0].closed = closed;
    }

    /// Whether `link` is closed to vehicles; see [`set_closed`](Self::set_closed).
    pub fn closed(&self, link: LinkId) -> bool {
        self.links[link.0].closed
    }

    /// Whether `link` has a source.
    pub fn has_source(&self, link: LinkId) -> bool {
        self.sources.iter().any(|(s, _)| s.link == link)
    }

    /// The share of vehicles entering `link` bound for each of its movements, in the order of
    /// [`MesoSim::movements`]; empty until set.
    pub fn turns(&self, link: LinkId) -> &[f64] {
        &self.links[link.0].turns
    }

    /// Makes `link` a sink, where vehicles may leave the network as they enter it, with none
    /// leaving until [`set_sink`](Self::set_sink) says how many. A link with no way on is
    /// refused, as every vehicle leaves it.
    pub fn add_sink(&mut self, link: LinkId) {
        let state = &mut self.links[link.0];
        assert!(!state.movements.is_empty(), "link {} has no way on, so is already where vehicles leave", link.0);
        state.sink.get_or_insert(0.0);
    }

    /// The share of vehicles entering the sink `link` that leave the network there from now on;
    /// the rest go on by its turning shares. A link that is not a sink is refused.
    pub fn set_sink(&mut self, link: LinkId, share: f64) {
        assert!((0.0..=1.0).contains(&share), "a sink's share is between 0 and 1");
        let state = &mut self.links[link.0];
        *state.sink.as_mut().unwrap_or_else(|| panic!("link {} is not a sink", link.0)) = share;
        self.touch(link.0, CHANGED_STATE);
    }

    /// The share of vehicles entering `link` that leave the network there, if it is a sink.
    pub fn sink(&self, link: LinkId) -> Option<f64> {
        self.links[link.0].sink
    }

    /// The length of each of `link`'s cells, m.
    pub fn cell_length(&self, link: LinkId) -> f64 {
        self.links[link.0].cell_length
    }

    pub fn is_held(&self, link: LinkId) -> bool {
        self.links[link.0].held
    }

    /// Holds `link`: the run stops loading it. Returns the vehicles that were in each of its
    /// cells, from upstream; any waiting to enter it count in its first cell.
    pub fn hold(&mut self, link: LinkId) -> Vec<f64> {
        let (l, s) = (&mut self.links[link.0], &mut self.now[link.0]);
        assert!(!l.held, "link {} is already held", link.0);
        let mut out: Vec<f64> = s.cells.iter().map(|c| c.iter().sum()).collect();
        // Vehicles waiting to enter come onto the link to leave it again.
        out[0] += s.inbound;
        self.log.handed_in += s.inbound;
        out[0] += s.starting.drain(..).map(|s| s.1).sum::<f64>();
        self.log.handed_out += out.iter().sum::<f64>();
        s.cells.v.fill(0.0);
        (l.held, l.room, s.inbound) = (true, 0.0, 0.0);
        self.on = None;
        self.touch(link.0, CHANGED_STATE);
        out
    }

    /// Loads `link` again, with `vehicles` as (metres from its start, vehicles) put in the
    /// cells they lie in and split by its turning shares. Panics if vehicles it took are not yet
    /// collected.
    pub fn release(&mut self, link: LinkId, vehicles: &[(f64, f64)]) {
        let (l, s) = (&mut self.links[link.0], &mut self.now[link.0]);
        assert!(l.held, "link {} is not held", link.0);
        assert!(s.arrived.0 == 0.0, "link {} has vehicles to collect", link.0);
        assert!(l.movements.is_empty() || !l.turns.is_empty(), "link {} has no turning shares", link.0);
        let n = s.cells.len();
        for &(at, count) in vehicles {
            let c = ((at / l.cell_length).floor().max(0.0) as usize).min(n - 1);
            if l.movements.is_empty() {
                s.cells[c][0] += count;
            } else {
                for (k, &share) in l.turns.iter().enumerate() {
                    s.cells[c][k] += count * share;
                }
            }
            self.log.handed_in += count;
        }
        (l.held, l.room) = (false, 0.0);
        self.on = None;
        self.touch(link.0, CHANGED_STATE);
    }

    /// How many vehicles the held `link` can take in the next step.
    pub fn set_room(&mut self, link: LinkId, room: f64) {
        let l = &mut self.links[link.0];
        assert!(l.held, "link {} is not held", link.0);
        let room = room.max(0.0);
        // A lens sets every held link's room each step, and most come out as they were.
        if l.room.to_bits() != room.to_bits() {
            l.room = room;
            self.touch(link.0, CHANGED_STATE);
        }
    }

    /// The vehicles the held `link` has taken since the last call, and the mean density they
    /// came from, vehicles per metre per lane; sources count as empty road.
    pub fn take_arrivals(&mut self, link: LinkId) -> (f64, f64) {
        let (n, nk) = std::mem::take(&mut self.now[link.0].arrived);
        if n.to_bits() != 0 || nk.to_bits() != 0 {
            self.touch(link.0, CHANGED_INTAKE);
        }
        (n, if n > 0.0 { nk / n } else { 0.0 })
    }

    /// Hands `n` vehicles back onto `link`, which is not held, to enter its first cell.
    pub fn hand_in(&mut self, link: LinkId, n: f64) {
        assert!(!self.links[link.0].held, "link {} is held", link.0);
        self.now[link.0].inbound += n;
        self.touch(link.0, CHANGED_INTAKE);
    }

    /// Vehicles handed back onto `link` and waiting to enter it.
    pub fn inbound(&self, link: LinkId) -> f64 {
        self.now[link.0].inbound
    }

    /// Vehicles collected, from held links, by no one yet.
    pub fn uncollected(&self) -> f64 {
        self.now.iter().map(|s| s.arrived.0).sum()
    }

    pub fn add_source(&mut self, source: Source) {
        assert!(source.headway > 0.0, "a source needs a positive headway");
        self.sources.push((source, 0.0));
        self.feeds = None;
        self.restart();
    }

    /// Sets every source onto `link` to send `rate` vehicles a second from now on, before
    /// [`set_demand`](Self::set_demand)'s factor; a rate of 0 stops it. A link with no source
    /// is refused.
    pub fn set_source_rate(&mut self, link: LinkId, rate: f64) {
        assert!(rate >= 0.0, "a source's rate is at least 0");
        let mut found = false;
        for (s, _) in self.sources.iter_mut().filter(|(s, _)| s.link == link) {
            s.headway = 1.0 / rate;
            found = true;
        }
        assert!(found, "link {} has no source", link.0);
    }

    /// Multiplies every source's rate, one vehicle a headway, by `factor` from now on; 1 by
    /// default. Zero stops them.
    pub fn set_demand(&mut self, factor: f64) {
        assert!(factor >= 0.0, "demand is at least 0");
        self.demand = factor;
    }

    pub fn demand(&self) -> f64 {
        self.demand
    }

    /// Vehicles on the network.
    pub fn vehicles(&self) -> f64 {
        self.on.unwrap_or_else(|| self.count())
    }

    /// Vehicles on the network, link by link.
    fn count(&self) -> f64 {
        (0..self.links.len()).map(|i| self.link_vehicles(LinkId(i))).sum()
    }

    /// Vehicles on `link`, those reaching speed among them.
    pub fn link_vehicles(&self, link: LinkId) -> f64 {
        self.now[link.0].cells.iter().flatten().sum::<f64>() + self.starting(link)
    }

    /// Vehicles in `link`'s cells bound for each of its movements, in the order of
    /// [`movements`](Self::movements); one figure when the link has no way on. Those reaching
    /// speed are bound for none yet.
    pub fn movement_vehicles(&self, link: LinkId) -> Vec<f64> {
        let s = &self.now[link.0];
        (0..s.cells.first().map_or(0, |c| c.len())).map(|m| s.cells.iter().map(|c| c[m]).sum()).collect()
    }

    /// Vehicles in `link`'s cell `c`, from upstream, bound for each of its movements, in the
    /// order of [`movements`](Self::movements); one figure when the link has no way on.
    pub fn cell_vehicles(&self, link: LinkId, c: usize) -> &[f64] {
        &self.now[link.0].cells[c]
    }

    /// Density of each cell of `link`, from upstream, in vehicles per metre per lane.
    pub fn densities(&self, link: LinkId) -> Vec<f64> {
        (0..self.now[link.0].cells.len()).map(|c| self.density(link, c)).collect()
    }

    /// Density of `link`'s cell `c`, from upstream, in vehicles per metre per lane.
    pub fn density(&self, link: LinkId, c: usize) -> f64 {
        cell_density(&self.links[link.0], &self.now[link.0].cells[c])
    }

    /// The density, in vehicles per metre per lane, of the vehicles in `link`'s last cell of
    /// the lane group serving its movement `m`, over that group's lanes: what the
    /// [lag after walkers](Self::set_lag_after_walkers) takes as a queue standing at the line
    /// while it is past the critical density.
    pub fn last_group_density(&self, link: LinkId, m: usize) -> f64 {
        let (l, s) = (&self.links[link.0], &self.now[link.0]);
        let last = s.cells.last().unwrap();
        l.groups.iter().find(|g| g.classes.contains(&m)).map_or(0.0, |g| held_in(g, last) / (l.cell_length * g.lanes))
    }

    /// Vehicles waiting off the network for room on their source's link.
    pub fn waiting(&self) -> f64 {
        self.sources.iter().map(|s| s.1).sum()
    }

    /// Vehicles handed back onto any link and waiting to enter it.
    pub fn handed_back(&self) -> f64 {
        self.now.iter().map(|s| s.inbound).sum()
    }

    pub fn step(&mut self) {
        self.prepare();
        let (t, dt) = (self.time, self.dt);
        for (src, waiting) in &mut self.sources {
            let (a, b) = ((t - src.start).max(0.0), (t + dt - src.start).max(0.0));
            *waiting += (b - a) * self.demand / src.headway;
        }
        let mut s = std::mem::take(&mut self.scratch);
        let Scratch { links: work, intake, next, metres, sent, tally, redo } = &mut s;
        // Which links each pass works out now: those not worked out ahead, those changed since
        // they were, and those whose figures follow from theirs.
        let [first, take_in, second] = redo;
        let (n, ahead, touched, feeds) = (self.links.len(), self.ahead, &self.touched, self.feeds.as_ref().unwrap());
        for (r, &a) in [&mut *first, &mut *take_in, &mut *second].into_iter().zip(&ahead) {
            r.clear();
            r.extend((0..n).map(|i| i >= a));
        }
        // A pass is worked out ahead for a link only once the passes before it are for every
        // link, so a pass's set follows from the one before only when it was worked out ahead
        // too; otherwise it holds every link already.
        if ahead[0] > 0 {
            for i in 0..n {
                first[i] |= touched[i] & CHANGED_STATE != 0;
                take_in[i] |= touched[i] != 0;
            }
        }
        if ahead[1] > 0 {
            for (i, l) in self.links.iter().enumerate() {
                if first[i] {
                    for mv in &l.movements {
                        take_in[mv.to.0] = true;
                    }
                    for &j in &feeds.opposing[i] {
                        take_in[j] = true;
                    }
                }
            }
            // A source has more waiting every step.
            for (src, _) in &self.sources {
                take_in[src.link.0] = true;
            }
        }
        if ahead[2] > 0 {
            for j in 0..n {
                if take_in[j] {
                    second[j] = true;
                    for &(i, _) in &feeds.into[j] {
                        second[i] = true;
                    }
                }
            }
        }
        let (first, take_in, second) = (&*first, &*take_in, &*second);
        let inputs = self.inputs();
        let busy = |r: &[bool]| r.iter().filter(|&&b| b).count();
        each_link(busy(first), &mut work[..], |at, work| {
            for (k, w) in work.iter_mut().enumerate() {
                if first[at + k] {
                    inputs.first(at + k, w);
                }
            }
        });
        let done = &*work;
        each_link(busy(take_in), &mut intake[..], |at, intake| {
            for (k, w) in intake.iter_mut().enumerate() {
                if take_in[at + k] {
                    inputs.intake(done, at + k, w);
                }
            }
        });
        // A link's sources share what it took from them in proportion to what each offered.
        for (src, waiting) in &mut self.sources {
            let j = src.link.0;
            let asked = intake[j].asked_of_sources;
            if asked > 0.0 {
                let flow = intake[j].from_sources * *waiting / asked;
                *waiting -= flow;
                self.log.entered += flow;
            }
        }
        let (inputs, intake) = (self.inputs(), &*intake);
        let after = (&mut work[..], (&mut next[..], (&mut metres[..], (&mut sent[..], &mut tally[..]))));
        each_link(busy(second), after, |at, (work, (next, (metres, (sent, tally))))| {
            for (k, w) in work.iter_mut().enumerate() {
                if second[at + k] {
                    let after = After { state: &mut next[k], metres: &mut metres[k], sent: &mut sent[k], tally: &mut tally[k] };
                    inputs.second(intake, at + k, w, after);
                }
            }
        });

        // Every link takes on its state after the step, and the log its totals, at once; what
        // the step adds to the network-wide figures is summed link by link in order.
        std::mem::swap(&mut self.now, next);
        std::mem::swap(&mut self.log.link_metres, metres);
        std::mem::swap(&mut self.log.movement_sent, sent);
        self.time += dt;
        let on = tally.iter().map(|t| t.vehicles).sum();
        self.on = Some(on);
        self.log.vehicle_seconds += on * dt;
        let log = &mut self.log;
        for t in tally.iter() {
            if let Some(n) = t.handed_in {
                log.handed_in += n;
            }
            if let Some(gone) = t.exited {
                log.exited += gone;
            }
            if let Some(gone) = t.sunk {
                log.exited += gone;
            }
            if let Some(n) = t.handed_out {
                log.handed_out += n;
            }
            log.peak_occupancy = log.peak_occupancy.max(t.peak);
        }
        self.scratch = s;
        self.restart();
    }

    /// Works out part of the next step ahead of it, on the calling thread, so that a caller
    /// that steps meso once every `parts` of its own steps can spread the step's work over them:
    /// once the call for `part`, of 0 to `parts − 1`, returns, that share of each pass over the
    /// links is done, in the order the step does them. A link changed after its figures are
    /// worked out has the step work them out again, with those that follow from them, so the
    /// step's results are the same however much was worked out ahead.
    pub fn work_ahead(&mut self, part: usize, parts: usize) {
        self.prepare();
        let n = self.links.len();
        let target = (3 * n * (part + 1)).div_ceil(parts.max(1)).min(3 * n);
        let mut s = std::mem::take(&mut self.scratch);
        let Scratch { links: work, intake, next, metres, sent, tally, .. } = &mut s;
        let mut ahead = self.ahead;
        let inputs = self.inputs();
        while ahead.iter().sum::<usize>() < target {
            let p = ahead.iter().position(|&a| a < n).unwrap();
            let end = (ahead[p] + target - ahead.iter().sum::<usize>()).min(n);
            for i in ahead[p]..end {
                match p {
                    0 => inputs.first(i, &mut work[i]),
                    1 => inputs.intake(work, i, &mut intake[i]),
                    _ => {
                        let after = After { state: &mut next[i], metres: &mut metres[i], sent: &mut sent[i], tally: &mut tally[i] };
                        inputs.second(intake, i, &mut work[i], after)
                    }
                }
            }
            ahead[p] = end;
        }
        self.ahead = ahead;
        self.scratch = s;
    }

    /// Brings up to date what a step needs that changes only as the network is set up: the
    /// amber a queue leaving at each green's length uses on each curve, and the order offers are
    /// gathered in.
    fn prepare(&mut self) {
        let mut changed = false;
        // Only a line added since the last step can have a green of a length not yet seen.
        if std::mem::take(&mut self.lines_added) {
            for i in 0..self.links.len() {
                for m in 0..self.links[i].movements.len() {
                    let Some(line) = self.links[i].movements[m].signal else {
                        continue;
                    };
                    let c = self.links[i].curve;
                    for (a, b) in line.greens() {
                        let g = (b - a).rem_euclid(line.cycle);
                        if !self.leaving_amber.iter().any(|&(d, h, _)| (d, h) == (c, g)) {
                            let a = self.leaving_queue_amber_after(&line, g);
                            self.leaving_amber.push((c, g, a));
                        }
                    }
                }
            }
            changed = true;
        }
        if self.feeds.is_none() {
            self.feeds = Some(Feeds::new(&self.links, &self.sources));
            changed = true;
        }
        if changed {
            self.restart();
        }
        let n = self.links.len();
        self.scratch.links.resize_with(n, LinkScratch::default);
        self.scratch.intake.resize_with(n, Intake::default);
        self.scratch.next.resize_with(n, Moved::default);
        self.scratch.metres.resize(n, 0.0);
        self.scratch.sent.resize_with(n, Vec::new);
        self.scratch.tally.resize(n, Tally::default());
        self.touched.resize(n, 0);
    }

    /// Loads every link by `fd` from now on, on the cells they were built with, forgetting any
    /// curve a link was given of its own. Refused if a wave on `fd` would cross more than a cell
    /// in a step, as a run built on it would refuse a link shorter than a cell.
    pub fn set_flow_density(&mut self, fd: FlowDensity) -> Result<(), String> {
        let reach = fd.wave() * self.dt;
        if let Some((i, l)) = self.links.iter().enumerate().find(|(_, l)| l.cell_length < reach - 1e-9) {
            return Err(format!("link {i}'s cells are {:.1} m, shorter than a wave's {reach:.1} m step", l.cell_length));
        }
        self.curves = vec![fd];
        self.links.iter_mut().for_each(|l| l.curve = 0);
        self.leaving_amber.clear();
        self.lines_added = true;
        self.restart();
        Ok(())
    }

    /// Loads `link` by `fd` from now on, on the cells it was built with; the run's curve
    /// (see [`set_flow_density`](Self::set_flow_density)) loads the rest. Refused, as there, if a
    /// wave on `fd` would cross more than one of the link's cells in a step.
    pub fn set_link_flow_density(&mut self, link: LinkId, fd: FlowDensity) -> Result<(), String> {
        let (reach, cell) = (fd.wave() * self.dt, self.links[link.0].cell_length);
        if cell < reach - 1e-9 {
            return Err(format!("link {}'s cells are {cell:.1} m, shorter than a wave's {reach:.1} m step", link.0));
        }
        let c = self.curves.iter().position(|c| *c == fd).unwrap_or_else(|| {
            self.curves.push(fd);
            self.curves.len() - 1
        });
        self.links[link.0].curve = c;
        self.lines_added = true;
        self.restart();
        Ok(())
    }

    /// Charges each vehicle crossing onto a link, beside its start, what IDM set `p` loses
    /// slowing to a stand until it is within one of the link's cells of it, while a cell of the
    /// link past the first is past the critical density and the first is not: the slowing
    /// behind a queue that the cells, which take a vehicle from free flow into the queue within
    /// one cell, do not charge. It is charged whether or not the vehicle reaches the queue
    /// before it clears; none, and nothing.
    pub fn set_approach_slowing(&mut self, p: Option<&IdmParams>) {
        self.approach_slowing = p.map_or(Vec::new(), |p| self.links.iter().map(|l| StartUp::slowing_back_from(p, l.cell_length)).collect());
        self.restart();
    }

    /// Forgets what of the next step was worked out ahead of it.
    fn restart(&mut self) {
        self.ahead = [0; 3];
        self.touched.fill(0);
    }

    /// Notes that `what` of `link` has changed, if any of the next step was worked out ahead.
    fn touch(&mut self, link: usize, what: u8) {
        if self.ahead[0] > 0 {
            self.touched[link] |= what;
        }
    }

    fn inputs(&self) -> Inputs<'_> {
        Inputs {
            links: &self.links,
            now: &self.now,
            log: &self.log,
            curves: &self.curves,
            stop: self.stop,
            start_up: self.start_up.as_ref(),
            head_lag: self.head_lag.as_ref(),
            stood_slowing: self.stood_slowing,
            approach_slowing: &self.approach_slowing,
            giving_way_delay: self.giving_way_delay,
            walked: &self.walked,
            walk_cleared: if self.lag_after_walkers { Some(&self.walk_cleared) } else { None },
            queue_clears_first: self.queue_clears_first,
            leaving_amber: &self.leaving_amber,
            feeds: self.feeds.as_ref().unwrap(),
            sources: &self.sources,
            t: self.time,
            dt: self.dt,
        }
    }

    pub fn run_until(&mut self, t: f64) {
        while self.time + 1e-9 < t {
            self.step();
        }
    }
}

/// Seconds of `line`'s amber that vehicles arriving at speed `v` go through under `stop`; see
/// [`MesoSim::amber_used`].
fn amber_used(stop: Option<StopDecision>, line: &StopLine, v: f64) -> f64 {
    stop.map_or(0.0, |s| (s.reaction + v / (2.0 * s.deceleration)).min(line.amber))
}

/// What of a link has changed since the next step's figures began to be worked out ahead: what
/// the first pass reads of it, or only what it takes in.
const CHANGED_STATE: u8 = 1;
const CHANGED_INTAKE: u8 = 2;

/// What every link's figures in a step are worked out from.
struct Inputs<'a> {
    links: &'a [LinkState],
    now: &'a [Moved],
    log: &'a Log,
    curves: &'a [FlowDensity],
    stop: Option<StopDecision>,
    start_up: Option<&'a StartUp>,
    head_lag: Option<&'a HeadLag>,
    stood_slowing: f64,
    approach_slowing: &'a [f64],
    giving_way_delay: bool,
    walked: &'a [[bool; 2]],
    walk_cleared: Option<&'a [[f64; 2]]>,
    queue_clears_first: bool,
    leaving_amber: &'a [(usize, f64, f64)],
    feeds: &'a Feeds,
    sources: &'a [(Source, f64)],
    t: f64,
    dt: f64,
}

impl Inputs<'_> {
    /// Link `i`'s own figures, worked out from its state before the step alone.
    fn first(&self, i: usize, w: &mut LinkScratch) {
        let (l, s, t, dt) = (&self.links[i], &self.now[i], self.t, self.dt);
        let fd = &self.curves[l.curve];
        let (stop, leaving_amber, critical, head_lag) = (self.stop, self.leaving_amber, fd.critical(), self.head_lag);
        // Where each movement's line is in its cycle, worked out once for the step.
        w.phase.clear();
        w.phase.extend(l.movements.iter().map(|mv| {
            mv.signal.map_or((0.0, false), |s| {
                let u = s.position(t);
                (u, !s.green_at(u) && !s.in_amber(t))
            })
        }));
        // The queue at each red line: a movement's vehicles in the cells back from the line
        // while its group there is past the critical density.
        let queued = &mut w.queued;
        queued.clone_from(&s.queued);
        for group in &l.groups {
            for &m in &group.classes {
                if !w.phase.get(m).is_some_and(|p| p.1) {
                    continue;
                }
                queued[m] = s
                    .cells
                    .iter()
                    .rev()
                    .take_while(|c| group.classes.iter().map(|&n| c[n]).sum::<f64>() / (l.cell_length * group.lanes) > critical)
                    .map(|c| c[m])
                    .sum();
            }
        }
        // The speed of the first cell, which a vehicle crossing into it need only reach.
        let k = cell_density(l, &s.cells[0]);
        w.entry_speed = if k > 0.0 { fd.flow(k) / k } else { fd.free_speed() };
        w.approached = k <= critical && s.cells.iter().skip(1).any(|c| cell_density(l, c) > critical);
        // What each group of each cell can send and take this step, in vehicles.
        w.demand.clear();
        w.supply.clear();
        for g in &l.groups {
            let room = fd.jam * l.cell_length * g.lanes;
            for c in &s.cells {
                let n = held_in(g, c);
                w.demand.push(g.lanes * fd.demand(n / (l.cell_length * g.lanes)) * dt);
                w.supply.push((g.lanes * fd.supply(n / (l.cell_length * g.lanes)) * dt).min(room - n).max(0.0));
            }
        }
        let cells = s.cells.len();
        // What the first cell can take: a held link its room; otherwise as much as leaves
        // each group room for its share of what enters.
        // A sink takes the share that leaves before any reach the first cell.
        let staying = 1.0 - l.sink.unwrap_or(0.0);
        w.intake = if l.held {
            l.room
        } else if l.movements.is_empty() || l.turns.is_empty() || staying <= 0.0 {
            (0..l.groups.len()).map(|g| w.supply[g * cells]).sum()
        } else {
            l.groups
                .iter()
                .enumerate()
                .map(|(g, group)| (w.supply[g * cells], group.classes.iter().map(|&m| l.turns[m]).sum::<f64>()))
                .filter(|&(_, share)| share > 0.0)
                .map(|(room, share)| if l.sink.is_some() { room / (share * staying) } else { room / share })
                .fold(f64::INFINITY, f64::min)
        };
        // Offers into other links' first cells; a movement that gives way is held to its
        // lanes' capacity at what the movements it gives way to offer, once they have.
        w.leaving = 0.0;
        zero(&mut w.offered, l.movements.len());
        w.offering.clear();
        w.offering.resize(l.movements.len(), (0.0, 0.0));
        w.discharging.clear();
        w.discharging.resize(l.movements.len(), false);
        w.lift.clear();
        w.lift.resize(l.groups.len(), 1.0);
        let last = s.cells.last().unwrap();
        if l.movements.is_empty() {
            w.leaving = w.demand[cells - 1];
            return;
        }
        w.last_density = cell_density(l, last);
        for (g, group) in l.groups.iter().enumerate() {
            let total = held_in(group, last);
            if total <= 0.0 {
                continue;
            }
            let d = w.demand[g * cells + cells - 1];
            let kg = total / (l.cell_length * group.lanes);
            let v = if kg > 0.0 { fd.flow(kg) / kg } else { fd.free_speed() };
            for &m in &group.classes {
                w.discharging[m] = kg > critical;
                let mv = &l.movements[m];
                let amber = |s: &StopLine| {
                    let used = amber_used(stop, s, v);
                    if w.queued[m] <= 1e-9 {
                        return used;
                    }
                    let g = s.green_before(w.phase[m].0).1;
                    leaving_amber.iter().find(|&&(c, h, _)| (c, h) == (l.curve, g)).map_or(used, |&(_, _, a)| a.min(used))
                };
                // While vehicles that stood queued remain, a slower head holds back the green;
                // and, with the lag after walkers, a queue at the line once they clear.
                let held = |s: &StopLine| {
                    let (start, g) = s.green_before(w.phase[m].0);
                    let tau = (w.phase[m].0 - start).rem_euclid(s.cycle);
                    let cleared = self.walk_cleared.map_or(f64::NEG_INFINITY, |c| c[i][1].max(c[mv.to.0][0]));
                    match head_lag {
                        Some(h) if t - cleared < tau && tau < g && kg > critical => {
                            let since = t - cleared;
                            h.held_by((since + dt).min(g)) - h.held_by(since)
                        }
                        Some(h) if w.queued[m] > 1e-9 && tau < g => h.held_by((tau + dt).min(g)) - h.held_by(tau),
                        _ => 0.0,
                    }
                };
                let open = if self.walked[i][1] || self.walked[mv.to.0][0] {
                    0.0
                } else {
                    mv.signal.map_or(1.0, |s| (open_within(&s, amber(&s), w.phase[m].0, dt) - held(&s)).max(0.0) / dt)
                };
                // A lag carried past capacity draws the queue in the last cell past it too.
                let lift = if head_lag.is_some_and(HeadLag::past_capacity) && w.queued[m] > 1e-9 { open.max(1.0) } else { 1.0 };
                w.lift[g] = w.lift[g].max(lift);
                let offer = (d * last[m] / total * lift).min(last[m]).min(mv.lanes as f64 * fd.capacity * dt * open);
                w.offered[m] += offer;
                w.offering[m] = (v, open);
            }
        }
    }

    /// What link `j`'s first cell takes in: what it can, shared in proportion to the offers,
    /// which it gathers in the order of its feeds; a movement that gives way is held to its
    /// lanes' capacity at what the movements it gives way to offer.
    fn intake(&self, work: &[LinkScratch], j: usize, w: &mut Intake) {
        let (all, feeds, t, dt) = (self.links, self.feeds, self.t, self.dt);
        let (l, s) = (&all[j], &self.now[j]);
        let Intake { offers, flows, arriving, lagged, from_sources, .. } = w;
        offers.clear();
        for (f, &(i, m)) in feeds.into[j].iter().enumerate() {
            let offer = work[i].offered[m];
            if offer <= 0.0 {
                continue;
            }
            let (mv, (v, open)) = (&all[i].movements[m], work[i].offering[m]);
            let (offer, wait) = match &mv.yields {
                None => (offer, 0.0),
                Some(y) => {
                    let opposed = &feeds.opposed[j][f];
                    let queue = |&(o, n): &(usize, usize)| work[o].offered[n] > 0.0 && work[o].discharging[n];
                    if self.queue_clears_first && opposed.iter().any(queue) {
                        (0.0, 0.0)
                    } else if opposed.iter().any(|&(o, n)| !work[o].phase[n].1) {
                        let q = opposed.iter().map(|&(o, n)| work[o].offered[n]).sum::<f64>() / dt;
                        // A movement its capacity holds back has a queue in its cells, and a
                        // vehicle in a queue is not a lone driver.
                        let cap = mv.lanes as f64 * y.gap.capacity(q).min(self.curves[all[i].curve].capacity) * dt * open;
                        let wait = if self.giving_way_delay && offer < cap { y.gap.adams_delay(q) } else { 0.0 };
                        (offer.min(cap), wait)
                    } else {
                        (offer, 0.0)
                    }
                }
            };
            if offer > 0.0 {
                // The share of the offer that stood queued at the line, which goes first, and
                // what a lag carried past capacity sends beyond it.
                let stood = (work[i].queued.get(m).copied().unwrap_or(0.0) / offer).min(1.0);
                let over =
                    if self.head_lag.is_some_and(HeadLag::past_capacity) && !l.held { offer * (1.0 - 1.0 / open.max(1.0)) } else { 0.0 };
                offers.push((f, (From::Link(work[i].last_density, v, wait, stood, over), offer)));
            }
        }
        for &k in &feeds.sources[j] {
            if self.sources[k].1 > 0.0 {
                offers.push((usize::MAX, (From::Sources, self.sources[k].1)));
            }
        }
        if s.inbound > 0.0 {
            offers.push((usize::MAX, (From::Inbound, s.inbound)));
        }
        let asked: f64 = offers.iter().map(|o| o.1 .1).sum();
        // What crosses past capacity waits off the cells, so the first cell need not have room.
        let over: f64 = offers.iter().map(|o| if let From::Link(.., x) = o.1 .0 { x } else { 0.0 }).sum();
        let room = work[j].intake + over;
        let scale = if asked > room { room / asked } else { 1.0 };
        zero(flows, feeds.into[j].len());
        *arriving = 0.0;
        *from_sources = 0.0;
        lagged.clear();
        let (mut inbound, mut density, mut handed_in) = (s.inbound, s.arrived.1, None);
        // The latest any vehicle crossing onto the link by `c` reaches speed, or now.
        let tail = |c: f64, lagged: &[(f64, f64, f64, usize)]| {
            s.starting.iter().chain(lagged).filter(|b| b.2 <= c + 1e-9).map(|b| b.0).fold(t, f64::max)
        };
        // What a vehicle crossing on now slows behind the queue ahead that the cells do not charge.
        let approach = if work[j].approached { self.approach_slowing.get(j).copied().unwrap_or(0.0) } else { 0.0 };
        for &(f, (from, offer)) in offers.iter() {
            let flow = offer * scale;
            match from {
                From::Sources if !l.held && approach > 0.0 => {
                    let (lag, since) = (approach / dt, tail(t, lagged));
                    for (steps, n) in [(lag.floor(), flow * (1.0 - lag.fract())), (lag.floor() + 1.0, flow * lag.fract())] {
                        if n > 0.0 {
                            lagged.push(((t + steps * dt).max(since), n, t, usize::MAX));
                        }
                    }
                }
                From::Link(_, v, wait, stood, over)
                    if !l.held
                        && (self.start_up.is_some() || wait > 0.0 || stood * self.stood_slowing > 0.0 || approach > 0.0 || over > 0.0) =>
                {
                    // Whole steps of waiting, split between the two either side of the lag
                    // so that the mean wait is the lag. A vehicle giving way crosses once its
                    // wait is over, and none has reached speed before one that crossed ahead
                    // of it; those that stood queued cross first.
                    let start = self.start_up.map_or(0.0, |st| (st.lost(v) - st.lost(work[j].entry_speed)).max(0.0));
                    let crossed = t + wait;
                    let stood = if self.stood_slowing > 0.0 { stood } else { 0.0 };
                    for (part, slowing) in [(flow * stood, self.stood_slowing), (flow * (1.0 - stood), 0.0)] {
                        let lag = (start + wait + slowing + approach) / dt;
                        let since = tail(crossed, lagged);
                        for (steps, n) in [(lag.floor(), part * (1.0 - lag.fract())), (lag.floor() + 1.0, part * lag.fract())] {
                            if n > 0.0 {
                                lagged.push(((t + steps * dt).max(since), n, crossed, f));
                            }
                        }
                    }
                }
                _ => *arriving += flow,
            }
            let k = match from {
                From::Link(k, ..) => {
                    flows[f] = flow;
                    k
                }
                From::Sources => {
                    *from_sources += flow;
                    0.0
                }
                From::Inbound => {
                    inbound -= flow;
                    handed_in = Some(flow);
                    0.0
                }
            };
            if l.held {
                density += flow * k;
            }
        }
        w.asked_of_sources = offers.iter().filter(|o| o.1 .0 == From::Sources).map(|o| o.1 .1).sum();
        (w.inbound, w.arrived_density, w.handed_in) = (inbound, density, handed_in);
    }

    /// Link `i`'s cells moved on, from its state before the step and what crossed into and out
    /// of it, its totals in the log, and its count and peak after, left in `after` until the
    /// step ends. It reads only what the passes before it worked out, so it can be worked out
    /// again.
    fn second(&self, intake: &[Intake], i: usize, w: &mut LinkScratch, after: After<'_>) {
        let (l, s, t, dt) = (&self.links[i], &self.now[i], self.t, self.dt);
        let (feeds, fd) = (self.feeds, &self.curves[l.curve]);
        let jam = fd.jam;
        let into = &intake[i];
        let After { state: next, tally, .. } = after;
        next.cells.v.clone_from(&s.cells.v);
        next.cells.classes = s.cells.classes;
        next.starting.clone_from(&s.starting);
        next.queued.clone_from(&w.queued);
        (next.inbound, next.arrived) = (into.inbound, (s.arrived.0, into.arrived_density));
        zero(&mut w.sent, l.movements.len());
        for (m, mv) in l.movements.iter().enumerate() {
            w.sent[m] = intake[mv.to.0].flows[feeds.at[i][m]];
        }
        let n = next.cells.len();
        let classes = next.cells[0].len();
        // Flows between this link's cells, by movement, group by group, from the state
        // before the step: cell `c`'s flow of class `m` at `c · classes + m`.
        let moves = &mut w.moves;
        zero(moves, n.saturating_sub(1) * classes);
        for c in 0..n.saturating_sub(1) {
            let y = &mut moves[c * classes..(c + 1) * classes];
            for (g, group) in l.groups.iter().enumerate() {
                let total = held_in(group, &s.cells[c]);
                if total > 0.0 {
                    // A queue a head lag carries past capacity leaves each congested cell as
                    // much faster as it crosses the line, as far as the next cell has room.
                    let lift = match w.lift.get(g) {
                        Some(&x) if x > 1.0 && total / (l.cell_length * group.lanes) > fd.critical => x,
                        _ => 1.0,
                    };
                    let room = jam * l.cell_length * group.lanes - held_in(group, &s.cells[c + 1]);
                    let flow = (w.demand[g * n + c].min(w.supply[g * n + c + 1]) * lift).min(room.max(0.0));
                    for &m in &group.classes {
                        y[m] = flow * s.cells[c][m] / total;
                    }
                }
            }
        }
        let cells = &mut next.cells;
        for (c, y) in moves.chunks(classes.max(1)).enumerate() {
            for (k, &v) in y.iter().enumerate() {
                cells[c][k] -= v;
                cells[c + 1][k] += v;
            }
        }
        let mut left: f64 = moves.iter().sum();
        let last = cells.last_mut().unwrap();
        tally.exited = None;
        if l.movements.is_empty() {
            let total: f64 = last.iter().sum();
            let gone = w.leaving.min(total);
            last[0] -= gone;
            tally.exited = Some(gone);
            left += gone;
        } else {
            for (k, &v) in w.sent.iter().enumerate() {
                last[k] -= v;
                next.queued[k] = (next.queued[k] - v).max(0.0);
                left += v;
            }
        }
        *after.metres = self.log.link_metres[i] + left * l.cell_length;
        let logged = after.sent;
        logged.clone_from(&self.log.movement_sent[i]);
        if tally.exited.is_none() {
            logged.resize(w.sent.len(), 0.0);
            for (k, &v) in w.sent.iter().enumerate() {
                logged[k] += v;
            }
        }
        // Vehicles that have reached speed were let in when they crossed, so they enter the
        // first cell in order as it has room, without asking again, and no faster than its
        // lanes' capacity, so that those a slow start held back follow on behind it.
        next.starting.extend_from_slice(&into.lagged);
        // Vehicles that gave way may reach speed before others that crossed while they waited.
        next.starting.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut arriving = into.arriving;
        let mut gate =
            (jam * l.cell_length * l.lanes - next.cells[0].iter().sum::<f64>() - arriving).min(l.lanes * fd.capacity * dt).max(0.0);
        let mut done = 0;
        for batch in &mut next.starting {
            if batch.0 > t + 1e-9 || gate <= 0.0 {
                break;
            }
            let n = batch.1.min(gate);
            (batch.1, gate, arriving) = (batch.1 - n, gate - n, arriving + n);
            if batch.1 <= 1e-12 {
                done += 1;
            }
        }
        next.starting.drain(..done);
        tally.handed_out = None;
        tally.sunk = None;
        if let (Some(sink), false) = (l.sink, l.held) {
            if arriving > 0.0 {
                let gone = arriving * sink;
                arriving -= gone;
                tally.sunk = Some(gone);
            }
        }
        if arriving > 0.0 {
            if l.held {
                next.arrived.0 += arriving;
                tally.handed_out = Some(arriving);
            } else if l.movements.is_empty() {
                next.cells[0][0] += arriving;
            } else {
                assert!(!l.turns.is_empty(), "vehicles enter link {i}, which has no turning shares");
                for (k, &share) in l.turns.iter().enumerate() {
                    next.cells[0][k] += arriving * share;
                }
            }
        }
        // No cell sends more than it holds, since none is shorter than a wave's reach in a
        // step; this only takes back rounding.
        for c in &mut next.cells {
            for v in c.iter_mut() {
                if *v < 0.0 {
                    *v = 0.0;
                }
            }
        }
        tally.vehicles = next.cells.iter().flatten().sum::<f64>() + next.starting.iter().map(|s| s.1).sum::<f64>();
        tally.peak = 0.0;
        for c in &next.cells {
            for g in &l.groups {
                let k = g.classes.iter().map(|&m| c[m]).sum::<f64>() / (l.cell_length * g.lanes);
                tally.peak = tally.peak.max(k / jam);
            }
        }
        tally.handed_in = into.handed_in;
    }
}

/// The density of `l`'s cell `c`, in vehicles per metre per lane.
fn cell_density(l: &LinkState, c: &[f64]) -> f64 {
    c.iter().sum::<f64>() / (l.cell_length * l.lanes)
}

/// The vehicles of `g`'s movements in cell `c`.
fn held_in(g: &Group, c: &[f64]) -> f64 {
    g.classes.iter().map(|&m| c[m]).sum()
}

/// Links at or above which a step's passes over each link alone are spread over the machine's
/// cores; below it the threads cost more than they save. Each link's figures are worked out
/// from its own state alone, so the result is the same either way.
const PARALLEL_LINKS: usize = 4096;

/// Items of one or more slices of one item a link, split together into runs of links.
trait Runs: Sized + Send {
    fn len(&self) -> usize;
    fn split_at(self, at: usize) -> (Self, Self);
}

impl<T: Send> Runs for &mut [T] {
    fn len(&self) -> usize {
        <[T]>::len(self)
    }

    fn split_at(self, at: usize) -> (Self, Self) {
        self.split_at_mut(at)
    }
}

impl<A: Runs, B: Runs> Runs for (A, B) {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn split_at(self, at: usize) -> (Self, Self) {
        let ((a, b), (c, d)) = (self.0.split_at(at), self.1.split_at(at));
        ((a, c), (b, d))
    }
}

/// Calls `f` with runs of links' items, each with the index of its first link: one run of
/// every link, or spread over the machine's cores when `f` works out at least
/// [`PARALLEL_LINKS`] of them, `busy`.
fn each_link<R: Runs>(busy: usize, items: R, f: impl Fn(usize, R) + Sync) {
    let threads = if busy < PARALLEL_LINKS { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get()) };
    if threads <= 1 {
        return f(0, items);
    }
    let run = items.len().div_ceil(threads);
    let f = &f;
    std::thread::scope(|scope| {
        let (mut rest, mut at) = (items, 0);
        while rest.len() > 0 {
            let take = run.min(rest.len());
            let (this, after) = rest.split_at(take);
            scope.spawn(move || f(at, this));
            (rest, at) = (after, at + run);
        }
    });
}

/// Makes `v` `n` zeros, keeping its room.
fn zero(v: &mut Vec<f64>, n: usize) {
    v.clear();
    v.resize(n, 0.0);
}

/// A link's lane groups, from the movements each lane serves: lanes that serve a movement in
/// common, directly or through another lane, are one group. With no movements, every lane is
/// one group of the single class. A lane that serves nothing is in no group.
fn lane_groups(serves: &[Vec<usize>], movements: usize) -> Vec<Group> {
    if movements == 0 {
        return vec![Group { lanes: serves.len() as f64, classes: vec![0] }];
    }
    // Each movement's group, merged until no lane serves movements of two groups.
    let mut of: Vec<usize> = (0..movements).collect();
    loop {
        let mut merged = false;
        for s in serves {
            for w in s.windows(2) {
                let (a, b) = (of[w[0]], of[w[1]]);
                if a != b {
                    of.iter_mut().filter(|g| **g == b).for_each(|g| *g = a);
                    merged = true;
                }
            }
        }
        if !merged {
            break;
        }
    }
    let mut labels: Vec<usize> = of.clone();
    labels.sort_unstable();
    labels.dedup();
    labels
        .into_iter()
        .map(|label| Group {
            lanes: serves.iter().filter(|s| s.first().is_some_and(|&m| of[m] == label)).count() as f64,
            classes: (0..movements).filter(|&m| of[m] == label).collect(),
        })
        .collect()
}

/// Where flow offered into a link's first cell comes from: a link, with its last cell's density,
/// the speed the offering movement's group there runs at, the seconds a vehicle giving way
/// waits for its gap, the share of the offer that stood queued at the line and what of it a
/// head lag carried past capacity sends beyond the link's capacity; the link's sources; or
/// vehicles handed back onto it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum From {
    Link(f64, f64, f64, f64, f64),
    Sources,
    Inbound,
}

/// Flow offered into a link's first cell, in vehicles.
type Offer = (From, f64);

/// Seconds of the step from `u` seconds into `line`'s cycle during which it is green or in the
/// first `amber` seconds of an amber; `dt` is at most one cycle.
fn open_within(line: &StopLine, amber: f64, u: f64, dt: f64) -> f64 {
    let c = line.cycle;
    let window = [(u, (u + dt).min(c)), (0.0, (u + dt - c).max(0.0))];
    let mut green = 0.0;
    for (g0, g1) in line.greens() {
        let end = g0 + (g1 - g0).rem_euclid(c) + amber;
        for &(a, b) in &window {
            for (o0, o1) in [(g0, end.min(c)), (0.0, (end - c).max(0.0))] {
                green += (b.min(o1) - a.max(o0)).max(0.0);
            }
        }
    }
    green
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: IdmParams = IdmParams { v0: 19.99, t: 1.114, a: 3.814, b: 1.086, delta: 4.0, s0: 2.983, s1: 0.0, length: 5.0 };

    /// A straight road of `n` links of `length` m and `lanes` lanes, one after the other.
    fn road(n: usize, length: f64, lanes: usize) -> (LaneGraph, Vec<LinkId>) {
        let mut g = LaneGraph::new();
        let js: Vec<_> = (0..=n).map(|i| g.add_junction([i as f64 * length, 0.0])).collect();
        let links: Vec<LinkId> = js.windows(2).map(|w| g.add_link(w[0], w[1], length, lanes)).collect();
        for w in links.windows(2) {
            let (a, b) = (g.link(w[0]).lanes.clone(), g.link(w[1]).lanes.clone());
            for (x, y) in a.into_iter().zip(b) {
                g.connect(x, y);
            }
        }
        (g, links)
    }

    fn sim(g: LaneGraph, links: &[LinkId]) -> MesoSim {
        let mut s = MesoSim::new(g, FlowDensity::from_idm(&P), 1.0);
        for w in links.windows(2) {
            s.set_turns(w[0], &[(w[1], 1.0)]);
        }
        s
    }

    /// A two-lane link whose kerb lane goes on and whose outer lane turns off, each onto a link
    /// of one lane: the sim, and the links in, on and off.
    fn fork() -> (MesoSim, LinkId, LinkId, LinkId) {
        let mut g = LaneGraph::new();
        let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([200.0, 0.0]));
        let (c, d) = (g.add_junction([400.0, 0.0]), g.add_junction([200.0, 200.0]));
        let (into, on, off) = (g.add_link(a, b, 200.0, 2), g.add_link(b, c, 200.0, 1), g.add_link(b, d, 200.0, 1));
        g.connect(g.link(into).lanes[0], g.link(on).lanes[0]);
        g.connect(g.link(into).lanes[1], g.link(off).lanes[0]);
        (MesoSim::new(g, FlowDensity::from_idm(&P), 1.0), into, on, off)
    }

    #[test]
    fn the_curve_is_zero_at_both_ends_and_peaks_between() {
        let fd = FlowDensity::from_idm(&P);
        assert_eq!(fd.flow(0.0), 0.0);
        assert_eq!(fd.flow(fd.jam()), 0.0);
        assert!(fd.critical() > 0.0 && fd.critical() < fd.jam());
        assert!((fd.flow(fd.critical()) - fd.capacity()).abs() < 1e-12);
        // No wave outruns a free-flowing car, and a light road flows at nearly v0.
        assert!(fd.wave() <= P.v0 + 1e-6, "wave {}", fd.wave());
        let k = 0.001;
        assert!(fd.flow(k) / k > 0.95 * P.v0);
    }

    #[test]
    fn demand_rises_to_capacity_and_supply_falls_from_it() {
        let fd = FlowDensity::from_idm(&P);
        let (lo, hi) = (0.5 * fd.critical(), 0.5 * (fd.critical() + fd.jam()));
        assert_eq!(fd.demand(hi), fd.capacity());
        assert_eq!(fd.supply(lo), fd.capacity());
        assert!(fd.demand(lo) < fd.capacity() && fd.supply(hi) < fd.capacity());
    }

    #[test]
    fn a_cell_is_no_shorter_than_a_wave_travels_in_a_step() {
        let (g, links) = road(1, 200.0, 2);
        let s = sim(g, &links);
        let cells = s.densities(links[0]).len();
        assert_eq!(cells, (200.0 / s.flow_density().wave()).floor() as usize);
    }

    #[test]
    fn a_slower_curve_loads_the_cells_already_built_and_a_faster_one_is_refused() {
        let (g, links) = road(1, 200.0, 2);
        let mut s = sim(g, &links);
        let cells = s.densities(links[0]).len();
        let slow = FlowDensity::from_idm(&IdmParams { v0: 15.0, ..P });
        assert!(slow.wave() < s.flow_density().wave());
        s.set_flow_density(slow.clone()).unwrap();
        assert_eq!((s.flow_density(), s.densities(links[0]).len()), (&slow, cells));
        assert!(s.set_flow_density(FlowDensity::from_idm(&IdmParams { v0: 30.0, ..P })).is_err());
    }

    #[test]
    fn a_link_given_a_slower_curve_loads_by_it_and_the_rest_by_the_run_s() {
        let (g, links) = road(3, 200.0, 2);
        let mut s = sim(g, &links);
        let (run, slow) = (s.flow_density().clone(), FlowDensity::from_idm(&IdmParams { v0: 10.0, ..P }));
        s.set_link_flow_density(links[1], slow.clone()).unwrap();
        assert_eq!([0, 1, 2].map(|i| s.link_flow_density(links[i]) == &slow), [false, true, false]);
        assert!(s.set_link_flow_density(links[1], FlowDensity::from_idm(&IdmParams { v0: 30.0, ..P })).is_err());
        let free: Vec<f64> = crate::assign::arcs(&s).iter().map(|a| a.free_time).collect();
        assert!((free[1] - 200.0 / 10.0).abs() < 1e-9 && (free[0] - 200.0 / run.free_speed()).abs() < 1e-9, "{free:?}");
        // The same flow crosses the slower link denser.
        s.add_source(Source { link: links[0], headway: 6.0, start: 0.0 });
        s.run_until(600.0);
        let mean = |l: LinkId| s.densities(l).iter().sum::<f64>() / s.densities(l).len() as f64;
        assert!(mean(links[1]) > 1.2 * mean(links[2]), "{} against {}", mean(links[1]), mean(links[2]));
        s.set_flow_density(run.clone()).unwrap();
        assert_eq!(s.link_flow_density(links[1]), &run);
    }

    #[test]
    #[should_panic(expected = "shorter than one")]
    fn a_link_shorter_than_a_cell_is_refused() {
        let (g, links) = road(1, 10.0, 1);
        sim(g, &links);
    }

    #[test]
    fn vehicles_are_conserved() {
        let (g, links) = road(3, 200.0, 2);
        let mut s = sim(g, &links);
        s.add_source(Source { link: links[0], headway: 1.5, start: 0.0 });
        s.run_until(300.0);
        let on = s.vehicles();
        assert!((s.log().entered - s.log().exited - on).abs() < 1e-9, "{:?}, {on} on", s.log());
        assert!((s.log().entered + s.waiting() - 200.0).abs() < 1e-9, "{} entered, {} waiting", s.log().entered, s.waiting());
    }

    #[test]
    fn vehicles_that_cross_the_road_log_each_link_s_length_apiece() {
        let (g, links) = road(3, 200.0, 2);
        let mut s = sim(g, &links);
        s.add_source(Source { link: links[0], headway: 3.0, start: 0.0 });
        s.run_until(300.0);
        s.set_demand(0.0);
        s.run_until(3600.0);
        assert!(s.vehicles() < 1e-6, "{} still on", s.vehicles());
        for l in &links {
            let m = s.log().link_metres[l.0];
            assert!((m / (200.0 * s.log().entered) - 1.0).abs() < 1e-6, "{m} m on link {}", l.0);
        }
    }

    #[test]
    fn demand_scales_what_sources_send_from_when_it_is_set() {
        let (g, links) = road(3, 200.0, 2);
        let mut s = sim(g, &links);
        s.add_source(Source { link: links[0], headway: 6.0, start: 0.0 });
        s.run_until(300.0);
        s.set_demand(0.5);
        s.run_until(600.0);
        s.set_demand(0.0);
        s.run_until(900.0);
        // 50 in the first five minutes, 25 in the next, none after.
        assert!((s.log().entered + s.waiting() - 75.0).abs() < 1e-9, "{} entered, {} waiting", s.log().entered, s.waiting());
    }

    #[test]
    fn a_source_s_rate_can_be_set_and_stopped() {
        let (g, links) = road(3, 200.0, 2);
        let mut s = sim(g, &links);
        s.add_source(Source { link: links[0], headway: 6.0, start: 0.0 });
        s.run_until(300.0);
        s.set_source_rate(links[0], 1.0 / 3.0);
        s.run_until(600.0);
        s.set_source_rate(links[0], 0.0);
        s.run_until(900.0);
        // 50 in the first five minutes, 100 in the next, none after.
        assert!((s.log().entered + s.waiting() - 150.0).abs() < 1e-9, "{} entered, {} waiting", s.log().entered, s.waiting());
    }

    #[test]
    fn light_traffic_crosses_at_nearly_free_speed() {
        let (g, links) = road(3, 200.0, 1);
        let mut s = sim(g, &links);
        s.add_source(Source { link: links[0], headway: 30.0, start: 0.0 });
        s.run_until(3600.0);
        // Little's law: mean time on the road is vehicle-seconds over vehicles through it.
        let time = s.log().vehicle_seconds / s.log().entered;
        let free = 600.0 / P.v0;
        // The scheme's numerical diffusion lets a few arrive early, so the bound is two-sided.
        assert!((time / free - 1.0).abs() < 0.1, "{time:.1} s against {free:.1} s free");
    }

    #[test]
    fn a_red_line_queues_back_to_jam_and_holds_the_source() {
        let (g, links) = road(2, 200.0, 1);
        let lane = g.link(links[0]).lanes[0];
        let mut s = sim(g, &links);
        s.add_stop_line(StopLine { lane, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 0.0, amber: 0.0, hold: None });
        s.add_source(Source { link: links[0], headway: 2.0, start: 0.0 });
        s.run_until(600.0);
        let jam = s.flow_density().jam();
        assert!(s.densities(links[0]).iter().all(|&k| k > 0.99 * jam), "{:?}", s.densities(links[0]));
        assert_eq!(s.link_vehicles(links[1]), 0.0);
        assert!(s.log().peak_occupancy <= 1.0 + 1e-12);
        assert!(s.waiting() > 0.0);
    }

    #[test]
    fn a_saturated_line_serves_capacity_for_its_share_of_green() {
        let (g, links) = road(2, 200.0, 2);
        let lane = |i| g.link(links[0]).lanes[i];
        let (a, b) = (lane(0), lane(1));
        let mut s = sim(g, &links);
        for lane in [a, b] {
            s.add_stop_line(StopLine { lane, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 27.0, amber: 3.0, hold: None });
        }
        s.add_source(Source { link: links[0], headway: 0.5, start: 0.0 });
        s.run_until(600.0);
        let before = s.log().exited + s.link_vehicles(links[1]);
        s.run_until(1200.0);
        let served = (s.log().exited + s.link_vehicles(links[1]) - before) / 600.0;
        let expect = 2.0 * s.flow_density().capacity() * 27.0 / 60.0;
        assert!((served - expect).abs() < 0.02 * expect, "{served:.4} veh/s against {expect:.4}");
    }

    #[test]
    fn a_saturated_line_with_a_stop_decision_serves_capacity_for_its_green_and_the_leaving_queue_s_amber() {
        // A queue still leaving when the amber comes uses what its speed on the curve's wave
        // gives, short of what macro prices the movement at, and the more short the green.
        for green in [25.0, 8.0] {
            let (g, links) = road(2, 200.0, 1);
            let lane = g.link(links[0]).lanes[0];
            let mut s = sim(g, &links);
            s.set_stop_decision(StopDecision { reaction: 1.0, deceleration: 3.07 });
            let line = StopLine { lane, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: green, amber: 5.0, hold: None };
            s.add_stop_line(line);
            s.add_source(Source { link: links[0], headway: 1.0, start: 0.0 });
            s.run_until(600.0);
            let before = s.log().exited + s.link_vehicles(links[1]);
            s.run_until(1200.0);
            let served = (s.log().exited + s.link_vehicles(links[1]) - before) / 600.0;
            let share = s.open_share(&s.movements(links[0])[0]);
            let open = (green + s.leaving_queue_amber(&line)) / 60.0;
            assert!(open < share && share < (green + 5.0) / 60.0, "green {green}: open {open:.4}, priced {share:.4}");
            let expect = s.flow_density().capacity() * open;
            assert!((served - expect).abs() < 0.02 * expect, "green {green}: {served:.4} veh/s against {expect:.4}");
        }
    }

    #[test]
    fn a_slower_head_costs_a_released_queue_more_the_longer_it_leaves_until_it_settles() {
        let same = HeadLag::from_idm(&P, P.a);
        assert!([0.0, 5.0, 50.0, 500.0].iter().all(|&t| same.at(t).abs() < 1e-9));
        let h = HeadLag::from_idm(&P, 1.9);
        let lags: Vec<f64> = [0.0, 3.0, 8.0, 20.0, 50.0, 100.0, 500.0].iter().map(|&t| h.at(t)).collect();
        assert_eq!(lags[0], 0.0, "the head crosses as the queue begins to leave");
        assert!(lags.windows(2).all(|w| w[1] >= w[0]), "{lags:?}");
        assert!((1.2..1.4).contains(&lags[2]), "8 s in: {:.3}", lags[2]);
        assert!((1.8..1.9).contains(&lags[5]) && lags[6] - lags[5] < 0.02, "{lags:?}");
    }

    #[test]
    fn a_head_standing_s0_back_lags_by_its_way_to_the_line_and_the_lag_dips_as_the_queue_closes() {
        let at_line = HeadLag::from_idm(&P, 1.9);
        let h = HeadLag::from_standing_idm(&P, 1.9);
        // The head covers s0 from rest at no more than 1.9 m/s².
        let least = (2.0 * P.s0 / 1.9).sqrt();
        assert!(h.at(0.0) >= least && h.at(0.0) < 2.0 * least, "{:.3}", h.at(0.0));
        assert!(h.at(3.0) < h.at(0.0), "the next car closes on a head that started back");
        assert!((0..60).all(|i| h.at(i as f64 * 5.0) > at_line.at(i as f64 * 5.0)));
        assert_eq!(h.held_by(1.0), 1.0, "the line is shut until the head arrives");
        let r = h.clone().rising();
        let lags: Vec<f64> = (0..200).map(|i| r.at(i as f64)).collect();
        assert!(lags.windows(2).all(|w| w[1] >= w[0] - 1e-12));
        assert_eq!(r.at(0.0), h.at(0.0));
        assert_eq!(r.at(500.0), h.at(500.0));
    }

    /// Vehicles a second a saturated line green for `green` of a 60 s cycle serves with `lag`,
    /// and the share of the cycle macro prices it open for.
    fn served_with(lag: HeadLag, green: f64) -> (f64, f64) {
        let (g, links) = road(2, 200.0, 1);
        let lane = g.link(links[0]).lanes[0];
        let mut s = sim(g, &links);
        s.set_head_lag(lag);
        s.add_stop_line(StopLine { lane, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: green, amber: 0.0, hold: None });
        s.add_source(Source { link: links[0], headway: 1.0, start: 0.0 });
        s.run_until(600.0);
        let before = s.log().exited + s.link_vehicles(links[1]);
        s.run_until(1200.0);
        let served = (s.log().exited + s.link_vehicles(links[1]) - before) / 600.0;
        (served, s.open_share(&s.movements(links[0])[0]))
    }

    #[test]
    fn a_saturated_line_with_a_head_lag_serves_capacity_for_its_green_less_the_lag() {
        let capacity = FlowDensity::from_idm(&P).capacity();
        for (green, standing) in [(27.0, false), (8.0, false), (27.0, true), (8.0, true)] {
            let lag = if standing { HeadLag::from_standing_idm(&P, 1.9).rising() } else { HeadLag::from_idm(&P, 1.9) };
            let open = (green - lag.held_by(green)) / 60.0;
            let (served, priced) = served_with(lag, green);
            assert!((priced - open).abs() < 1e-12, "green {green}: macro prices the lag too");
            let expect = capacity * open;
            assert!((served - expect).abs() < 0.02 * expect, "green {green}: {served:.4} veh/s against {expect:.4}");
        }
    }

    #[test]
    fn a_line_does_not_carry_a_head_lag_s_dip_past_capacity() {
        for green in [27.0, 8.0] {
            let standing = HeadLag::from_standing_idm(&P, 1.9);
            let (dipping, _) = served_with(standing.clone(), green);
            let (rising, _) = served_with(standing.rising(), green);
            assert!((dipping - rising).abs() < 0.01 * rising, "green {green}: {dipping:.4} against {rising:.4}");
        }
    }

    #[test]
    fn a_lag_against_capacity_rises_with_the_head_then_falls_as_the_queue_closes_up() {
        let capacity = FlowDensity::from_idm(&P).capacity();
        let h = HeadLag::against_capacity(&P, 1.9, capacity);
        assert!(h.past_capacity() && !HeadLag::from_idm(&P, 1.9).past_capacity());
        assert_eq!(h.at(0.0), 0.0, "the head crosses as the queue begins to leave");
        let lags: Vec<f64> = (0..120).map(|i| h.at(i as f64)).collect();
        let peak = lags.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        assert!(peak > HeadLag::from_idm(&P, 1.9).at(5.0), "{peak:.3}");
        assert!(lags[119] < peak - 1.0, "{:.3} against a peak of {peak:.3}", lags[119]);
    }

    #[test]
    fn a_line_carries_a_lag_against_capacity_past_capacity_while_it_falls() {
        let capacity = FlowDensity::from_idm(&P).capacity();
        let lag = HeadLag::against_capacity(&P, 1.9, capacity);
        let green = 40.0;
        let open = (green - lag.held_by(green)) / 60.0;
        let (served, priced) = served_with(lag.clone(), green);
        assert!((priced - open).abs() < 1e-12, "macro prices the lag too");
        let expect = capacity * open;
        assert!((served - expect).abs() < 0.02 * expect, "{served:.4} veh/s against {expect:.4}");
        let (held, _) = served_with(lag.rising(), green);
        assert!(served > held * 1.02, "{served:.4} carried against {held:.4} held at its peak");
    }

    #[test]
    fn a_leaving_queue_runs_from_the_critical_density_at_the_line_to_jam_past_the_wave() {
        let fd = FlowDensity::from_idm(&P);
        assert!((fd.leaving_queue(0.0, 10.0) - fd.critical()).abs() < 0.01 * fd.critical());
        assert_eq!(fd.leaving_queue(fd.wave() * 10.0 + 1.0, 10.0), fd.jam());
        let ks: Vec<f64> = [5.0, 15.0, 25.0, 30.0].iter().map(|&x| fd.leaving_queue(x, 10.0)).collect();
        assert!(ks.windows(2).all(|w| w[0] < w[1]), "{ks:?}");
        // The longer the queue has been leaving, the thinner it is at a given distance.
        assert!(fd.leaving_queue(20.0, 20.0) < fd.leaving_queue(20.0, 10.0));
    }

    #[test]
    fn a_leaving_queue_uses_less_amber_the_shorter_the_green() {
        let (g, links) = road(2, 200.0, 1);
        let lane = g.link(links[0]).lanes[0];
        let mut s = MesoSim::new(g, FlowDensity::from_idm(&P), 1.0);
        let line = |green: f64| StopLine { lane, cycle: 90.0, offset: 0.0, green_start: 0.0, green_end: green, amber: 5.0, hold: None };
        assert_eq!(s.leaving_queue_amber(&line(8.0)), 0.0);
        s.set_stop_decision(StopDecision { reaction: 1.0, deceleration: 3.07 });
        let at_capacity = s.amber_used(&line(8.0), s.flow_density().capacity() / s.flow_density().critical());
        let used: Vec<f64> = [5.0, 8.0, 12.0, 25.0, 60.0].iter().map(|&g| s.leaving_queue_amber(&line(g))).collect();
        assert!(used.windows(2).all(|w| w[0] < w[1]), "{used:?}");
        assert!(used[0] > 1.0 && used[4] < at_capacity, "{used:?} against {at_capacity:.3}");
    }

    #[test]
    fn a_diverge_splits_by_its_turning_shares() {
        let (mut s, into, on, off) = fork();
        s.set_turns(into, &[(on, 3.0), (off, 1.0)]);
        s.add_source(Source { link: into, headway: 4.0, start: 0.0 });
        s.run_until(1200.0);
        let (x, y) = (s.link_vehicles(on), s.link_vehicles(off));
        assert!(x > 0.0 && y > 0.0);
        // Both links are light and equally long, so what is on each splits as the shares do.
        assert!((x / y - 3.0).abs() < 0.05, "{x:.3} on, {y:.3} off");
    }

    #[test]
    fn a_held_movement_lets_the_others_go_until_its_vehicles_fill_the_cell() {
        let (mut s, into, on, off) = fork();
        let l1 = s.graph().link(into).lanes[1];
        s.add_stop_line(StopLine { lane: l1, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 0.0, amber: 0.0, hold: None });
        s.set_turns(into, &[(on, 9.0), (off, 1.0)]);
        s.add_source(Source { link: into, headway: 4.0, start: 0.0 });
        s.run_until(120.0);
        assert_eq!(s.link_vehicles(off), 0.0);
        let early = s.log().exited + s.link_vehicles(on);
        assert!(early > 15.0, "{early:.1} went on in two minutes");
        // In time the held vehicles fill the link, and nothing goes on.
        s.run_until(3600.0);
        let late = s.log().exited + s.link_vehicles(on);
        s.run_until(3700.0);
        assert!(s.log().exited + s.link_vehicles(on) - late < 1.0);
        // What holds the link is the held movement's vehicles.
        let by = s.movement_vehicles(into);
        let held = s.movements(into).iter().position(|m| m.to == off).unwrap();
        assert!((by.iter().sum::<f64>() - s.link_vehicles(into)).abs() < 1e-9);
        assert!(by[held] > 0.9 * s.link_vehicles(into), "{by:?}");
    }

    #[test]
    fn a_lane_that_feeds_two_lanes_of_the_next_link_counts_once() {
        // The inner lane feeds both the inner lane and a third lane on the link after, as a lane
        // into a left-turn lane does; the movement has two lanes, not three.
        let mut g = LaneGraph::new();
        let (j0, j1, j2) = (g.add_junction([0.0, 0.0]), g.add_junction([200.0, 0.0]), g.add_junction([400.0, 0.0]));
        let (x, y) = (g.add_link(j0, j1, 200.0, 2), g.add_link(j1, j2, 200.0, 3));
        let (xl, yl) = (g.link(x).lanes.clone(), g.link(y).lanes.clone());
        g.connect(xl[0], yl[0]);
        g.connect(xl[1], yl[1]);
        g.connect(xl[1], yl[2]);
        let s = MesoSim::new(g, FlowDensity::from_idm(&P), 1.0);
        assert_eq!(s.movements(x).len(), 1);
        assert_eq!(s.movements(x)[0].lanes, 2);
    }

    #[test]
    fn a_held_movement_in_lanes_of_its_own_holds_back_none_of_the_others_until_they_fill() {
        // Half of a vehicle a second turns off, so the held lane fills back to the link's
        // entrance after about fifty seconds; from then the link takes in nothing, as a full
        // turning lane spills back. Before that the movement going on runs as if none were held.
        // The link it goes on to is held open, so what it takes in is what went on.
        let went_on = |hold: bool, t: f64| {
            let (mut s, into, on, off) = fork();
            if hold {
                let l1 = s.graph().link(into).lanes[1];
                s.add_stop_line(StopLine { lane: l1, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 0.0, amber: 0.0, hold: None });
            }
            s.set_turns(into, &[(on, 1.0), (off, 1.0)]);
            s.add_source(Source { link: into, headway: 1.0, start: 0.0 });
            s.hold(on);
            let mut n = 0.0;
            while s.time() + 1e-9 < t {
                s.set_room(on, f64::INFINITY);
                s.step();
                n += s.take_arrivals(on).0;
            }
            n
        };
        let (free, held) = (went_on(false, 40.0), went_on(true, 40.0));
        assert!(free > 10.0 && (held - free).abs() < 1e-9, "{free:.3} went on free, {held:.3} held");
        let (free, held) = (went_on(false, 120.0), went_on(true, 120.0));
        assert!(held < free - 10.0, "{free:.3} went on free, {held:.3} held");
    }

    /// Vehicles the log says are on the network, which must be what its cells hold.
    fn balance(s: &MesoSim) -> f64 {
        let l = s.log();
        l.entered + l.handed_in - l.exited - l.handed_out - s.vehicles()
    }

    #[test]
    fn a_held_link_takes_only_its_room_and_keeps_what_it_takes_for_collection() {
        let (g, links) = road(3, 200.0, 1);
        let mut s = sim(g, &links);
        s.add_source(Source { link: links[0], headway: 2.0, start: 0.0 });
        assert!(s.hold(links[1]).iter().all(|&n| n == 0.0));
        let mut collected = 0.0;
        for _ in 0..300 {
            s.set_room(links[1], 0.2);
            s.step();
            let (n, k) = s.take_arrivals(links[1]);
            assert!(n <= 0.2 + 1e-12 && k >= 0.0 && k <= s.flow_density().jam());
            collected += n;
        }
        // Held links pass nothing on themselves, so the link after stays empty.
        assert_eq!(s.link_vehicles(links[2]), 0.0);
        assert!((collected - s.log().handed_out).abs() < 1e-9);
        assert!(collected > 0.19 * 299.0, "{collected:.1} collected");
        // A room below the inflow queues the rest back up the link before.
        assert!(s.densities(links[0]).last().unwrap() > &s.flow_density().critical());
        assert!(balance(&s).abs() < 1e-9, "{:?}", s.log());
    }

    #[test]
    fn a_step_worked_out_ahead_ends_the_same_whatever_changes_between() {
        // A road with a turn off it after its third link, and apart from it a crossing where a
        // minor road gives way to a side road.
        let (mut g, links) = road(6, 200.0, 1);
        let end = g.add_junction([600.0, 200.0]);
        let off = g.add_link(g.link(links[2]).to, end, 200.0, 1);
        g.connect(g.link(links[2]).lanes[0], g.link(off).lanes[0]);
        let at = |g: &mut LaneGraph, x: f64, y: f64| g.add_junction([x, y]);
        let (a, x, c, d, e) = (
            at(&mut g, 0.0, -600.0),
            at(&mut g, 0.0, -400.0),
            at(&mut g, 0.0, -200.0),
            at(&mut g, -200.0, -400.0),
            at(&mut g, 200.0, -400.0),
        );
        let (side, cross, minor, minor_out) =
            (g.add_link(a, x, 200.0, 1), g.add_link(x, c, 200.0, 1), g.add_link(d, x, 200.0, 1), g.add_link(x, e, 200.0, 1));
        g.connect(g.link(side).lanes[0], g.link(cross).lanes[0]);
        g.connect(g.link(minor).lanes[0], g.link(minor_out).lanes[0]);
        let mut plain = MesoSim::new(g, FlowDensity::from_idm(&P), 1.0);
        plain.set_turns(side, &[(cross, 1.0)]);
        plain.set_turns(minor, &[(minor_out, 1.0)]);
        plain.set_yield(minor, minor_out, &[(side, cross)], GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 });
        plain.set_giving_way_delay(true);
        plain.add_source(Source { link: side, headway: 2.0, start: 0.0 });
        plain.add_source(Source { link: minor, headway: 3.0, start: 0.0 });
        for w in links.windows(2) {
            if w[0] != links[2] {
                plain.set_turns(w[0], &[(w[1], 1.0)]);
            }
        }
        plain.set_turns(links[2], &[(links[3], 0.7), (off, 0.3)]);
        plain.set_start_up(StartUp::from_idm(&P));
        plain.add_source(Source { link: links[0], headway: 1.5, start: 0.0 });
        // Lines out of the links before those that take vehicles in, so that a step works out
        // a queue leaving them again without what it worked out ahead for it first.
        plain.set_stop_decision(StopDecision { reaction: 1.0, deceleration: 3.07 });
        for l in [links[0], links[2]] {
            let lane = plain.graph().link(l).lanes[0];
            plain.add_stop_line(StopLine { lane, cycle: 40.0, offset: 0.0, green_start: 0.0, green_end: 22.0, amber: 3.0, hold: None });
        }
        let mut ahead = plain.clone();
        let parts = 5;
        let state = |s: &MesoSim| {
            let each = |l: &LinkId| (s.densities(*l), s.inbound(*l), s.starting(*l), s.now[l.0].queued.clone());
            (s.log().clone(), s.waiting(), links.iter().chain([&off, &side, &cross, &minor, &minor_out]).map(each).collect::<Vec<_>>())
        };
        let (mut taken, mut taken_ahead) = (Vec::new(), Vec::new());
        for k in 0..300 {
            for (s, taken) in [(&mut plain, &mut taken), (&mut ahead, &mut taken_ahead)] {
                // Room is offered only every other step, and arrivals collected after the steps
                // between, so that some steps go on what was worked out ahead of a hold or a
                // collection.
                if s.is_held(links[3]) && k % 2 == 0 {
                    s.set_room(links[3], 0.1 + 0.05 * (k % 7) as f64);
                }
                s.step();
                if k % 2 == 1 {
                    taken.push(s.take_arrivals(links[3]));
                }
            }
            for part in 0..parts {
                ahead.work_ahead(part, parts);
                for (s, taken) in [(&mut plain, &mut taken), (&mut ahead, &mut taken_ahead)] {
                    match (k % 40, part) {
                        (3, 1) => s.hand_in(links[1], 0.4),
                        (9, 4) => s.set_turns(links[2], &[(links[3], 0.5 + (k % 3) as f64 * 0.2), (off, 0.3)]),
                        (15, 3) => s.set_demand(0.5 + (k % 3) as f64 * 0.4),
                        (12, 2) | (18, 2) => s.set_crossing_in_use(links[2], true, k % 40 == 12),
                        (5, 3) | (24, 0) => s.set_crossing_in_use(off, false, k % 40 == 5),
                        (20, 4) if !s.is_held(links[3]) => _ = s.hold(links[3]),
                        (33, 1) if s.is_held(links[3]) => {
                            taken.push(s.take_arrivals(links[3]));
                            s.release(links[3], &[(50.0, 0.6)]);
                        }
                        (26, 4) if !s.is_held(side) => _ = s.hold(side),
                        (36, 1) if s.is_held(side) => {
                            taken.push(s.take_arrivals(side));
                            s.release(side, &[]);
                        }
                        (_, 4) if s.is_held(links[3]) && k % 2 == 0 => taken.push(s.take_arrivals(links[3])),
                        _ => {}
                    }
                }
            }
            assert!(state(&plain) == state(&ahead) && taken == taken_ahead, "step {k}");
        }
        assert!(plain.log().handed_out > 0.0 && plain.log().handed_in > 0.0, "{:?}", plain.log());
    }

    #[test]
    fn vehicles_handed_back_enter_as_room_allows_and_are_conserved() {
        let (g, links) = road(2, 200.0, 1);
        let mut s = sim(g, &links);
        s.hand_in(links[1], 30.0);
        assert_eq!(s.handed_back(), 30.0);
        s.run_until(30.0);
        // A first cell takes at most capacity a step.
        assert!(s.log().handed_in <= 30.0 * s.flow_density().capacity() + 1e-9);
        s.run_until(300.0);
        assert!(s.handed_back() < 1e-9);
        assert!((s.log().exited - 30.0).abs() < 1e-6, "{:?}", s.log());
        assert!(balance(&s).abs() < 1e-9);
    }

    #[test]
    fn holding_and_releasing_a_link_keeps_its_vehicles() {
        let (g, links) = road(3, 200.0, 1);
        let mut s = sim(g, &links);
        s.add_source(Source { link: links[0], headway: 3.0, start: 0.0 });
        s.run_until(60.0);
        let before = s.link_vehicles(links[1]);
        let held = s.hold(links[1]);
        assert!((held.iter().sum::<f64>() - before).abs() < 1e-9 && before > 0.0);
        assert_eq!(s.link_vehicles(links[1]), 0.0);
        let cell = s.cell_length(links[1]);
        let back: Vec<(f64, f64)> = held.iter().enumerate().map(|(c, &n)| ((c as f64 + 0.5) * cell, n)).collect();
        s.release(links[1], &back);
        assert!((s.link_vehicles(links[1]) - before).abs() < 1e-9);
        assert_eq!(s.densities(links[1]).len(), held.len());
        s.run_until(600.0);
        assert!(balance(&s).abs() < 1e-9);
    }

    #[test]
    fn open_within_a_step_counts_the_green_seconds_and_the_amber_used() {
        let line = StopLine {
            lane: crate::network::LaneId(0),
            cycle: 60.0,
            offset: 0.0,
            green_start: 10.0,
            green_end: 20.0,
            amber: 3.0,
            hold: None,
        };
        assert_eq!(open_within(&line, 0.0, line.position(9.5), 1.0), 0.5);
        assert_eq!(open_within(&line, 0.0, line.position(12.0), 1.0), 1.0);
        assert_eq!(open_within(&line, 0.0, line.position(19.75), 1.0), 0.25);
        assert_eq!(open_within(&line, 0.0, line.position(30.0), 1.0), 0.0);
        assert_eq!(open_within(&line, 2.0, line.position(19.75), 1.0), 1.0);
        assert_eq!(open_within(&line, 2.0, line.position(21.5), 1.0), 0.5);
        let wraps = StopLine { green_start: 55.0, green_end: 5.0, ..line };
        assert_eq!(open_within(&wraps, 0.0, wraps.position(59.5), 1.0), 1.0);
        assert_eq!(open_within(&wraps, 0.0, wraps.position(4.5), 1.0), 0.5);
        assert_eq!(open_within(&wraps, 1.5, wraps.position(4.5), 1.0), 1.0);
        let ends_at_the_cycle = StopLine { green_start: 50.0, green_end: 59.0, ..line };
        assert_eq!(open_within(&ends_at_the_cycle, 2.0, ends_at_the_cycle.position(0.0), 1.0), 1.0);
        assert_eq!(open_within(&ends_at_the_cycle, 2.0, ends_at_the_cycle.position(1.0), 1.0), 0.0);
        let held = StopLine { green_start: 0.0, green_end: 39.0, hold: Some((8.0, 14.0)), ..line };
        assert_eq!(open_within(&held, 2.0, held.position(9.5), 1.0), 0.5);
        assert_eq!(open_within(&held, 2.0, held.position(12.0), 1.0), 0.0);
        assert_eq!(open_within(&held, 2.0, held.position(13.5), 1.0), 0.5);
        assert_eq!(open_within(&held, 2.0, held.position(40.5), 1.0), 0.5);
    }

    #[test]
    fn vehicles_too_near_to_stop_use_the_amber_as_micro_s_do() {
        let (g, links) = road(2, 200.0, 1);
        let lane = g.link(links[0]).lanes[0];
        let mut s = MesoSim::new(g, FlowDensity::from_idm(&P), 1.0);
        let line = StopLine { lane, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 27.0, amber: 3.0, hold: None };
        assert_eq!(s.amber_used(&line, 20.0), 0.0);
        s.set_stop_decision(StopDecision { reaction: 1.0, deceleration: 3.07 });
        // δ + v/(2a): 1 s at a standstill, 3 s at 12.28 m/s and above, the whole amber.
        assert_eq!(s.amber_used(&line, 0.0), 1.0);
        assert!((s.amber_used(&line, 6.14) - 2.0).abs() < 1e-12);
        assert_eq!(s.amber_used(&line, 20.0), 3.0);
    }
    #[test]
    fn start_up_is_the_time_idm_loses_reaching_v0_on_an_empty_road() {
        let s = StartUp::from_idm(&P);
        assert!((s.lost(0.0) - 2.967).abs() < 0.01, "{}", s.lost(0.0));
        assert!((s.lost(13.0) - 0.605).abs() < 0.01, "{}", s.lost(13.0));
        assert_eq!(s.lost(P.v0), 0.0);
        let by_speed: Vec<f64> = (0..=20).map(|v| s.lost(v as f64)).collect();
        assert!(by_speed.windows(2).all(|w| w[1] <= w[0]), "{by_speed:?}");
    }

    #[test]
    fn slowing_adds_the_time_idm_loses_coming_down_to_a_speed_behind_a_stand() {
        let (start, both) = (StartUp::from_idm(&P), StartUp::from_idm(&P).with_slowing(&P));
        // Down to 1 m/s and to the table's first speed above rest from as far back, stepped
        // coarser.
        let ahead = P.desired_gap(P.v0, P.v0) / 1e-3;
        let (mut v, mut x, mut lost) = (P.v0, 0.0, 0.0);
        for to in [1.0, P.v0 / 400.0] {
            while v > to {
                v = (v + P.acceleration(v, ahead - x, 0.0) * 0.002).max(0.0);
                x += v * 0.002;
                lost += (1.0 - v / P.v0) * 0.002;
            }
            let slowing = both.lost(to) - start.lost(to);
            assert!((slowing - lost).abs() < 0.02, "down to {to}: {slowing} against {lost}");
        }
        assert_eq!(both.lost(0.0) - start.lost(0.0), both.lost(P.v0 / 400.0) - start.lost(P.v0 / 400.0));
        assert_eq!(both.lost(P.v0), 0.0);
        let added: Vec<f64> = (0..=20).map(|v| both.lost(v as f64) - start.lost(v as f64)).collect();
        assert!(added.windows(2).all(|w| w[1] <= w[0] + 1e-12) && added.iter().all(|&a| a >= 0.0), "{added:?}");
    }

    /// The signalized road of a saturated line, its lanes green 27 s of 60 with a 3 s amber.
    fn signalized(lanes: usize, headway: f64, start_up: bool) -> (MesoSim, Vec<LinkId>) {
        let (g, links) = road(2, 200.0, lanes);
        let lanes: Vec<_> = g.link(links[0]).lanes.clone();
        let mut s = sim(g, &links);
        if start_up {
            s.set_start_up(StartUp::from_idm(&P));
        }
        for lane in lanes {
            s.add_stop_line(StopLine { lane, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 27.0, amber: 3.0, hold: None });
        }
        s.add_source(Source { link: links[0], headway, start: 0.0 });
        (s, links)
    }

    #[test]
    fn a_saturated_line_serves_capacity_with_its_vehicles_reaching_speed() {
        let (mut s, links) = signalized(2, 0.5, true);
        s.run_until(600.0);
        let before = s.log().exited + s.link_vehicles(links[1]);
        s.run_until(1200.0);
        let served = (s.log().exited + s.link_vehicles(links[1]) - before) / 600.0;
        let expect = 2.0 * s.flow_density().capacity() * 27.0 / 60.0;
        assert!((served - expect).abs() < 0.02 * expect, "{served:.4} veh/s against {expect:.4}");
        assert!(balance(&s).abs() < 1e-9, "{:?}", s.log());
    }

    #[test]
    fn vehicles_leaving_a_queue_pay_for_their_start_and_light_traffic_nearly_nothing() {
        let time = |s: &MesoSim| s.log().vehicle_seconds / s.log().entered;
        let (mut free, mut charged) = (signalized(1, 20.0, false).0, signalized(1, 20.0, true).0);
        free.run_until(3600.0);
        charged.run_until(3600.0);
        let extra = time(&charged) - time(&free);
        // About half the vehicles meet the red, and each that stops loses most of 3 s.
        assert!(extra > 0.5 && extra < 3.0, "{extra:.2} s more a vehicle");
        assert!(balance(&charged).abs() < 1e-9, "{:?}", charged.log());
        let (g, links) = road(3, 200.0, 1);
        let (mut free, mut charged) = (sim(g.clone(), &links), sim(g, &links));
        charged.set_start_up(StartUp::from_idm(&P));
        for s in [&mut free, &mut charged] {
            s.add_source(Source { link: links[0], headway: 30.0, start: 0.0 });
            s.run_until(3600.0);
        }
        assert!((time(&charged) / time(&free) - 1.0).abs() < 0.01, "{:.2} s against {:.2} s", time(&charged), time(&free));
    }

    #[test]
    fn a_slowing_charged_to_a_stood_queue_falls_only_on_vehicles_that_stood() {
        let time = |s: &MesoSim| s.log().vehicle_seconds / s.log().entered;
        let slowing = StartUp::slowing_to_a_stand(&P);
        assert_eq!(slowing, StartUp::from_idm(&P).with_slowing(&P).lost(0.0) - StartUp::from_idm(&P).lost(0.0));
        // Each pair run fed until `feed` and on until `end`, the road then empty; the vehicles
        // that stood are those the line sent while its stood queue lasted. Each is charged the
        // slowing, and one crossing behind it is held until it has reached speed, so is charged
        // no more than the slowing; each to within a step, the whole steps a lag is taken in and
        // the first cell's gate.
        let check = |mut plain: MesoSim, mut charged: MesoSim, link: LinkId, feed: f64, end: f64| {
            charged.set_stood_slowing(slowing);
            let mut stood = 0.0;
            for s in [&mut plain, &mut charged] {
                while s.time() < end - 1e-9 {
                    let before = s.now[link.0].queued[0];
                    s.step();
                    stood += (before - s.now[link.0].queued[0]).max(0.0) * f64::from(s.stood_slowing > 0.0);
                    if s.time() >= feed - 1e-9 {
                        s.set_source_rate(link, 0.0);
                    }
                }
            }
            let (extra, sent) = (charged.log().vehicle_seconds - plain.log().vehicle_seconds, charged.log().movement_sent[link.0][0]);
            assert!(
                stood > 0.0 && extra >= (slowing - charged.dt) * stood && extra <= (slowing + charged.dt) * sent,
                "{extra:.3} s more, {stood:.3} stood of {sent:.3}"
            );
            assert!(balance(&charged).abs() < 1e-9, "{:?}", charged.log());
        };
        let (plain, links) = signalized(1, 20.0, true);
        check(plain, signalized(1, 20.0, true).0, links[0], 3300.0, 3600.0);
        // A queue fed at a red and released at a green, which all but the fluid's thin tail stood in.
        let (g, links) = road(2, 200.0, 1);
        let lane = g.link(links[0]).lanes[0];
        let released = || {
            let mut s = sim(g.clone(), &links);
            s.set_start_up(StartUp::from_idm(&P));
            s.add_stop_line(StopLine { lane, cycle: 1e5, offset: 0.0, green_start: 200.0, green_end: 9e4, amber: 0.0, hold: None });
            s.add_source(Source { link: links[0], headway: 3.0, start: 0.0 });
            s
        };
        check(released(), released(), links[0], 60.0, 1000.0);
        // With no line, none stands and none is charged.
        let (g, links) = road(3, 200.0, 1);
        let (mut plain, mut charged) = (sim(g.clone(), &links), sim(g, &links));
        charged.set_stood_slowing(slowing);
        for s in [&mut plain, &mut charged] {
            s.set_start_up(StartUp::from_idm(&P));
            s.add_source(Source { link: links[0], headway: 3.0, start: 0.0 });
            s.run_until(3600.0);
        }
        assert_eq!(time(&charged), time(&plain));
    }

    #[test]
    fn a_slowing_charged_behind_a_queue_falls_only_on_vehicles_crossing_on_while_one_stands() {
        // The run's slowing back from a stand: all of it at no gap, none from far back, and
        // less the further back.
        let whole = StartUp::slowing_to_a_stand(&P);
        assert_eq!(StartUp::slowing_back_from(&P, 0.0), whole);
        assert_eq!(StartUp::slowing_back_from(&P, 1e6), 0.0);
        let (near, far) = (StartUp::slowing_back_from(&P, 10.0), StartUp::slowing_back_from(&P, 40.0));
        assert!(0.0 < far && far < near && near < whole, "{far} {near} {whole}");
        // A signalized road: some crossing on are charged, none more than the charge and a step,
        // and the road balances.
        let (mut plain, links) = signalized(1, 20.0, true);
        let mut charged = signalized(1, 20.0, true).0;
        charged.set_approach_slowing(Some(&P));
        let charge = charged.approach_slowing[links[0].0];
        assert_eq!(charge, StartUp::slowing_back_from(&P, charged.cell_length(links[0])));
        for s in [&mut plain, &mut charged] {
            while s.time() < 3600.0 - 1e-9 {
                s.step();
                if s.time() >= 3300.0 - 1e-9 {
                    s.set_source_rate(links[0], 0.0);
                }
            }
        }
        let (extra, entered) = (charged.log().vehicle_seconds - plain.log().vehicle_seconds, charged.log().entered);
        assert!(extra > 0.0 && extra <= (charge + charged.dt) * entered, "{extra:.3} s more of {entered:.3}");
        assert!(balance(&charged).abs() < 1e-9, "{:?}", charged.log());
        // With no line, no queue stands and none is charged.
        let (g, links) = road(3, 200.0, 1);
        let (mut plain, mut charged) = (sim(g.clone(), &links), sim(g, &links));
        charged.set_approach_slowing(Some(&P));
        for s in [&mut plain, &mut charged] {
            s.set_start_up(StartUp::from_idm(&P));
            s.add_source(Source { link: links[0], headway: 3.0, start: 0.0 });
            s.run_until(3600.0);
        }
        assert_eq!(charged.log().vehicle_seconds, plain.log().vehicle_seconds);
    }

    #[test]
    fn holding_a_link_takes_its_vehicles_reaching_speed() {
        let (mut s, links) = signalized(1, 2.0, true);
        s.run_until(62.0);
        let (on, starting) = (s.link_vehicles(links[1]), s.starting(links[1]));
        assert!(starting > 0.0, "none reaching speed");
        // All of them came by the one movement from the link before.
        assert!((s.starting_from(links[1], links[0]) - starting).abs() < 1e-12);
        assert_eq!(s.starting_from(links[1], links[1]), 0.0);
        let held = s.hold(links[1]);
        assert!((held.iter().sum::<f64>() - on).abs() < 1e-9);
        assert_eq!(s.starting(links[1]), 0.0);
        assert!(balance(&s).abs() < 1e-9);
    }

    /// Two one-lane roads crossing at a junction, each a link in and a link on: from the west
    /// fed every `west` seconds, from the south every `south` seconds, the south giving way to the
    /// west by Fambro, Messer and Andersen's headways with a left-turn lane (here only a test
    /// input). The sim, and the south's link on.
    fn giving_way(west: f64, south: f64) -> (MesoSim, LinkId) {
        let mut g = LaneGraph::new();
        let b = g.add_junction([200.0, 200.0]);
        let (w, e, so, n) =
            (g.add_junction([0.0, 200.0]), g.add_junction([400.0, 200.0]), g.add_junction([200.0, 0.0]), g.add_junction([200.0, 400.0]));
        let links = [g.add_link(w, b, 200.0, 1), g.add_link(b, e, 200.0, 1), g.add_link(so, b, 200.0, 1), g.add_link(b, n, 200.0, 1)];
        for pair in [[0, 1], [2, 3]] {
            g.connect(g.link(links[pair[0]]).lanes[0], g.link(links[pair[1]]).lanes[0]);
        }
        let mut s = MesoSim::new(g, FlowDensity::from_idm(&P), 1.0);
        s.set_turns(links[0], &[(links[1], 1.0)]);
        s.set_turns(links[2], &[(links[3], 1.0)]);
        s.set_yield(links[2], links[3], &[(links[0], links[1])], GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 });
        if west.is_finite() {
            s.add_source(Source { link: links[0], headway: west, start: 0.0 });
        }
        s.add_source(Source { link: links[2], headway: south, start: 0.0 });
        (s, links[3])
    }

    #[test]
    fn a_movement_that_gives_way_serves_drew_s_capacity_at_the_stream_it_gives_way_to() {
        for west in [f64::INFINITY, 6.0, 3.0] {
            let (mut s, on) = giving_way(west, 0.5);
            // What crosses the south's link on, by the metres driven on it.
            let crossed = |s: &MesoSim| s.log().link_metres[on.0] / 200.0;
            s.run_until(600.0);
            let before = crossed(&s);
            s.run_until(1200.0);
            let served = (crossed(&s) - before) / 600.0;
            let gap = GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 };
            let expect = gap.capacity(if west.is_finite() { 1.0 / west } else { 0.0 });
            assert!((served - expect).abs() < 0.01 * expect, "{served:.4} veh/s against {expect:.4} with the west every {west} s");
        }
    }

    #[test]
    fn with_the_queue_clearing_first_a_movement_giving_way_waits_out_a_queue_released() {
        let sent = |s: &MesoSim, link: usize| s.log().movement_sent[link][0];
        let ((mut off, _), (mut on, _)) = (giving_way(6.0, 0.5), giving_way(6.0, 0.5));
        on.set_queue_clears_first(true);
        // A stream with no queue: the same capacity either way.
        for s in [&mut off, &mut on] {
            s.run_until(600.0);
        }
        assert!((sent(&on, 2) - sent(&off, 2)).abs() < 1e-6, "{} against {}", sent(&on, 2), sent(&off, 2));
        // The west held for a crossing builds a queue, released at 660 s.
        for s in [&mut off, &mut on] {
            s.set_crossing_in_use(LinkId(0), true, true);
            s.run_until(660.0);
            s.set_crossing_in_use(LinkId(0), true, false);
        }
        let (before, west) = ((sent(&off, 2), sent(&on, 2)), sent(&on, 0));
        on.run_until(670.0);
        off.run_until(670.0);
        assert!(sent(&on, 0) > west + 2.0, "the west's queue does not leave");
        assert!(sent(&on, 2) == before.1 && sent(&off, 2) > before.0, "on {} off {}", sent(&on, 2) - before.1, sent(&off, 2) - before.0);
        // Once the queue is through, the south goes again.
        on.run_until(900.0);
        assert!(sent(&on, 2) > before.1 + 1.0);
        assert!(balance(&on).abs() < 1e-9, "{:?}", on.log());
    }

    #[test]
    fn a_vehicle_giving_way_below_capacity_waits_adams_delay_for_its_gap() {
        let gap = GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 };
        for west in [12.0, 6.0, 3.0] {
            let ((mut free, _), (mut charged, _)) = (giving_way(west, 20.0), giving_way(west, 20.0));
            charged.set_giving_way_delay(true);
            for s in [&mut free, &mut charged] {
                s.run_until(3600.0);
            }
            // Only the south's vehicles give way, one every 20 s.
            let extra = (charged.log().vehicle_seconds - free.log().vehicle_seconds) / (3600.0 / 20.0);
            let expect = gap.adams_delay(1.0 / west);
            assert!((extra - expect).abs() < 0.03 * expect, "{extra:.3} s a vehicle against {expect:.3} with the west every {west} s");
            assert!(balance(&charged).abs() < 1e-9, "{:?}", charged.log());
        }
    }

    #[test]
    fn a_crossing_in_use_holds_every_movement_over_it_until_it_clears() {
        let (mut s, into, on, off) = fork();
        s.set_turns(into, &[(on, 0.5), (off, 0.5)]);
        s.add_source(Source { link: into, headway: 2.0, start: 0.0 });
        // What each movement out of the link in has sent, in the order of its movements.
        let to = |s: &MesoSim, link| s.movements(into).iter().position(|m| m.to == link).unwrap();
        let sent = |s: &MesoSim, link| s.log().movement_sent[into.0][to(s, link)];
        s.run_until(120.0);
        // Over the end of the link in: neither movement sends.
        s.set_crossing_in_use(into, true, true);
        let before = (sent(&s, on), sent(&s, off));
        s.run_until(180.0);
        assert!(before.0 > 0.0 && before == (sent(&s, on), sent(&s, off)), "{before:?} to {:?}", (sent(&s, on), sent(&s, off)));
        // Over the start of the link off only: the movement on goes again.
        s.set_crossing_in_use(into, true, false);
        s.set_crossing_in_use(off, false, true);
        s.run_until(240.0);
        assert!(sent(&s, on) > before.0 + 1.0 && sent(&s, off) == before.1, "on {} off {}", sent(&s, on), sent(&s, off));
        s.set_crossing_in_use(off, false, false);
        s.run_until(300.0);
        assert!(sent(&s, off) > before.1 + 1.0);
        assert!(balance(&s).abs() < 1e-9, "{:?}", s.log());
    }

    #[test]
    fn with_the_lag_after_walkers_a_queue_held_for_a_crossing_starts_as_at_a_green() {
        let lag = HeadLag::from_standing_idm(&P, 1.9).rising();
        // Vehicles a saturated line green for 40 s of each 60 s cycle serves over ten cycles,
        // its crossing in use from 10 s to 20 s into each green.
        let served = |after: bool| {
            let (g, links) = road(2, 200.0, 1);
            let lane = g.link(links[0]).lanes[0];
            let mut s = sim(g, &links);
            s.set_head_lag(lag.clone());
            s.set_lag_after_walkers(after);
            s.add_stop_line(StopLine { lane, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 40.0, amber: 0.0, hold: None });
            s.add_source(Source { link: links[0], headway: 1.0, start: 0.0 });
            s.run_until(600.0);
            let before = s.log().exited + s.link_vehicles(links[1]);
            for k in 10..20 {
                s.run_until(k as f64 * 60.0 + 10.0);
                s.set_crossing_in_use(links[0], true, true);
                s.run_until(k as f64 * 60.0 + 20.0);
                s.set_crossing_in_use(links[0], true, false);
                s.run_until(k as f64 * 60.0 + 60.0);
            }
            (s.log().exited + s.link_vehicles(links[1]) - before) / 10.0
        };
        let (off, on) = (served(false), served(true));
        let expect = FlowDensity::from_idm(&P).capacity() * lag.held_by(20.0);
        assert!(((off - on) - expect).abs() < 0.1 * expect, "{off:.3} against {on:.3} a cycle; the lag holds back {expect:.3}");
    }

    /// The west's link and the south's both feed one to the east, the south's giving way to the
    /// west's, each from a source sending one vehicle every so many seconds.
    fn merging(west: f64, south: f64) -> MesoSim {
        let mut g = LaneGraph::new();
        let b = g.add_junction([200.0, 200.0]);
        let (w, e, so) = (g.add_junction([0.0, 200.0]), g.add_junction([400.0, 200.0]), g.add_junction([200.0, 0.0]));
        let links = [g.add_link(w, b, 200.0, 1), g.add_link(b, e, 200.0, 1), g.add_link(so, b, 200.0, 1)];
        for from in [0, 2] {
            g.connect(g.link(links[from]).lanes[0], g.link(links[1]).lanes[0]);
        }
        let mut s = MesoSim::new(g, FlowDensity::from_idm(&P), 1.0);
        s.set_turns(links[0], &[(links[1], 1.0)]);
        s.set_turns(links[2], &[(links[1], 1.0)]);
        s.set_yield(links[2], links[1], &[(links[0], links[1])], GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 });
        s.add_source(Source { link: links[0], headway: west, start: 0.0 });
        s.add_source(Source { link: links[2], headway: south, start: 0.0 });
        s
    }

    #[test]
    fn a_vehicle_giving_way_holds_back_none_that_cross_while_it_waits_and_one_in_a_queue_waits_in_it() {
        let gap = GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 };
        // Below capacity, the west's vehicles go on crossing ahead of a south one waiting for its
        // gap, so the run is longer by its wait alone, though every vehicle reaches speed in the
        // order it crossed.
        let ((mut free, mut charged), west) = ((merging(4.0, 20.0), merging(4.0, 20.0)), 4.0);
        charged.set_giving_way_delay(true);
        for s in [&mut free, &mut charged] {
            s.set_start_up(StartUp::from_idm(&P));
            s.run_until(3600.0);
        }
        let extra = (charged.log().vehicle_seconds - free.log().vehicle_seconds) / (3600.0 / 20.0);
        let expect = gap.adams_delay(1.0 / west);
        assert!((extra - expect).abs() < 0.03 * expect, "{extra:.3} s a south vehicle against {expect:.3}");
        assert!(balance(&charged).abs() < 1e-9, "{:?}", charged.log());
        // Above it, the south's vehicles queue in its cells and are charged nothing more.
        let (mut free, mut charged) = (merging(4.0, 1.0), merging(4.0, 1.0));
        charged.set_giving_way_delay(true);
        for s in [&mut free, &mut charged] {
            s.run_until(1800.0);
        }
        assert_eq!(charged.log().vehicle_seconds, free.log().vehicle_seconds);
    }

    #[test]
    fn a_sink_takes_its_share_of_those_entering_it_off_the_network() {
        let (g, links) = road(3, 200.0, 1);
        let mut s = sim(g, &links);
        s.add_source(Source { link: links[0], headway: 4.0, start: 0.0 });
        s.add_sink(links[1]);
        s.set_sink(links[1], 0.4);
        for _ in 0..3600 {
            s.step();
        }
        let l = s.log();
        assert!((l.entered - l.exited - s.vehicles()).abs() < 1e-9, "{l:?}");
        // Those leaving never reach the link's cells, so it carries what goes on.
        for &k in &links[1..] {
            let r = l.link_metres[k.0] / l.link_metres[links[0].0];
            assert!((r - 0.6).abs() < 0.01, "link {} carries {r:.3} of what the first does", k.0);
        }
    }

    #[test]
    fn a_sink_none_leave_changes_nothing() {
        let (g, links) = road(3, 200.0, 1);
        let mut plain = sim(g, &links);
        plain.add_source(Source { link: links[0], headway: 2.5, start: 0.0 });
        let mut sink = plain.clone();
        sink.add_sink(links[1]);
        for _ in 0..600 {
            plain.step();
            sink.step();
        }
        assert_eq!(plain.log(), sink.log());
    }

    #[test]
    #[should_panic(expected = "already where vehicles leave")]
    fn a_link_with_no_way_on_is_no_sink() {
        let (g, links) = road(2, 200.0, 1);
        sim(g, &links).add_sink(links[1]);
    }
}
