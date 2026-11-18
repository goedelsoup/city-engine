//! The micro tier on a lane graph: IDM vehicles driving routes across junctions, fixed-time
//! stop lines, and sources that feed vehicles in at a steady headway.
//!
//! Every vehicle shares one IDM parameter set and, unless a run sets [`Update::Euler`], the
//! ballistic update of `idm::run_ring`, so a ring built as a lane graph runs as the ring does. Each step reads the state at its start:
//! accelerations first, then every vehicle moves, then vehicles cross lane ends, then sources
//! insert. Positions are front bumpers, in metres from the upstream end of the lane.
//!
//! Within a lane vehicles go single file. Where a run sets MOBIL, a vehicle may move to a lane
//! beside it on the same link; otherwise a link's lanes do not interact. A route may ask for a
//! lane change, naming a next lane that the vehicle's lane does not connect to; where the run
//! lets vehicles change lane for their route, one off course moves toward it, and one that
//! reaches its lane's end off course misses its turn.
//!
//! Where two lanes' paths cross inside a junction, the network's builder names them as a
//! conflict point, and the log records the post-encroachment time between the streams that
//! use it. Nothing steers by a conflict point unless the builder makes a lane give way at it:
//! otherwise vehicles keep apart there only as far as the signals keep them apart.
//!
//! A lane that gives way holds a vehicle at its end, as at a line that is not green, until
//! the first vehicle bound across it on the lanes it yields to is at least a critical gap
//! behind the time it would reach its own end, and, while any of those lanes' lines is open,
//! until a turn headway has passed since the last vehicle went. Each yielding vehicle judges
//! afresh each step, and one that could no longer stop by the run's `StopDecision` goes.
//!
//! A lane may be outside: the run does not drive it. A vehicle whose front crosses into an
//! outside lane leaves the run and is handed off, and a vehicle looking into one sees what its
//! caller says is there, a leader at a gap and speed or open road. This is how a lens runs
//! micro inside a cordon and something else beyond it.
//!
//! Each vehicle drives by its own IDM set and length, the run's unless it was placed with
//! another. A vehicle follows its leader by the leader's length. Room to place a vehicle
//! ([`MicroSim::fits`]) and the times a yield judges arrivals by take the run's set.
//!
//! A lane may be closed to changes: no vehicle changes lane into it, though vehicles on it
//! may change out. This is how a merge lane takes only the traffic that enters it. A lane
//! may also set the politeness of a vehicle changing out of it, in place of the run's.
//!
//! A run may give a queue's head its own a ([`MicroSim::set_free_start`]). A vehicle on the
//! run's set that has decided to stop at a line with no vehicle within a clear distance ahead,
//! front to front, the head of the line's queue, moves off with it when the line releases it,
//! and keeps it until a vehicle comes within that distance.
//! It brakes for the line by its set's a, as every other vehicle drives, and a lane change is
//! judged by the set's a.

use crate::idm::{IdmParams, SpeedLimit};
use crate::network::{LaneGraph, LaneId, LinkId};
use crate::yielding::GapAcceptance;

/// The speed under which a vehicle at the start of a lane counts as all but standing, for
/// keeping a junction clear, m/s. A gameplay default: traffic-design holds no rule for keeping a
/// junction clear.
const KEEP_CLEAR_MOVING: f64 = 1.0;

/// The lanes a vehicle drives.
#[derive(Debug, Clone, PartialEq)]
pub enum Route {
    /// These lanes in order, the first being the lane it is on; it leaves at the last one's end.
    /// Each lane need only be one that some lane of the one before's link connects to
    /// ([`LaneGraph::is_route`]): a vehicle whose lane does not connect to its next one is off
    /// course, and must change lane on the way. One that reaches its lane's end off course
    /// misses: it goes on to the lane's first successor not closed to entry
    /// ([`close_to_entry`](MicroSim::close_to_entry)), as the graph's builder connected them, or
    /// if all are, to an open successor of another lane of its link, or else to the first; its
    /// path ends there, and the run records a [`Miss`].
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
    /// The lane whose end its front last crossed.
    from: Option<LaneId>,
    /// When, standing, it saw what held it start to move: its leader moving off, or its line
    /// turning green.
    free_since: Option<f64>,
    /// Metres it has driven since it was placed.
    driven: f64,
    /// When it was placed, s.
    since: f64,
    /// Its own driving with no limit: IDM's parameters and its length.
    free: IdmParams,
    /// Its driving as the limit on its link has it.
    driver: IdmParams,
    /// Whether it is a queue's head on its start, driving by the run's free-start a.
    free_start: bool,
    /// Whether it is a heavy vehicle, whose metres the log keeps apart as well.
    heavy: bool,
}

impl Vehicle {
    pub fn route(&self) -> &Route {
        &self.route
    }

    /// Which lane of its route it is on, by index into its path.
    pub fn leg(&self) -> usize {
        self.leg
    }

    /// The lane at whose line it has decided to stop, if any.
    pub fn stopping_for(&self) -> Option<LaneId> {
        self.stopping_for
    }

    /// The lane whose end its front last crossed, if it has crossed one since it was placed or
    /// inserted. While `s` is short of its length, its rear still hangs back onto that lane.
    pub fn from(&self) -> Option<LaneId> {
        self.from
    }

    /// Its IDM parameters and length, as the limit on its link has them (see
    /// [`MicroSim::set_link_limit`]).
    pub fn driver(&self) -> &IdmParams {
        &self.driver
    }

    /// Its IDM parameters and length with no limit.
    pub fn free(&self) -> &IdmParams {
        &self.free
    }

    /// Whether it is a heavy vehicle; see [`MicroSim::set_heavy`].
    pub fn heavy(&self) -> bool {
        self.heavy
    }

    /// Its metres and seconds on the run so far, at time `t`.
    pub fn leg_at(&self, t: f64) -> Leg {
        Leg { metres: self.driven, seconds: t - self.since }
    }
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

    /// The shortest amber that leaves no dilemma zone at speed `v`, s: Gazis, Herman and
    /// Maradudin's τ ≥ δ + v/(2a) + (w + L)/v, where `clear` is w + L, the distance past the
    /// line a vehicle covers before its rear is clear of the junction. A vehicle at `v` that
    /// cannot stop then clears within the amber.
    pub fn dilemma_free_amber(&self, v: f64, clear: f64) -> f64 {
        assert!(v > 0.0, "an approach speed is positive");
        self.reaction + v / (2.0 * self.deceleration) + clear / v
    }
}

/// Kesting, Treiber and Helbing's MOBIL. Under its symmetric rules (their Eq. 2 and 3) a
/// vehicle c moves to the lane beside it if its new follower n would brake no harder than
/// `b_safe` behind it, and if ã_c − a_c + p (ã_n − a_n + ã_o − a_o) > Δa_th, with o its old
/// follower and a tilde marking the acceleration after the change. With `keep_right` set, the
/// incentive is their asymmetric one instead; see [`KeepRight`]. The change is instant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mobil {
    /// Politeness factor p.
    pub politeness: f64,
    /// Safe braking limit b_safe, m/s².
    pub b_safe: f64,
    /// Incentive threshold Δa_th, m/s².
    pub threshold: f64,
    /// The asymmetric rules, if they apply; the symmetric ones otherwise.
    pub keep_right: Option<KeepRight>,
}

/// MOBIL's asymmetric, keep-right rules (Kesting, Treiber and Helbing's Eq. 5 to 7), with a
/// link's lane 0 the rightmost. Moving right: ã_c^eur − a_c + p (ã_o − a_o) > Δa_th − Δa_bias.
/// Moving left: ã_c − a_c^eur + p (ã_n − a_n) > Δa_th + Δa_bias. The follower in the right
/// lane is left out of each. The superscript eur marks c's acceleration in the right lane
/// under the rule against passing on the right: the lesser of it and c's acceleration behind
/// the vehicle ahead in the left lane, when c is faster than that vehicle and that vehicle is
/// faster than `v_crit`; the right lane's alone otherwise. The rule against passing on the
/// right enters only the lane-change decision here; the car-following model does not apply it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeepRight {
    /// Δa_bias, m/s²: the incentive's bias toward the right lane.
    pub bias: f64,
    /// The speed below which traffic counts as congested and passing on the right is allowed,
    /// m/s.
    pub v_crit: f64,
}

/// Why a vehicle kept its lane rather than move to one beside it, as MOBIL weighed that lane in
/// the last step. Lanes farther off its course, or closed to changes, are never weighed, nor
/// any lane for a vehicle whose leader or follower moved in or out earlier in the step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kept {
    /// A vehicle it would move between, or its old leader or follower, had already moved in or
    /// out this step.
    Busy,
    /// It would overlap the vehicle ahead or behind there, one about to cross into the lane,
    /// or one that has crossed out of it whose rear still hangs back onto it.
    NoRoom,
    /// Moving toward its course, it would itself brake harder than b_safe there.
    OwnBraking,
    /// Its new follower there would brake harder than b_safe.
    Follower,
    /// A vehicle about to cross into the lane from the junction behind would brake harder than
    /// b_safe.
    Across,
    /// The change was safe, and its incentive, m/s², was not above 0.
    Incentive(f64),
}

/// A fixed-time signal at the downstream end of one lane. Within each cycle, which starts at
/// `offset`, the line is green from `green_start` to `green_end` seconds; a window may wrap
/// past the cycle's end. Amber follows for `amber` seconds, then red. A `hold`, from and to
/// seconds into the cycle within the green, splits it in two: the line is not green then, amber
/// for `amber` seconds from its start and red after. Once the line is not green, amber or red, a
/// vehicle stops for it if the run's `StopDecision` says it can, and otherwise goes through;
/// going through on amber is lawful, on red it is not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StopLine {
    pub lane: LaneId,
    pub cycle: f64,
    pub offset: f64,
    pub green_start: f64,
    pub green_end: f64,
    pub amber: f64,
    pub hold: Option<(f64, f64)>,
}

/// Whether `u` lies from `a` to `b` seconds into a cycle, the window wrapping past its end if
/// `b` is before `a`.
fn within(a: f64, b: f64, u: f64) -> bool {
    if a <= b {
        u >= a && u < b
    } else {
        u >= a || u < b
    }
}

impl StopLine {
    pub fn is_green(&self, t: f64) -> bool {
        self.green_at(self.position(t))
    }

    /// Seconds into the line's cycle at `t`.
    pub(crate) fn position(&self, t: f64) -> f64 {
        (t - self.offset).rem_euclid(self.cycle)
    }

    /// The line's greens within its cycle, each from and to seconds into it, in order: its
    /// green, or the two a hold leaves of it.
    pub fn greens(&self) -> impl Iterator<Item = (f64, f64)> {
        let (a, b) = self.hold.unwrap_or((self.green_end, self.green_start));
        let n = if self.hold.is_some() { 2 } else { 1 };
        [(self.green_start, a), (b, self.green_end)].into_iter().take(n)
    }

    /// The green `u` seconds into the cycle falls in, or the last to begin before it: its start
    /// and length.
    pub fn green_before(&self, u: f64) -> (f64, f64) {
        let c = self.cycle;
        self.greens()
            .map(|(a, b)| (a, (b - a).rem_euclid(c)))
            .min_by(|x, y| (u - x.0).rem_euclid(c).total_cmp(&(u - y.0).rem_euclid(c)))
            .expect("a line has a green")
    }

    /// Whether the line is green `u` seconds into its cycle.
    pub(crate) fn green_at(&self, u: f64) -> bool {
        self.greens().any(|(a, b)| within(a, b, u))
    }

    /// Seconds from `t` until the line next turns green; 0 while it is green.
    pub fn until_green(&self, t: f64) -> f64 {
        if self.is_green(t) {
            0.0
        } else {
            let u = self.position(t);
            self.greens().map(|(a, _)| (a - u).rem_euclid(self.cycle)).fold(f64::INFINITY, f64::min)
        }
    }

    /// Seconds since one of the line's greens last ended, at `t`, green or not.
    pub fn since_green_end(&self, t: f64) -> f64 {
        let u = self.position(t);
        self.greens().map(|(_, b)| (u - b).rem_euclid(self.cycle)).fold(f64::INFINITY, f64::min)
    }

    pub fn is_amber(&self, t: f64) -> bool {
        !self.is_green(t) && self.in_amber(t)
    }

    pub fn is_red(&self, t: f64) -> bool {
        !self.is_green(t) && !self.in_amber(t)
    }

    /// Whether `t` falls within `amber` seconds of a green's end, green or not.
    pub(crate) fn in_amber(&self, t: f64) -> bool {
        self.since_green_end(t) < self.amber
    }

    /// The share of the cycle the line is green; amber is not counted.
    pub fn green_share(&self) -> f64 {
        self.greens().map(|(a, b)| (b - a).rem_euclid(self.cycle)).sum::<f64>() / self.cycle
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

/// What a step's leader search set a vehicle's acceleration by: the term that bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    /// A leader on its own lane, or on a lane further along its route.
    Leader,
    /// A leader gone on from a lane of its route whose rear still hangs back onto it.
    HangingRear,
    /// A leader come onto the lane after from another approach, read at that lane's start.
    Across,
    /// A line it stops at behind a leader, asking more than the leader does.
    LineBehindLeader,
    /// A vehicle a boundary shows.
    Outside,
    /// A crossing in use at its lane's end.
    Walkers,
    /// A lane's end it waits at to give way.
    GivingWay,
    /// A line it stops at.
    Line,
    /// Open road.
    Free,
    /// A lane change, or room made for one, which set its acceleration after the search.
    LaneChange,
}

/// The hardest braking a step asked of any vehicle, applied or not: at a stand, what the IDM
/// asks at a gap under the jam distance moves nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hardest {
    pub vehicle: u64,
    /// The deceleration asked, m/s².
    pub asked: f64,
    /// The gap or distance the term read, m.
    pub measure: f64,
    pub by: Asked,
    /// Its speed at the step's start, m/s.
    pub v: f64,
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
    /// Whether the line was amber at the start of that step.
    pub on_amber: bool,
    /// Whether the line was red at the start of that step.
    pub on_red: bool,
}

/// One stream arriving at a conflict point after the other used it: the post-encroachment time
/// between the last vehicle of one and the first of the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conflict {
    /// End of the step in which the second vehicle's front reached the point, s.
    pub t: f64,
    /// The lanes whose ends the first and the second vehicle crossed.
    pub lanes: (LaneId, LaneId),
    pub first: u64,
    pub second: u64,
    /// From the last step end at which the first vehicle was still on the point to the step
    /// end at which the second reached it, s, to the step; 0 if the first was still on it.
    pub pet: f64,
}

/// A vehicle leaving the run into an outside lane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handoff {
    /// End of the step in which its front crossed into the lane, s.
    pub t: f64,
    pub vehicle: u64,
    /// The outside lane it entered.
    pub lane: LaneId,
    /// Speed at the end of that step, m/s.
    pub v: f64,
}

/// One vehicle's time on the run, from when it was placed to when it left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    pub metres: f64,
    pub seconds: f64,
}

impl Leg {
    /// Its mean speed, m/s; 0 for a leg that took no time.
    pub fn mean_speed(&self) -> f64 {
        if self.seconds > 0.0 {
            self.metres / self.seconds
        } else {
            0.0
        }
    }
}

/// A vehicle that reached the end of its lane off course, and went on to `lane` instead of its
/// route's next lane. Its path now ends at `lane`; a caller may extend it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Miss {
    /// End of the step in which its front crossed into the lane, s.
    pub t: f64,
    pub vehicle: u64,
    pub lane: LaneId,
}

/// What a run has done so far.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Log {
    pub crossings: Vec<Crossing>,
    pub inserted: usize,
    /// Vehicles that left at the end of their route.
    pub exited: usize,
    /// Vehicles that left into an outside lane, or were taken off by the caller.
    pub handed_off: usize,
    /// Smallest bumper-to-bumper gap between two vehicles at the start of any step, m.
    pub min_gap: f64,
    /// Largest deceleration any vehicle's model asked of it, m/s². A vehicle asked to brake
    /// at a stand moves nothing, and the IDM's ask grows without bound as the gap it reads
    /// closes, so this can far exceed anything applied: see `max_braking_applied`.
    pub max_braking: f64,
    /// Largest deceleration any vehicle applied over a step, its speed lost over the step
    /// divided by the step, m/s².
    pub max_braking_applied: f64,
    /// Lane changes made.
    pub lane_changes: usize,
    /// Of those, changes made toward a lane a vehicle's route goes on from.
    pub route_changes: usize,
    /// Vehicles that missed their route's next lane.
    pub missed: usize,
    /// Every arrival at a conflict point by the other stream, in order.
    pub conflicts: Vec<Conflict>,
    /// Vehicles that crossed a lane's end while a crossing they drove over was in use, as they
    /// could no longer stop short of it.
    pub over_walkers: usize,
    /// Seconds vehicles spent with a lane's end they stop at for a crossing in use as what is
    /// ahead of them, summed over vehicles.
    pub held_for_walkers: f64,
    /// Metres driven on each link, summed over vehicles, by link id.
    pub link_metres: Vec<f64>,
    /// Of those, the metres driven by heavy vehicles.
    pub heavy_link_metres: Vec<f64>,
    /// Each vehicle that has left the run, at its end, by hand-off or taken off: its metres and
    /// seconds on it, in the order they left.
    pub legs: Vec<Leg>,
}

/// The end of a lane that is part of a conflict point.
#[derive(Debug, Clone, Default)]
struct End {
    /// The lanes whose paths cross this one's.
    crosses: Vec<LaneId>,
    /// The last vehicle seen on the point from this lane, and the step end it was last seen.
    last: Option<(u64, f64)>,
}

/// A lane whose vehicles give way at its end to vehicles bound across their path.
#[derive(Debug, Clone)]
struct Yield {
    /// The lanes whose vehicles it gives way to, ending at the same junction.
    to: Vec<LaneId>,
    gap: GapAcceptance,
    /// When a vehicle last crossed the lane's end, s.
    last_went: f64,
    /// As this step starts: seconds until the first vehicle bound across reaches the point.
    now: f64,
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
    /// That vehicle, by index, if it is one.
    leader: Option<usize>,
    /// Front bumper to the front bumper of a vehicle ahead, the run's or one a boundary shows
    /// (taken at the run's length), m; infinite if none is in sight.
    headway: f64,
    /// The stop line this vehicle now decides to stop at.
    latch: Option<LaneId>,
    /// Whether a line it had decided to stop at is green again.
    release: bool,
    /// Distance to a line this vehicle stops at behind a leader. It brakes for whichever of
    /// the two asks more.
    line_behind_leader: Option<f64>,
    /// Whether what is ahead is a lane's end it stops at for a crossing in use, with no leader
    /// before it and the line, if any, green.
    for_walkers: bool,
    /// Whether what is ahead is a lane's end it waits at to give way, with no leader before it
    /// and the line, if any, green; and if so, whether a crossing in use would hold it there too.
    giving_way: Option<bool>,
    /// The leader came onto the lane it is on from another approach and is read at that lane's
    /// start: how many lanes on from this vehicle's that lane is.
    across: Option<usize>,
    /// The leader went on from a lane of the route and its rear still hangs back onto it.
    hanging: bool,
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
    /// The lane-change rule, if vehicles change lane.
    mobil: Option<Mobil>,
    /// Whether a vehicle off course changes lane toward its route by MOBIL's safety criteria.
    for_route: bool,
    /// Whether a vehicle off course stops at its lane's end, if it still can, rather than miss
    /// its turn.
    wait_for_course: bool,
    /// Whether a vehicle holds back, as it comfortably can, behind the rear of a vehicle off
    /// course beside it ahead that was refused its lane last step.
    let_in: bool,
    /// Whether a vehicle off course that was refused a lane nearer its course last step slows,
    /// braking no harder than b_safe, to fall in behind that lane's rearmost vehicle ahead of its
    /// rear.
    fall_in: bool,
    /// Whether a vehicle in a lane that gives way, too near its end to stop by the run's
    /// `StopDecision`, still gives way while braking at b_safe would stop it there.
    give_way_at_b_safe: bool,
    /// Whether a vehicle that can still stop comfortably holds at its lane's end while the lane
    /// past it has no room for it.
    keep_clear: bool,
    /// Whether keeping clear judges the room by where the lane's rearmost vehicle would come to
    /// rest braking at its own b, rather than by where it is and whether it all but stands.
    keep_clear_rest: bool,
    steps: u64,
    /// Far enough ahead that a leader or stop line beyond it changes acceleration by under 1%
    /// of a, even when closing on a standstill at v0.
    lookahead: f64,
    /// In the order they were put on, and so of their ids.
    vehicles: Vec<Vehicle>,
    /// The vehicles on each lane as a step last sorted them, kept so that a step reuses the
    /// lists rather than allocating one per lane.
    lane_lists: Vec<Vec<usize>>,
    /// The vehicles on each lane, by index into `self.vehicles`, in that order, kept between
    /// steps so that a burst of insertions need not each look through every vehicle; known only
    /// until a vehicle moves or leaves, and its lists then cleared for reuse rather than
    /// allocated afresh.
    on_lanes: Vec<Vec<usize>>,
    on_known: bool,
    stop_lines: Vec<Option<StopLine>>,
    ends: Vec<Option<End>>,
    yields: Vec<Option<Yield>>,
    /// Whether someone is on the crossing over each link, at its start and at its end.
    walked: Vec<[bool; 2]>,
    /// The vehicles the last step found stopping at a lane's end for a crossing in use, by id.
    held: Vec<u64>,
    /// The vehicles the last step found waiting at a lane's end to give way, by id, and whether
    /// a crossing in use would hold each there too.
    giving_way: Vec<(u64, bool)>,
    /// The vehicles the last step weighed a lane change for and that kept their lane: by id, the
    /// lane weighed and why.
    kept: Vec<(u64, LaneId, Kept)>,
    /// The vehicles the last step held back to let one in, by id, each with the id of the one
    /// it let in.
    letting_in: Vec<(u64, u64)>,
    /// This step's vehicles whose leader came onto the lane it is on from another approach:
    /// the vehicle, that leader, the gap read to it, m, and how many lanes on the leader's is.
    across: Vec<(u64, u64, f64, usize)>,
    /// The hardest braking this step asked of any vehicle.
    hardest: Option<Hardest>,
    /// The vehicles the last step slowed to fall in behind a vehicle in a lane nearer their
    /// course, by id, each with the id of the one they fell in behind.
    falling_in: Vec<(u64, u64)>,
    /// The vehicles the last step found closer behind another vehicle than their s0: by id,
    /// the leader's id and the gap, m.
    close: Vec<(u64, u64, f64)>,
    /// The lane changes the last step made: by id, the lane left, the lane taken, and whether
    /// the change was made for the vehicle's route.
    changed: Vec<(u64, LaneId, LaneId, bool)>,
    /// Lanes that connect to each lane across its upstream junction.
    predecessors: Vec<Vec<LaneId>>,
    feeds: Vec<Feed>,
    /// Lanes the run does not drive, and what a vehicle looking into each sees: a leader whose
    /// rear is a gap past the lane's start, at a speed; or open road.
    outside: Vec<Option<Option<(f64, f64)>>>,
    /// Lanes no vehicle changes into.
    closed: Vec<bool>,
    /// Lanes no vehicle that misses its turn goes on to, while another successor is open.
    shut: Vec<bool>,
    /// The politeness of a vehicle changing out of each lane, where it is not the run's.
    politeness_out: Vec<Option<f64>>,
    /// Whether the IDM's desired gap is floored, as [`IdmParams::desired_gap_with`].
    gap_floor: bool,
    /// Whether a vehicle giving way counts one bound across that walkers hold, and those
    /// behind it, as not arriving.
    walker_holds_reckoned: bool,
    /// Whether a vehicle on a lane that gives way judges a line early in its amber by its gap.
    yield_on_amber: bool,
    /// Whether, with yield on amber, it judges its gap only while it could still stop at the
    /// line when its time to judge is up.
    yield_on_amber_stoppable: bool,
    /// Whether, with yield on amber, it judges its gap while it could still reach the line
    /// within the amber, rather than for δ + v/(2a).
    yield_on_amber_reach: bool,
    /// The a a queue's head moves off with, and the distance ahead, front to front, within
    /// which a vehicle makes it led, if the run gives it one.
    free_start: Option<(f64, f64)>,
    update: Update,
    handoffs: Vec<Handoff>,
    misses: Vec<Miss>,
    next_id: u64,
    log: Log,
    /// The limit signed on each link, by link id; empty, and none.
    limits: Vec<Option<SpeedLimit>>,
    /// The speed each link's bend caps a desired speed at, m/s, by link id; empty, and none.
    caps: Vec<Option<f64>>,
}

/// How a step advances a vehicle's speed and position from its acceleration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Update {
    /// The position moves at the mean of the step's two speeds, and a vehicle that would
    /// reverse stops where its speed reaches zero.
    Ballistic,
    /// Forward Euler: the position moves at the speed the step starts with, and the speed is
    /// floored at zero.
    Euler,
}

impl MicroSim {
    pub fn new(graph: LaneGraph, p: IdmParams, dt: f64, stop: StopDecision) -> Self {
        assert!(dt > 0.0, "a step needs a positive length");
        assert!(stop.deceleration > 0.0, "a stop decision needs a positive deceleration");
        assert!(stop.reaction >= 0.0, "a stop decision needs a reaction time of at least 0");
        let link_count = graph.link_count();
        let stop_lines = vec![None; graph.lane_count()];
        let ends = vec![None; graph.lane_count()];
        let yields = vec![None; graph.lane_count()];
        let outside = vec![None; graph.lane_count()];
        let closed = vec![false; graph.lane_count()];
        let shut = vec![false; graph.lane_count()];
        let politeness_out = vec![None; graph.lane_count()];
        let mut predecessors = vec![Vec::new(); graph.lane_count()];
        for l in 0..graph.lane_count() {
            for &next in graph.successors(LaneId(l)) {
                predecessors[next.0].push(LaneId(l));
            }
        }
        Self {
            graph,
            p,
            dt,
            stop,
            start_delay: (0.0, 0.0),
            mobil: None,
            for_route: false,
            wait_for_course: false,
            let_in: false,
            fall_in: false,
            give_way_at_b_safe: false,
            keep_clear: false,
            keep_clear_rest: false,
            steps: 0,
            lookahead: 10.0 * p.desired_gap(p.v0, p.v0),
            limits: Vec::new(),
            caps: Vec::new(),
            vehicles: Vec::new(),
            lane_lists: Vec::new(),
            on_lanes: Vec::new(),
            on_known: false,
            stop_lines,
            ends,
            yields,
            walked: vec![[false; 2]; link_count],
            held: Vec::new(),
            giving_way: Vec::new(),
            kept: Vec::new(),
            letting_in: Vec::new(),
            across: Vec::new(),
            hardest: None,
            falling_in: Vec::new(),
            close: Vec::new(),
            changed: Vec::new(),
            predecessors,
            feeds: Vec::new(),
            outside,
            closed,
            shut,
            politeness_out,
            gap_floor: true,
            walker_holds_reckoned: false,
            yield_on_amber: false,
            yield_on_amber_stoppable: false,
            yield_on_amber_reach: false,
            free_start: None,
            update: Update::Ballistic,
            handoffs: Vec::new(),
            misses: Vec::new(),
            next_id: 0,
            log: Log {
                min_gap: f64::INFINITY,
                link_metres: vec![0.0; link_count],
                heavy_link_metres: vec![0.0; link_count],
                ..Log::default()
            },
        }
    }

    pub fn graph(&self) -> &LaneGraph {
        &self.graph
    }

    pub fn time(&self) -> f64 {
        self.steps as f64 * self.dt
    }

    /// Starts the clock `steps` steps on, for a run that carries on another's; refused once it
    /// has stepped or has vehicles on.
    pub fn start_at(&mut self, steps: u64) {
        assert!(self.steps == 0 && self.vehicles.is_empty(), "only a run not yet started starts later");
        self.steps = steps;
    }

    /// The vehicles, in the order they were put on, and so of their ids.
    pub fn vehicles(&self) -> &[Vehicle] {
        &self.vehicles
    }

    /// The vehicles the last step found stopping at a lane's end for a crossing in use, with no
    /// leader before it and the line, if any, green; as each saw it before changing lane. They
    /// may be braking toward it or standing at it.
    pub fn held_for_walkers(&self) -> &[u64] {
        &self.held
    }

    /// The vehicles the last step found waiting at a lane's end to give way, with no leader
    /// before it and the line, if any, green, as each saw it before changing lane; and whether a
    /// crossing in use would hold each there too, which a vehicle giving way does not ask.
    pub fn giving_way(&self) -> &[(u64, bool)] {
        &self.giving_way
    }

    /// The vehicles the last step weighed a lane change for and that kept their lane, by id,
    /// each with a lane beside it MOBIL weighed and why it did not move there. Empty where the
    /// run allows no lane changes.
    pub fn kept_lanes(&self) -> &[(u64, LaneId, Kept)] {
        &self.kept
    }

    /// The vehicles the last step held back to let a vehicle in, by
    /// [`set_let_in`](Self::set_let_in), by id, each with the id of the one it let in: those
    /// whose acceleration the holding lowered. Empty where the run lets no one in.
    pub fn letting_in(&self) -> &[(u64, u64)] {
        &self.letting_in
    }

    /// This step's vehicles whose leader came onto the lane it is on from another approach, and
    /// so is read as at that lane's start: the vehicle, that leader, the gap read to it, m, and
    /// how many lanes on from the vehicle's the leader's lane is, 0 for the lane after its own.
    pub fn across_leaders(&self) -> &[(u64, u64, f64, usize)] {
        &self.across
    }

    /// The hardest braking the last step asked of any vehicle, and what asked it; none when no
    /// vehicle braked.
    pub fn hardest_asked(&self) -> Option<Hardest> {
        self.hardest
    }

    /// The vehicles the last step slowed to fall in behind a vehicle in a lane nearer their
    /// course, by [`set_fall_in`](Self::set_fall_in), by id, each with the id of the one they
    /// fell in behind: those whose acceleration it lowered. Empty where no one falls in.
    pub fn falling_in(&self) -> &[(u64, u64)] {
        &self.falling_in
    }

    /// The vehicles the last step found closer behind another vehicle than their own s0, by
    /// id, each with its leader's id and the gap between them, m, as of the step's start.
    pub fn close_gaps(&self) -> &[(u64, u64, f64)] {
        &self.close
    }

    /// The lane changes the last step made, by id, each with the lane left, the lane taken, and
    /// whether it was made for the vehicle's route rather than by MOBIL's incentive.
    pub fn changed_lanes(&self) -> &[(u64, LaneId, LaneId, bool)] {
        &self.changed
    }

    /// Vehicle `id`, if it is on the network.
    pub fn vehicle(&self, id: u64) -> Option<&Vehicle> {
        self.index_of(id).map(|i| &self.vehicles[i])
    }

    fn index_of(&self, id: u64) -> Option<usize> {
        self.vehicles.binary_search_by_key(&id, |v| v.id).ok()
    }

    /// The step length, s.
    pub fn dt(&self) -> f64 {
        self.dt
    }

    /// The length every vehicle has, m.
    pub fn vehicle_length(&self) -> f64 {
        self.p.length
    }

    /// How far ahead along its route a vehicle looks: past it, a leader or a stop line changes
    /// its acceleration by under 1% of a.
    pub fn lookahead(&self) -> f64 {
        self.lookahead
    }

    /// The IDM set every vehicle drives by.
    pub fn idm(&self) -> &IdmParams {
        &self.p
    }

    /// Has vehicles drive by `p` from now on, those on the road that drove by the run's set as
    /// well as those inserted after, and the vehicles marked heavy by `heavy` if it is given.
    pub fn set_drivers(&mut self, p: IdmParams, heavy: Option<IdmParams>) {
        let old = self.p;
        for v in &mut self.vehicles {
            match heavy {
                Some(h) if v.heavy => v.free = h,
                _ if !v.heavy && v.free == old => v.free = p,
                _ => {}
            }
        }
        self.p = p;
        for d in [Some(p), heavy].into_iter().flatten() {
            self.lookahead = self.lookahead.max(10.0 * d.desired_gap(d.v0, d.v0));
        }
        self.sign();
    }

    /// Signs `link` with `limit`, or lifts its limit: a vehicle on it drives by its own set with
    /// the v0 the limit leaves it (see [`SpeedLimit::on`]), from the step it is first on the link
    /// at the start of.
    pub fn set_link_limit(&mut self, link: LinkId, limit: Option<SpeedLimit>) {
        if self.limits.len() <= link.0 {
            self.limits.resize(self.graph.link_count(), None);
        }
        self.limits[link.0] = limit;
        self.sign();
    }

    /// The limit signed on `link`, if any.
    pub fn link_limit(&self, link: LinkId) -> Option<SpeedLimit> {
        self.limits.get(link.0).copied().flatten()
    }

    /// Caps the desired speed on `link` at `cap` m/s, the speed its bend is taken at, or lifts
    /// the cap: a vehicle on it drives by its own set with the lesser of the v0 the link's limit
    /// leaves it and the cap, from the step it is first on the link at the start of.
    pub fn set_link_cap(&mut self, link: LinkId, cap: Option<f64>) {
        if self.caps.len() <= link.0 {
            self.caps.resize(self.graph.link_count(), None);
        }
        self.caps[link.0] = cap;
        self.sign();
    }

    /// The cap on the desired speed on `link`, m/s, if any.
    pub fn link_cap(&self, link: LinkId) -> Option<f64> {
        self.caps.get(link.0).copied().flatten()
    }

    /// The run's set as the limit on `link` has it.
    pub fn link_idm(&self, link: LinkId) -> IdmParams {
        self.link_limit(link).map_or(self.p, |l| l.on(&self.p))
    }

    /// `p` as the limit on `lane`'s link has it, its v0 then no more than the link's cap.
    fn signed(&self, lane: LaneId, p: &IdmParams) -> IdmParams {
        let link = self.graph.lane(lane).link;
        let p = self.link_limit(link).map_or(*p, |l| l.on(p));
        self.link_cap(link).map_or(p, |c| IdmParams { v0: p.v0.min(c), ..p })
    }

    /// Gives every vehicle its own set as the limit on its link has it.
    fn sign(&mut self) {
        for i in 0..self.vehicles.len() {
            let v = &self.vehicles[i];
            self.vehicles[i].driver = self.signed(v.lane, &v.free);
        }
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

    /// Lets vehicles change lane by `rule`. None by default.
    pub fn set_lane_changes(&mut self, rule: Mobil) {
        assert!(rule.b_safe > 0.0, "MOBIL needs a positive safe braking limit");
        assert!((0.0..=1.0).contains(&rule.politeness), "MOBIL's politeness lies in 0 to 1");
        assert!(rule.keep_right.is_none_or(|k| k.v_crit >= 0.0), "a critical speed is at least 0");
        self.mobil = Some(rule);
    }

    /// Floors the IDM's desired gap, or not, for every vehicle's acceleration, as
    /// [`IdmParams::desired_gap_with`]. Floored by default.
    pub fn set_desired_gap_floor(&mut self, floor: bool) {
        self.gap_floor = floor;
    }

    /// Lets a vehicle giving way count one bound across that a crossing in use holds, as
    /// [`held_for_walkers`](Self::held_for_walkers) names one, and every vehicle behind it, as
    /// not arriving while the crossing is in use, as one held at a line that is not green is
    /// counted no sooner than its green. Off by default: a vehicle held for walkers is counted
    /// at the soonest it could reach the point.
    pub fn set_walker_holds_reckoned(&mut self, on: bool) {
        self.walker_holds_reckoned = on;
    }

    /// Lets a vehicle on a lane that gives way, at a line in its amber, judge it as it would a
    /// green one, by its gap, for the first δ + v/(2a) seconds of the amber on the run's
    /// `StopDecision`: the amber meso's flow is open for at the speed v, δ at a standstill.
    /// Off by default: such a vehicle stops at the line if it still can, as any other does.
    pub fn set_yield_on_amber(&mut self, on: bool) {
        self.yield_on_amber = on;
    }

    /// With [`set_yield_on_amber`](Self::set_yield_on_amber), lets a vehicle judge its gap in
    /// the amber only while, held at its speed v to the end of its time to judge, it could
    /// still stop at the line then: while its stopping distance and the v·w it covers in the
    /// w seconds left to judge fit in its distance to the line. Off by default: one still
    /// judging at speed when its time is up may be too near to stop, and goes on into the red.
    pub fn set_yield_on_amber_stoppable(&mut self, on: bool) {
        self.yield_on_amber_stoppable = on;
    }

    /// With [`set_yield_on_amber`](Self::set_yield_on_amber), lets a vehicle judge its gap in
    /// the amber while, at the soonest it could arrive from its speed, it would reach the line
    /// before the amber ends, in place of the first δ + v/(2a) seconds. A vehicle standing
    /// short of its line, which has δ at a standstill, may then judge for as long as it could
    /// still cross on amber, and one that moves off on its gap goes on judging as it nears the
    /// line. Off by default.
    pub fn set_yield_on_amber_reach(&mut self, on: bool) {
        self.yield_on_amber_reach = on;
    }

    /// Sets how every vehicle's speed and position advance over a step. Ballistic by default.
    /// Gives a queue's head `a` on its start: a vehicle on the run's set that has decided to
    /// stop at a line with no vehicle within `clear` metres ahead, front to front, moves off
    /// with it when the line releases it, and keeps it until a vehicle comes within `clear`.
    /// Vehicles placed with another set keep their own a.
    pub fn set_free_start(&mut self, a: f64, clear: f64) {
        assert!(a > 0.0, "a free start needs a positive acceleration");
        assert!(clear >= 0.0, "a clear distance is not negative");
        self.free_start = Some((a, clear));
    }

    /// Whether vehicle `id` is a queue's head on its start, driving by the free-start a.
    pub fn is_free_starting(&self, id: u64) -> bool {
        self.vehicle(id).is_some_and(|v| v.free_start)
    }

    pub fn set_update(&mut self, update: Update) {
        self.update = update;
    }

    /// Lets a vehicle off course change lane toward a lane its route goes on from whenever
    /// MOBIL's safety criterion allows, whatever the incentive, provided it would itself brake
    /// no harder than b_safe in the new lane. Off by default; it needs lane changes set.
    pub fn set_route_lane_changes(&mut self) {
        assert!(self.mobil.is_some(), "changing lane for a route needs a lane-change rule");
        self.for_route = true;
    }

    /// With [`set_route_lane_changes`](Self::set_route_lane_changes), lets a vehicle off course
    /// stop at its lane's end, if it can still stop by the run's `StopDecision`, and wait there
    /// until it can change lane toward its route, rather than reach the end and miss its turn.
    /// One that can no longer stop goes on and misses as before. It holds those behind it in its
    /// lane while it waits. A gameplay default, as a trial: traffic-design holds no rule for a
    /// driver who cannot reach the lane its turn needs. Off by default.
    pub fn set_wait_for_course(&mut self, on: bool) {
        self.wait_for_course = on;
    }

    /// With [`set_route_lane_changes`](Self::set_route_lane_changes), lets a vehicle off course
    /// that was refused a lane nearer its course be let in: the nearest vehicle in that lane wholly behind its rear holds back from that rear,
    /// as it would from a leader, or stands if it stands, while it would brake no harder than
    /// b_safe for it, so the room opens as that lane moves on. One already too near goes on as
    /// before, for holding it would never open the room. A gameplay default, as a trial: traffic-design holds no rule
    /// for letting a driver in. Off by default.
    pub fn set_let_in(&mut self, on: bool) {
        self.let_in = on;
    }

    /// With [`set_route_lane_changes`](Self::set_route_lane_changes), lets a vehicle off course
    /// that was refused a lane nearer its course fall in behind it: it slows in its own lane for
    /// the rear of that lane's rearmost vehicle whose front is ahead of its own rear, as it would
    /// for a leader but braking no harder than b_safe, or stands if it stands, while braking at
    /// b_safe would stop it s0 short of that rear, so it comes up beside the room behind that
    /// vehicle rather than pass it. One already too near goes on as before. A gameplay default, as a trial: traffic-design holds no rule for
    /// how a driver slows to reach the lane its turn needs. Off by default.
    pub fn set_fall_in(&mut self, on: bool) {
        self.fall_in = on;
    }

    /// With [`set_lane_changes`](Self::set_lane_changes), lets a vehicle in a lane that gives
    /// way, too near its end to stop by the run's `StopDecision`, still give way while braking at
    /// MOBIL's b_safe, with no reaction time, would stop it there, rather than go whatever the
    /// gap. One that could not stop even so goes on as before, and a change of lane that would
    /// bring it there is weighed as one toward a line that is not green, its braking for the end
    /// counted against it. A gameplay default, as a trial:
    /// traffic-design holds no rule for how hard a turning driver brakes to give way. Off by
    /// default.
    pub fn set_give_way_at_b_safe(&mut self, on: bool) {
        self.give_way_at_b_safe = on;
    }

    /// Lets a vehicle keep the junction clear: one that can still stop at its lane's end by the
    /// run's `StopDecision` stops there while the lane past it has no room for it, its rearmost
    /// vehicle's rear nearer the start than the IDM set's length and s0 and that vehicle all but
    /// standing. One that can no longer stop goes on as before. A gameplay default, as a trial:
    /// traffic-design holds no rule for keeping a junction clear. Off by default.
    pub fn set_keep_clear(&mut self, on: bool) {
        self.keep_clear = on;
    }

    pub fn keep_clear(&self) -> bool {
        self.keep_clear
    }

    pub fn let_in(&self) -> bool {
        self.let_in
    }

    /// With [`set_keep_clear`](Self::set_keep_clear), judges the room past the line by where
    /// the lane's rearmost vehicle would come to rest braking at its own b from its speed now,
    /// whatever that speed, rather than by where it is and whether it all but stands. A gameplay
    /// default, as a trial: traffic-design holds no rule for keeping a junction clear. Off by
    /// default.
    pub fn set_keep_clear_rest(&mut self, on: bool) {
        self.keep_clear_rest = on;
    }

    /// The fastest a vehicle `dist` short of the end of `lane` can go and still decide to stop
    /// at its line by the run's `StopDecision`, if that line is not green now; unbounded
    /// otherwise. A vehicle placed faster would go through on red.
    pub fn stoppable_speed(&self, lane: LaneId, dist: f64) -> f64 {
        match self.stop_lines[lane.0] {
            Some(line) if !line.is_green(self.time()) => {
                let (d, a) = (self.stop.reaction, self.stop.deceleration);
                // The root of v·δ + v²/(2a) = dist, a hair under so the decision holds.
                (a * (-d + (d * d + 2.0 * dist.max(0.0) / a).sqrt()) * (1.0 - 1e-9)).max(0.0)
            }
            _ => f64::INFINITY,
        }
    }

    pub fn add_stop_line(&mut self, line: StopLine) {
        assert!(line.cycle > 0.0, "a signal cycle needs a positive length");
        let green = (line.green_end - line.green_start).rem_euclid(line.cycle);
        assert!(line.amber >= 0.0 && green + line.amber <= line.cycle, "an amber is at least 0 and fits in the cycle with the green");
        if let Some((a, b)) = line.hold {
            let into = |x: f64| (x - line.green_start).rem_euclid(line.cycle);
            assert!(0.0 < into(a) && into(a) < into(b) && into(b) < green, "a hold lies within the green");
        }
        self.stop_lines[line.lane.0] = Some(line);
    }

    /// Names the point where the paths from the ends of lanes `a` and `b` cross, inside the
    /// junction both end at. A vehicle is on it from when its front crosses its lane's end
    /// until its rear does.
    pub fn add_conflict(&mut self, a: LaneId, b: LaneId) {
        assert!(a != b, "a lane does not cross itself");
        assert!(self.graph.link_of(a).to == self.graph.link_of(b).to, "a conflict point lies in one junction");
        for (x, y) in [(a, b), (b, a)] {
            let end = self.ends[x.0].get_or_insert_with(End::default);
            if !end.crosses.contains(&y) {
                end.crosses.push(y);
            }
        }
    }

    /// Makes vehicles at the end of `lane` give way to those bound across their path on `to`,
    /// lanes ending at the same junction, by `gap`.
    pub fn set_yield(&mut self, lane: LaneId, to: &[LaneId], gap: GapAcceptance) {
        assert!(
            gap.critical_gap >= 0.0 && gap.turn_headway > 0.0,
            "a yield needs a critical gap of at least 0 and a positive turn headway"
        );
        for &o in to {
            assert!(o != lane, "a lane does not give way to itself");
            assert!(self.graph.link_of(o).to == self.graph.link_of(lane).to, "a lane gives way only within its junction");
        }
        self.yields[lane.0] = Some(Yield { to: to.to_vec(), gap, last_went: f64::NEG_INFINITY, now: f64::INFINITY });
    }

    /// Marks the crossing over `link` at the junction it ends at, if `at_end`, or starts from,
    /// as in use or not. A vehicle at the end of a lane gives way to anyone on the crossing over
    /// its own link's end or over the start of the link it goes on to: while one is in use it
    /// holds at the lane's end if it can still stop short of it. Not latched: it judges again
    /// each step.
    pub fn set_crossing_in_use(&mut self, link: LinkId, at_end: bool, in_use: bool) {
        self.walked[link.0][usize::from(at_end)] = in_use;
    }

    /// Whether the crossing over `link` at its end, if `at_end`, or its start is in use; see
    /// [`set_crossing_in_use`](Self::set_crossing_in_use).
    pub fn crossing_walked(&self, link: LinkId, at_end: bool) -> bool {
        self.walked[link.0][usize::from(at_end)]
    }

    /// The lanes vehicles at the end of `lane` give way to, and by what, if they give way.
    pub fn yields_to(&self, lane: LaneId) -> Option<(&[LaneId], GapAcceptance)> {
        self.yields[lane.0].as_ref().map(|y| (y.to.as_slice(), y.gap))
    }

    /// For a vehicle at speed `v`, `dist` short of the end of `lane`, if the lane gives way:
    /// how many seconds after it would reach the point the first vehicle bound across does, as
    /// the last step noted that vehicle, to set against the critical gap, infinite if none is
    /// bound across; and how many seconds after the last vehicle to cross the lane's end it
    /// would reach it, to set against the turn headway. These are what a vehicle at the head of
    /// the lane judges in waiting for a gap. Nothing is changed.
    pub fn yield_margins(&self, lane: LaneId, dist: f64, v: f64) -> Option<(f64, f64)> {
        let y = self.yields[lane.0].as_ref()?;
        let own = self.reach_time(dist, v);
        Some((y.now - own, self.time() + own - y.last_went))
    }

    /// The line at the end of `lane`, if it has one.
    pub fn stop_line(&self, lane: LaneId) -> Option<&StopLine> {
        self.stop_lines[lane.0].as_ref()
    }

    /// Makes `lane` outside the run, or inside it again. Panics if a vehicle is on a lane
    /// being put outside; take vehicles off with [`MicroSim::take_off`] first.
    pub fn set_outside(&mut self, lane: LaneId, outside: bool) {
        if outside {
            assert!(!self.vehicles.iter().any(|v| v.lane == lane), "vehicles are on lane {}", lane.0);
            self.outside[lane.0].get_or_insert(None);
        } else {
            self.outside[lane.0] = None;
        }
    }

    /// As [`MicroSim::set_outside`] with true for each of `lanes`, checking for vehicles in one
    /// pass.
    pub fn set_all_outside(&mut self, lanes: &[LaneId]) {
        let mut out = vec![false; self.graph.lane_count()];
        for &lane in lanes {
            out[lane.0] = true;
        }
        if let Some(v) = self.vehicles.iter().find(|v| out[v.lane.0]) {
            panic!("vehicles are on lane {}", v.lane.0);
        }
        for &lane in lanes {
            self.outside[lane.0].get_or_insert(None);
        }
    }

    /// Closes `lane` to lane changes into it, or opens it again.
    pub fn close_to_changes(&mut self, lane: LaneId, closed: bool) {
        self.closed[lane.0] = closed;
    }

    /// Closes `lane` to vehicles that miss their turn, or opens it again: one goes on to another
    /// successor where it has one open. Vehicles routed onto it still drive it.
    pub fn close_to_entry(&mut self, lane: LaneId, closed: bool) {
        self.shut[lane.0] = closed;
    }

    /// Gives a vehicle changing out of `lane` the politeness `p` in MOBIL's incentive, in
    /// place of the run's, or the run's again with None.
    pub fn set_politeness_out_of(&mut self, lane: LaneId, p: Option<f64>) {
        assert!(p.is_none_or(|p| (0.0..=1.0).contains(&p)), "MOBIL's politeness lies in 0 to 1");
        self.politeness_out[lane.0] = p;
    }

    pub fn is_outside(&self, lane: LaneId) -> bool {
        self.outside[lane.0].is_some()
    }

    /// What a vehicle looking into the outside lane `lane` sees: a leader whose rear is `gap`
    /// metres past the lane's start, at speed `v`; `None` is open road.
    pub fn set_boundary(&mut self, lane: LaneId, leader: Option<(f64, f64)>) {
        let slot = self.outside[lane.0].as_mut().unwrap_or_else(|| panic!("lane {} is not outside", lane.0));
        *slot = leader;
    }

    /// The vehicles handed off into outside lanes since the last call.
    pub fn take_handoffs(&mut self) -> Vec<Handoff> {
        std::mem::take(&mut self.handoffs)
    }

    /// The vehicles that missed their route's next lane since the last call.
    pub fn take_misses(&mut self) -> Vec<Miss> {
        std::mem::take(&mut self.misses)
    }

    /// Takes off the run every vehicle on a lane for which `on` holds, and returns them.
    pub fn take_off(&mut self, on: impl Fn(LaneId) -> bool) -> Vec<Vehicle> {
        self.take_off_into(1, |lane| on(lane).then_some(0)).pop().unwrap()
    }

    /// As [`MicroSim::take_off`] once for each of `groups` groups in turn, in one pass: the
    /// vehicles on lanes `group` puts in each, in their order, their legs logged group by group.
    pub fn take_off_into(&mut self, groups: usize, group: impl Fn(LaneId) -> Option<usize>) -> Vec<Vec<Vehicle>> {
        let mut gone = vec![Vec::new(); groups];
        self.on_known = false;
        let mut kept = Vec::with_capacity(self.vehicles.len());
        for v in std::mem::take(&mut self.vehicles) {
            match group(v.lane) {
                Some(g) => gone[g].push(v),
                None => kept.push(v),
            }
        }
        self.vehicles = kept;
        let t = self.time();
        for g in &gone {
            self.log.handed_off += g.len();
            self.log.legs.extend(g.iter().map(|v| v.leg_at(t)));
        }
        gone
    }

    /// Whether a vehicle placed with its front at `s` on `lane` would keep at least s0 from
    /// the vehicles in front of and behind it on that lane.
    pub fn fits(&self, lane: LaneId, s: f64) -> bool {
        let room = self.p.length + self.p.s0;
        self.vehicles.iter().filter(|v| v.lane == lane).all(|v| (v.s - s).abs() >= room)
    }

    /// Puts a vehicle on the upstream end of `lane` if the gap ahead exceeds s0, and returns
    /// its id, or `None` if there is no room. It enters at the equilibrium speed for that gap,
    /// no faster than it could still brake from at b to the speed of whatever is ahead, nor
    /// than `v_max`. Nor does it enter in front of a vehicle on a lane leading into `lane`
    /// that would then be within s0 of it, or could not brake to its speed at b in time.
    pub fn insert(&mut self, lane: LaneId, route: Route, v_max: f64) -> Option<u64> {
        self.insert_as(lane, route, v_max, self.p)
    }

    /// As [`MicroSim::insert`], for a vehicle that drives by `driver` rather than the run's set.
    pub fn insert_as(&mut self, lane: LaneId, route: Route, v_max: f64, driver: IdmParams) -> Option<u64> {
        self.check_route(lane, &route);
        self.index_lanes();
        let on = &self.on_lanes;
        // The vehicle nearest the start of a lane, as by_lane would order it, found only for
        // the few lanes ahead looks into.
        let first = |l: LaneId| on[l.0].iter().copied().min_by(|&a, &b| self.vehicles[a].s.total_cmp(&self.vehicles[b].s));
        let a = self.ahead(&first, lane, 0.0, 0.0, &route, 0, None, first(lane));
        let p = &driver;
        if a.gap <= p.s0 {
            return None;
        }
        let brake = a.v_lead + (2.0 * p.b * (a.gap - p.s0)).sqrt();
        let v = p.equilibrium_speed(a.gap).min(brake).min(v_max);
        if self.crowding(lane, v, p.length) {
            return None;
        }
        Some(self.put(lane, 0.0, v, route, driver))
    }

    /// Whether a vehicle of the run's set put on the upstream end of `lane` at speed `v` would
    /// be crowded by one on a lane leading into it, as [`MicroSim::insert`] would not put it: one
    /// that would be within s0 of it, or could not brake to its speed at b in time. Crowded at
    /// a speed, it is crowded at any slower one.
    pub fn crowded(&mut self, lane: LaneId, v: f64) -> bool {
        self.index_lanes();
        self.crowding(lane, v, self.p.length)
    }

    /// The vehicles on `lane`, as of the last step and those put on since, in the order they
    /// were put on: found from the vehicles on each lane, indexed once between steps.
    pub fn on_lane(&mut self, lane: LaneId) -> impl Iterator<Item = &Vehicle> {
        self.index_lanes();
        self.on_lanes[lane.0].iter().map(|&i| &self.vehicles[i])
    }

    /// The vehicles on each lane, as of the last step and those put on since, unless found
    /// already since the last step.
    fn index_lanes(&mut self) {
        if !self.on_known {
            self.on_lanes.resize_with(self.graph.lane_count(), Vec::new);
            for l in &mut self.on_lanes {
                l.clear();
            }
            for (i, v) in self.vehicles.iter().enumerate() {
                self.on_lanes[v.lane.0].push(i);
            }
            self.on_known = true;
        }
    }

    /// As [`MicroSim::crowded`], for a vehicle `length` long, with the lanes indexed.
    fn crowding(&self, lane: LaneId, v: f64, length: f64) -> bool {
        let on = &self.on_lanes;
        let crowds = |f: &Vehicle| {
            let gap = self.graph.lane_length(f.lane) - f.s - length;
            let q = &f.driver;
            gap <= q.s0 || f.v > v + (2.0 * q.b * (gap - q.s0)).sqrt()
        };
        // Only a vehicle on a lane leading into this one can crowd it.
        self.predecessors[lane.0].iter().flat_map(|p| &on[p.0]).any(|&i| crowds(&self.vehicles[i]))
    }

    pub fn add_source(&mut self, source: Source) {
        assert!(source.headway > 0.0, "a source needs a positive headway");
        self.check_route(source.lane, &source.route);
        self.feeds.push(Feed { next: source.start, source, waiting: 0 });
    }

    /// Puts a vehicle on `lane` at `s` with speed `v`, and returns its id. Panics if the route
    /// does not start on `lane` or is not a path through the graph.
    pub fn place(&mut self, lane: LaneId, s: f64, v: f64, route: Route) -> u64 {
        self.place_as(lane, s, v, route, self.p)
    }

    /// As [`MicroSim::place`], for a vehicle that drives by `driver` rather than the run's set.
    pub fn place_as(&mut self, lane: LaneId, s: f64, v: f64, route: Route, driver: IdmParams) -> u64 {
        self.check_route(lane, &route);
        self.put(lane, s, v, route, driver)
    }

    /// As [`MicroSim::place_as`], for a route already checked.
    fn put(&mut self, lane: LaneId, s: f64, v: f64, route: Route, driver: IdmParams) -> u64 {
        assert!(!self.is_outside(lane), "lane {} is outside the run", lane.0);
        assert!((0.0..self.graph.lane_length(lane)).contains(&s), "a vehicle is placed on its lane");
        let id = self.next_id;
        self.next_id += 1;
        if self.on_known {
            self.on_lanes[lane.0].push(self.vehicles.len());
        }
        let since = self.time();
        self.lookahead = self.lookahead.max(10.0 * driver.desired_gap(driver.v0, driver.v0));
        let (free, driver) = (driver, self.signed(lane, &driver));
        self.vehicles.push(Vehicle {
            id,
            lane,
            s,
            v,
            route,
            leg: 0,
            stopping_for: None,
            from: None,
            free_since: None,
            driven: 0.0,
            since,
            free,
            driver,
            free_start: false,
            heavy: false,
        });
        self.log.inserted += 1;
        id
    }

    /// Marks vehicle `id` as a heavy vehicle, whose metres from then on the log counts in
    /// [`Log::heavy_link_metres`] too. Panics if there is no such vehicle.
    pub fn set_heavy(&mut self, id: u64) {
        let i = self.index_of(id).unwrap_or_else(|| panic!("no vehicle {id}"));
        self.vehicles[i].heavy = true;
    }

    /// Adds `lanes` to the end of vehicle `id`'s path. Panics if it has no path, or if the
    /// lanes do not carry on from its last lane.
    pub fn extend_route(&mut self, id: u64, lanes: &[LaneId]) {
        let i = self.index_of(id).unwrap_or_else(|| panic!("no vehicle {id}"));
        let Route::Path(path) = &self.vehicles[i].route else { panic!("vehicle {id} follows no path") };
        // Only from the last lane on: a lane change rewrites the lane it leaves, so the lane
        // before it need not lead to the one it is on now.
        let last = *path.last().unwrap();
        assert!(self.graph.is_route(&[&[last], lanes].concat()), "the lanes do not carry on from vehicle {id}'s path");
        let mut longer = path.clone();
        longer.extend_from_slice(lanes);
        self.vehicles[i].route = Route::Path(longer);
    }

    /// Replaces vehicle `id`'s path from its `k`th lane on with `lanes`, which carry on from
    /// the lane before. The lanes replaced lie ahead of the lane it is on, and none is one it
    /// is stopping for short of them.
    pub fn redraw_route(&mut self, id: u64, k: usize, lanes: &[LaneId]) {
        let i = self.index_of(id).unwrap_or_else(|| panic!("no vehicle {id}"));
        let v = &self.vehicles[i];
        let Route::Path(path) = &v.route else { panic!("vehicle {id} follows no path") };
        assert!(k > v.leg && k < path.len(), "vehicle {id}'s path is redrawn ahead of it");
        // A path may come back to a lane it took: the one it stops for is the nearer.
        let kept = |l: LaneId| path[v.leg..k].contains(&l) || !path[k..].contains(&l);
        assert!(v.stopping_for.is_none_or(kept), "vehicle {id} is stopping for a lane redrawn");
        assert!(self.graph.is_route(&[&[path[k - 1]], lanes].concat()), "the lanes do not carry on from vehicle {id}'s path");
        let mut path = path[..k].to_vec();
        path.extend_from_slice(lanes);
        self.vehicles[i].route = Route::Path(path);
    }

    fn check_route(&self, lane: LaneId, route: &Route) {
        if let Route::Path(path) = route {
            assert_eq!(path.first(), Some(&lane), "a path starts on the vehicle's lane");
            assert!(self.graph.is_route(path), "each lane of a path leads to the next");
        }
    }

    /// The lane after `lane`, which is `k` lanes on from the vehicle's current one. From the
    /// vehicle's own lane that is where it goes if it stays in it: its next lane, or the lane it
    /// misses to. Further on, it is the route's lane, as the vehicle will have changed lane to
    /// follow it; past a miss, the first successor.
    /// Where a vehicle off course at `lane`'s end goes: its first successor not closed to entry;
    /// if none is open, the first open successor of another lane of its link, as a driver
    /// swerves at the line rather than drive a closed street; otherwise its first.
    fn missed_onto(&self, lane: LaneId) -> Option<LaneId> {
        let open = |l: &&LaneId| !self.shut[l.0];
        let next = self.graph.successors(lane);
        next.iter()
            .find(open)
            .or_else(|| self.graph.link_of(lane).lanes.iter().flat_map(|&l| self.graph.successors(l)).find(open))
            .or(next.first())
            .copied()
    }

    fn next_lane(&self, route: &Route, leg: usize, lane: LaneId, k: usize) -> Option<LaneId> {
        match route {
            Route::Path(path) => {
                let at = leg + k;
                // On the link its path names, on the path's lane there or, from its own lane,
                // on any; further on, on another lane of that link only while the path goes on.
                let on_link = path.get(at).is_some_and(|&p| self.graph.lane(p).link == self.graph.lane(lane).link);
                if (k > 0 && path.get(at) == Some(&lane)) || (k == 0 && path.get(at + 1).is_none()) {
                    path.get(at + 1).copied()
                } else if on_link && path.get(at + 1).is_some() {
                    self.onward(path, at, lane).or_else(|| self.missed_onto(lane))
                } else {
                    self.missed_onto(lane)
                }
            }
            Route::Follow => match self.graph.successors(lane) {
                [only] => Some(*only),
                _ => None,
            },
        }
    }

    /// Vehicles on each lane, by index into `self.vehicles`, from upstream to downstream, in
    /// the lists the last step used.
    fn by_lane(&mut self) -> Vec<Vec<usize>> {
        let mut lanes = std::mem::take(&mut self.lane_lists);
        lanes.resize_with(self.graph.lane_count(), Vec::new);
        for l in &mut lanes {
            l.clear();
        }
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
        first: &dyn Fn(LaneId) -> Option<usize>,
        lane: LaneId,
        s: f64,
        v: f64,
        route: &Route,
        leg: usize,
        stopping_for: Option<LaneId>,
        next: Option<usize>,
    ) -> Ahead {
        let mut out = Ahead {
            gap: f64::INFINITY,
            v_lead: self.p.v0,
            vehicle: false,
            leader: None,
            headway: f64::INFINITY,
            latch: None,
            release: false,
            line_behind_leader: None,
            for_walkers: false,
            giving_way: None,
            across: None,
            hanging: false,
        };
        let mut dist = self.graph.lane_length(lane) - s;
        if let Some(j) = next {
            // The decision at this lane's line is taken now, behind a leader too, so that a
            // follower does not first meet the line when its leader goes through at red.
            if self.stops_at(lane, dist, v, stopping_for, Some(j), (route, leg, 0), &mut out) {
                out.line_behind_leader = Some(dist);
            }
            out.for_walkers = false;
            out.giving_way = None;
            let lead = &self.vehicles[j];
            out.gap = lead.s - s - lead.driver.length;
            out.v_lead = lead.v;
            out.vehicle = true;
            out.leader = Some(j);
            out.headway = lead.s - s;
            return out;
        }
        let mut cur = lane;
        for k in 0.. {
            // A vehicle gone on from `cur` whose rear still hangs back onto it leads here,
            // whichever lane it went on to and whichever the route takes: a lane is single
            // file to its end. The line at that end is still judged, as behind a leader.
            if let Some((j, rear)) = self.hanging_back(first, cur) {
                if self.stops_at(cur, dist, v, stopping_for, None, (route, leg, k), &mut out) {
                    out.line_behind_leader = Some(dist);
                }
                out.for_walkers = false;
                out.giving_way = None;
                out.hanging = true;
                let lead = &self.vehicles[j];
                out.gap = dist + rear;
                out.v_lead = lead.v;
                out.vehicle = true;
                out.leader = Some(j);
                out.headway = dist + rear + lead.driver.length;
                return out;
            }
            if self.stops_at(cur, dist, v, stopping_for, None, (route, leg, k), &mut out) {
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
            if k == 0 && self.keep_clear && self.stop.stopping_distance(v) <= dist && self.no_room(first, nxt) {
                out.gap = dist;
                out.v_lead = 0.0;
                return out;
            }
            if let Some(boundary) = self.outside[nxt.0] {
                if let Some((gap, v)) = boundary {
                    out.gap = dist + gap;
                    out.v_lead = v;
                    out.headway = out.gap + self.p.length;
                }
                return out;
            }
            if let Some(j) = first(nxt) {
                let lead = &self.vehicles[j];
                // A rear still short of the lane's start hangs back over the junction onto the
                // lane it came from. One from another approach is read as at this lane's start,
                // never as behind this front; one placed there, from no lane, as it lies.
                let rear = lead.s - lead.driver.length;
                let across = lead.from.is_some_and(|f| f != cur);
                let rear = if across { rear.max(0.0) } else { rear };
                out.across = across.then_some(k);
                out.gap = dist + rear;
                out.v_lead = lead.v;
                out.vehicle = true;
                out.leader = Some(j);
                out.headway = dist + lead.s;
                return out;
            }
            dist += self.graph.lane_length(nxt);
            cur = nxt;
        }
        unreachable!()
    }

    /// Whether `lane`, in the lens, has no room at its start: its rearmost vehicle's rear is
    /// nearer the start than the IDM set's length and s0, and that vehicle is all but standing;
    /// or, with [`set_keep_clear_rest`](Self::set_keep_clear_rest), its rear would come to rest
    /// that near braking at its own b. Never while that rear is still short of the start: that
    /// vehicle is a leader nearer than the line, and is followed as one.
    fn no_room(&self, first: &dyn Fn(LaneId) -> Option<usize>, lane: LaneId) -> bool {
        self.outside[lane.0].is_none()
            && first(lane).is_some_and(|j| {
                let r = &self.vehicles[j];
                let rear = r.s - r.driver.length;
                if rear < 0.0 {
                    false
                } else if self.keep_clear_rest {
                    rear + r.v * r.v / (2.0 * r.driver.b) < self.p.length + self.p.s0
                } else {
                    rear < self.p.length + self.p.s0 && r.v < KEEP_CLEAR_MOVING
                }
            })
    }

    /// Whether a vehicle at speed `v`, `dist` short of the end of `cur`, stops there. At a line
    /// that is not green it stops if it either decided to before or can still stop short of it
    /// by the run's `StopDecision`; a new decision, or a decision a green releases, goes in
    /// `out`. Where the line is green, or there is none, it stops if it gives way, behind the
    /// vehicle `leader` on the same lane if there is one, or to someone on a crossing it would
    /// drive over, the lane after `cur` being `k` on from `leg` of `route`. With yield on amber, a
    /// line early in its amber is judged as a green one on a lane that gives way.
    #[allow(clippy::too_many_arguments)]
    fn stops_at(
        &self,
        cur: LaneId,
        dist: f64,
        v: f64,
        stopping_for: Option<LaneId>,
        leader: Option<usize>,
        (route, leg, k): (&Route, usize, usize),
        out: &mut Ahead,
    ) -> bool {
        if self.wait_for_course
            && self.for_route
            && k == 0
            && self.stop.stopping_distance(v) <= dist
            && Self::off_course(self.course(route, leg, cur), self.graph.lane(cur).index) > 0
        {
            return true;
        }
        if let Some(line) = self.stop_lines[cur.0] {
            let t = self.time();
            // With yield on amber, one giving way early in the amber judges its gap instead, and,
            // if it must stay stoppable, only while it could still stop when its time is up. With
            // reach, its time is what it would have left of the amber at the line.
            let left = if self.yield_on_amber_reach {
                line.amber - line.since_green_end(t) - self.reach_time(dist, v)
            } else {
                self.stop.reaction + v / (2.0 * self.stop.deceleration) - line.since_green_end(t)
            };
            let judged = self.yield_on_amber
                && self.yields[cur.0].is_some()
                && stopping_for != Some(cur)
                && line.in_amber(t)
                && left > 0.0
                && (!self.yield_on_amber_stoppable || self.stop.stopping_distance(v) + v * left <= dist);
            if !line.is_green(t) && !judged {
                if stopping_for == Some(cur) {
                    return true;
                }
                if self.stop.stopping_distance(v) <= dist {
                    out.latch = Some(cur);
                    return true;
                }
                return false;
            }
            out.release |= stopping_for == Some(cur);
        }
        if self.gives_way(cur, dist, v, leader) {
            out.giving_way = Some(self.crossing_in_use(cur, || self.next_lane(route, leg, cur, k)));
            return true;
        }
        out.for_walkers = self.crossing_in_use(cur, || self.next_lane(route, leg, cur, k)) && self.stop.stopping_distance(v) <= dist;
        out.for_walkers
    }

    /// Whether a crossing a vehicle drives over at the end of `cur` is in use: the one over
    /// `cur`'s link's end, or over the start of the link of the lane `next` gives.
    fn crossing_in_use(&self, cur: LaneId, next: impl FnOnce() -> Option<LaneId>) -> bool {
        self.walked[self.graph.lane(cur).link.0][1] || next().is_some_and(|n| self.walked[self.graph.lane(n).link.0][0])
    }

    /// Whether a vehicle at speed `v`, `dist` short of the end of `cur`, waits there for a gap:
    /// if the lane gives way, it can still stop, by the run's `StopDecision` or, with
    /// [`set_give_way_at_b_safe`](Self::set_give_way_at_b_safe), at b_safe, and either the first vehicle bound across
    /// reaches the point less than the critical gap after it would, or, while the lanes it
    /// gives way to are open, it would follow the vehicle ahead by less than the turn headway:
    /// the last to go, or `leader` on the same lane at the soonest it could reach the end. Not
    /// latched: it judges again each step.
    fn gives_way(&self, cur: LaneId, dist: f64, v: f64, leader: Option<usize>) -> bool {
        let Some(y) = &self.yields[cur.0] else {
            return false;
        };
        let hard = self.give_way_at_b_safe && self.mobil.is_some_and(|m| v * v / (2.0 * m.b_safe) <= dist);
        if self.stop.stopping_distance(v) > dist && !hard {
            return false;
        }
        self.wants_gap(y, cur, dist, v, leader)
    }

    /// Whether a vehicle at speed `v`, `dist` short of the end of `cur`, which gives way as `y`
    /// says, finds no gap there: the first vehicle bound across reaches the point less than the
    /// critical gap after it would, or, while the lanes it gives way to are open, it would
    /// follow the vehicle ahead by less than the turn headway. It does not ask whether the
    /// vehicle could stop.
    fn wants_gap(&self, y: &Yield, cur: LaneId, dist: f64, v: f64, leader: Option<usize>) -> bool {
        let own = self.reach_time(dist, v);
        let gap = y.now - own >= y.gap.critical_gap;
        // Whether any lane it gives way to has a line that is not red, or none.
        let open = y.to.iter().any(|o| self.stop_lines[o.0].is_none_or(|s| !s.is_red(self.time())));
        let before = leader.map_or(y.last_went, |j| {
            let lead = &self.vehicles[j];
            y.last_went.max(self.time() + self.reach_time(self.graph.lane_length(cur) - lead.s, lead.v))
        });
        let headway = !open || self.time() + own - before >= y.gap.turn_headway;
        !(gap && headway)
    }

    /// Seconds a vehicle at speed `v` takes to drive `d` metres, accelerating at the IDM set's
    /// a until it reaches v0: no later than it could arrive.
    fn reach_time(&self, d: f64, v: f64) -> f64 {
        let (a, v0) = (self.p.a, self.p.v0.max(v));
        let t1 = (v0 - v) / a;
        let d1 = v * t1 + 0.5 * a * t1 * t1;
        if d <= d1 {
            (-v + (v * v + 2.0 * a * d).sqrt()) / a
        } else {
            t1 + (d - d1) / v0
        }
    }

    /// Notes, for each lane in the lens that gives way, when the first vehicle bound across it
    /// reaches the point; one outside is never asked, as no vehicle looks past the lens. A
    /// vehicle counts if it is on a lane given way to, or on a lane before one and bound for it,
    /// unless it has decided to stop at a line short of the point, or can still stop at one
    /// that is not green; one on the point arrives now.
    fn note_yields(&mut self, lanes: &[Vec<usize>]) {
        let t = self.time();
        // Junctions have no length: a rear still on the point is a vehicle length short of the
        // lane past it.
        let mut on_point = vec![false; self.graph.lane_count()];
        for v in self.vehicles.iter().filter(|v| v.s < v.driver.length) {
            if let Some(o) = v.from {
                on_point[o.0] = true;
            }
        }
        // When the first vehicle bound across each lane given way reaches the point, found once
        // however many lanes give way to it; not yet found where NaN.
        let mut across = vec![f64::NAN; self.graph.lane_count()];
        let mut now = Vec::new();
        for (l, y) in self.yields.iter().enumerate() {
            let Some(y) = y else {
                continue;
            };
            if self.outside[l].is_some() {
                continue;
            }
            let mut first = f64::INFINITY;
            for &o in &y.to {
                if on_point[o.0] {
                    first = 0.0;
                    break;
                }
                if across[o.0].is_nan() {
                    across[o.0] = self.first_across(o, lanes, t);
                }
                first = first.min(across[o.0]);
            }
            now.push((l, first));
        }
        for (l, n) in now {
            self.yields[l].as_mut().unwrap().now = n;
        }
    }

    /// When the first vehicle bound across lane `o`'s conflict point at `t` reaches it, as
    /// [`MicroSim::note_yields`] counts vehicles, with nobody on the point; infinite if none is
    /// bound across.
    fn first_across(&self, o: LaneId, lanes: &[Vec<usize>], t: f64) -> f64 {
        let mut first = f64::INFINITY;
        if lanes[o.0].is_empty() && self.predecessors[o.0].iter().all(|p| lanes[p.0].is_empty()) {
            return first;
        }
        let line = self.stop_lines[o.0].filter(|s| !s.is_green(t));
        let arrives = |i: usize, d: f64| {
            let veh = &self.vehicles[i];
            let held = line.is_some() && (veh.stopping_for == Some(o) || self.stop.stopping_distance(veh.v) <= d);
            // One held at the line can reach the point no sooner than its line turns green, so a
            // turn begun across a queue at red has cleared by then.
            let free = self.reach_time(d, veh.v);
            if held {
                free.max(line.map_or(0.0, |s| s.until_green(t)))
            } else {
                free
            }
        };
        // With walker holds reckoned, one that walkers hold at `o`'s end, if it can still stop
        // short of it, arrives while they are there, and so do all behind it.
        let walked = |i: usize, d: f64, from: LaneId, k: usize| {
            let veh = &self.vehicles[i];
            self.walker_holds_reckoned
                && self.crossing_in_use(o, || self.next_lane(&veh.route, veh.leg, from, k))
                && self.stop.stopping_distance(veh.v) <= d
        };
        let len = self.graph.lane_length(o);
        for &i in lanes[o.0].iter().rev() {
            let d = len - self.vehicles[i].s;
            if walked(i, d, o, 0) {
                return first;
            }
            first = first.min(arrives(i, d));
        }
        for &p in &self.predecessors[o.0] {
            for &i in &lanes[p.0] {
                let veh = &self.vehicles[i];
                if veh.stopping_for == Some(p) || self.next_lane(&veh.route, veh.leg, p, 0) != Some(o) {
                    continue;
                }
                let d = self.graph.lane_length(p) - veh.s + len;
                if walked(i, d, o, 1) {
                    continue;
                }
                first = first.min(arrives(i, d));
            }
        }
        first
    }

    /// Advances one step of `dt`.
    pub fn step(&mut self) {
        self.on_known = false;
        // With no vehicles, nothing a step does but its clock and its sources is read by anyone:
        // the yields it notes are read only by vehicles, and noted afresh each step.
        if self.vehicles.is_empty() {
            self.held.clear();
            self.giving_way.clear();
            self.kept.clear();
            self.letting_in.clear();
            self.falling_in.clear();
            self.across.clear();
            self.hardest = None;
            self.close.clear();
            self.changed.clear();
            self.steps += 1;
            self.feed(self.time());
            return;
        }
        if !self.limits.is_empty() || !self.caps.is_empty() {
            self.sign();
        }
        let t = self.time();
        let mut lanes = self.by_lane();
        self.note_yields(&lanes);
        let n = self.vehicles.len();
        let mut acc = vec![0.0; n];
        let mut latches = vec![None; n];
        let mut releases = vec![false; n];
        let mut freed = vec![false; n];
        let mut heads = vec![false; n];
        // Each vehicle's acceleration by its own set, as a lane change is judged.
        let mut judged = vec![0.0; n];
        let mut asked_by = vec![(Asked::Free, 0.0); n];
        let firsts = |l: LaneId| lanes[l.0].first().copied();
        let letting = if self.let_in && self.for_route { self.letting(&lanes) } else { Vec::new() };
        let falling = if self.fall_in && self.for_route { self.falling(&lanes) } else { Vec::new() };
        self.held.clear();
        self.giving_way.clear();
        self.kept.clear();
        self.letting_in.clear();
        self.falling_in.clear();
        self.across.clear();
        self.hardest = None;
        self.close.clear();
        self.changed.clear();
        for lane in &lanes {
            for (pos, &i) in lane.iter().enumerate() {
                let veh = &self.vehicles[i];
                let a = self.ahead(&firsts, veh.lane, veh.s, veh.v, &veh.route, veh.leg, veh.stopping_for, lane.get(pos + 1).copied());
                if a.vehicle {
                    self.log.min_gap = self.log.min_gap.min(a.gap);
                }
                if let Some(j) = a.leader.filter(|_| a.gap < veh.driver.s0) {
                    self.close.push((veh.id, self.vehicles[j].id, a.gap));
                }
                if let (Some(k), Some(j)) = (a.across, a.leader) {
                    self.across.push((veh.id, self.vehicles[j].id, a.gap, k));
                }
                heads[i] = self.free_start.is_some_and(|(_, clear)| a.headway > clear)
                    && (veh.free_start || veh.stopping_for.is_some() || a.latch.is_some())
                    && veh.free == self.p;
                let stopping = a.latch.is_some() || (veh.stopping_for.is_some() && !a.release);
                let driver = match self.free_start {
                    Some((free, _)) if heads[i] && !stopping => IdmParams { a: free, ..veh.driver },
                    _ => veh.driver,
                };
                let by = |driver: &IdmParams| {
                    let x = driver.acceleration_with(veh.v, a.gap.max(1e-3), a.v_lead, self.gap_floor);
                    a.line_behind_leader.map_or(x, |d| x.min(driver.acceleration_with(veh.v, d.max(1e-3), 0.0, self.gap_floor)))
                };
                acc[i] = by(&driver);
                judged[i] = by(&veh.driver);
                let leader_term = driver.acceleration_with(veh.v, a.gap.max(1e-3), a.v_lead, self.gap_floor);
                asked_by[i] = match a.line_behind_leader {
                    Some(d) if acc[i] < leader_term => (Asked::LineBehindLeader, d),
                    _ => {
                        let by = if a.leader.is_some() {
                            if a.across.is_some() {
                                Asked::Across
                            } else if a.hanging {
                                Asked::HangingRear
                            } else {
                                Asked::Leader
                            }
                        } else if a.vehicle {
                            Asked::Outside
                        } else if a.for_walkers {
                            Asked::Walkers
                        } else if a.giving_way.is_some() {
                            Asked::GivingWay
                        } else if a.latch.is_some() || (veh.stopping_for.is_some() && !a.release) {
                            Asked::Line
                        } else {
                            Asked::Free
                        };
                        (by, a.gap)
                    }
                };
                if let (Some(&Some(c)), Some(rule)) = (letting.get(i), self.mobil) {
                    let c = &self.vehicles[c];
                    let a_let = veh.driver.acceleration_with(veh.v, (c.s - c.driver.length - veh.s).max(1e-3), c.v, self.gap_floor);
                    if a_let >= -rule.b_safe {
                        let held = if veh.v <= 0.0 { a_let.max(0.0) } else { a_let };
                        if held < acc[i] {
                            acc[i] = held;
                            asked_by[i] = (Asked::LaneChange, c.s - c.driver.length - veh.s);
                            self.letting_in.push((veh.id, c.id));
                        }
                    }
                }
                if let (Some(&Some(n)), Some(rule)) = (falling.get(i), self.mobil) {
                    let n = &self.vehicles[n];
                    let gap = n.s - n.driver.length - veh.s;
                    let a_fall = veh.driver.acceleration_with(veh.v, gap.max(1e-3), n.v, self.gap_floor).max(-rule.b_safe);
                    if veh.v * veh.v / (2.0 * rule.b_safe) + veh.driver.s0 <= gap {
                        let held = if veh.v <= 0.0 { a_fall.max(0.0) } else { a_fall };
                        if held < acc[i] {
                            acc[i] = held;
                            asked_by[i] = (Asked::LaneChange, gap);
                            self.falling_in.push((veh.id, n.id));
                        }
                    }
                }
                if a.for_walkers {
                    self.held.push(veh.id);
                }
                if let Some(w) = a.giving_way {
                    self.giving_way.push((veh.id, w));
                }
                latches[i] = a.latch;
                releases[i] = a.release;
                freed[i] = a.v_lead >= self.start_delay.1 && a.line_behind_leader.is_none();
            }
        }

        self.log.held_for_walkers += self.held.len() as f64 * self.dt;
        let searched = acc.clone();
        if let Some(rule) = self.mobil {
            self.change_lanes(rule, &mut lanes, &mut acc, &judged, &mut latches, &mut releases, &mut freed);
        }
        self.lane_lists = lanes;

        let dt = self.dt;
        for (i, veh) in self.vehicles.iter_mut().enumerate() {
            veh.free_start = heads[i];
            let v_start = veh.v;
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
            let before = veh.s;
            if self.update == Update::Euler {
                veh.s += veh.v * dt;
                veh.v = nv.max(0.0);
            } else if nv < 0.0 {
                veh.s += -veh.v * veh.v / (2.0 * acc[i]);
                veh.v = 0.0;
            } else {
                veh.s += 0.5 * (veh.v + nv) * dt;
                veh.v = nv;
            }
            self.log.link_metres[self.graph.lane(veh.lane).link.0] += veh.s - before;
            if veh.heavy {
                self.log.heavy_link_metres[self.graph.lane(veh.lane).link.0] += veh.s - before;
            }
            veh.driven += veh.s - before;
            self.log.max_braking = self.log.max_braking.max(-acc[i]);
            self.log.max_braking_applied = self.log.max_braking_applied.max((v_start - veh.v) / dt);
            if -acc[i] > 0.0 && self.hardest.is_none_or(|h| -acc[i] > h.asked) {
                let (by, measure) = if acc[i] == searched[i] { asked_by[i] } else { (Asked::LaneChange, f64::NAN) };
                self.hardest = Some(Hardest { vehicle: veh.id, asked: -acc[i], measure, by, v: v_start });
            }
        }

        self.steps += 1;
        let t_end = self.time();
        let mut gone = vec![false; n];
        let mut handed = vec![false; n];
        let mut arrivals = Vec::new();
        for (i, g) in gone.iter_mut().enumerate() {
            loop {
                let (lane, s) = (self.vehicles[i].lane, self.vehicles[i].s);
                let len = self.graph.lane_length(lane);
                if s < len {
                    break;
                }
                // What it drove past the lane's end was driven on the next, or off the network.
                self.log.link_metres[self.graph.lane(lane).link.0] -= s - len;
                if self.vehicles[i].heavy {
                    self.log.heavy_link_metres[self.graph.lane(lane).link.0] -= s - len;
                }
                let veh = &self.vehicles[i];
                let nxt = self.next_lane(&veh.route, veh.leg, lane, 0);
                // One that leaves the network at the lane's end goes no further, so crosses no
                // line and reaches no point it could conflict at.
                if nxt.is_some() {
                    if let Some(y) = self.yields[lane.0].as_mut() {
                        y.last_went = t_end;
                    }
                    if let Some(line) = self.stop_lines[lane.0] {
                        let (on_amber, on_red) = (line.is_amber(t), line.is_red(t));
                        self.log.crossings.push(Crossing { t: t_end, vehicle: veh.id, lane, v: veh.v, on_amber, on_red });
                    }
                    if self.ends[lane.0].is_some() {
                        arrivals.push((lane, veh.id));
                    }
                }
                if self.crossing_in_use(lane, || nxt) {
                    self.log.over_walkers += 1;
                }
                // Onto another lane of the link its path names next, it goes on along its path
                // from there.
                let leg = self.vehicles[i].leg;
                if let (Route::Path(path), Some(nxt)) = (&mut self.vehicles[i].route, nxt) {
                    if path.get(leg + 1).is_some_and(|&p| self.graph.lane(p).link == self.graph.lane(nxt).link) {
                        path[leg + 1] = nxt;
                    }
                }
                let veh = &self.vehicles[i];
                let missed = match (&veh.route, nxt) {
                    (Route::Path(path), Some(nxt)) => path.get(veh.leg + 1) != Some(&nxt),
                    _ => false,
                };
                if missed {
                    let veh = &mut self.vehicles[i];
                    let nxt = nxt.unwrap();
                    veh.route = Route::Path(vec![lane, nxt]);
                    veh.leg = 0;
                    self.misses.push(Miss { t: t_end, vehicle: veh.id, lane: nxt });
                    self.log.missed += 1;
                }
                match nxt {
                    Some(nxt) if self.outside[nxt.0].is_some() => {
                        let veh = &mut self.vehicles[i];
                        veh.driven -= s - len;
                        self.handoffs.push(Handoff { t: t_end, vehicle: veh.id, lane: nxt, v: veh.v });
                        handed[i] = true;
                        *g = true;
                        break;
                    }
                    Some(nxt) => {
                        self.log.link_metres[self.graph.lane(nxt).link.0] += s - len;
                        if self.vehicles[i].heavy {
                            self.log.heavy_link_metres[self.graph.lane(nxt).link.0] += s - len;
                        }
                        let veh = &mut self.vehicles[i];
                        veh.s -= len;
                        veh.lane = nxt;
                        veh.leg += 1;
                        veh.from = Some(lane);
                        if veh.stopping_for == Some(lane) {
                            veh.stopping_for = None;
                        }
                    }
                    None => {
                        self.vehicles[i].driven -= s - len;
                        *g = true;
                        break;
                    }
                }
            }
        }
        for (veh, _) in self.vehicles.iter().zip(&gone).filter(|(_, g)| **g) {
            self.log.legs.push(veh.leg_at(t_end));
        }
        let mut k = 0;
        self.vehicles.retain(|_| {
            k += 1;
            !gone[k - 1]
        });
        let handed = handed.iter().filter(|&&h| h).count();
        self.log.exited += gone.iter().filter(|&&g| g).count() - handed;
        self.log.handed_off += handed;
        self.watch_conflicts(t_end, &arrivals);

        self.feed(t_end);
    }

    /// Logs each arrival at a conflict point that follows the crossing stream's use of it,
    /// then notes who is on each point at `t`.
    fn watch_conflicts(&mut self, t: f64, arrivals: &[(LaneId, u64)]) {
        let mut on = Vec::new();
        for veh in &self.vehicles {
            if let Some(from) = veh.from.filter(|f| self.ends[f.0].is_some()) {
                // Junctions have no length, so the rear is still on the point until the front
                // is a vehicle length into the next lane.
                if veh.s < veh.driver.length {
                    on.push((from, veh.id));
                }
            }
        }
        // The first vehicle on each point, so that many arriving at once, as when a city's lights
        // all turn green together, each find whoever is on a point they cross without a search.
        let mut first_on = std::collections::HashMap::new();
        for &(lane, id) in &on {
            first_on.entry(lane).or_insert(id);
        }
        for &(lane, second) in arrivals {
            let end = self.ends[lane.0].as_ref().unwrap();
            let own = end.last.map_or(f64::NEG_INFINITY, |l| l.1);
            for &other in &end.crosses {
                let conflict = if let Some(&first) = first_on.get(&other) {
                    Some((first, 0.0))
                } else {
                    self.ends[other.0].as_ref().unwrap().last.filter(|l| l.1 > own).map(|(first, seen)| (first, t - seen))
                };
                if let Some((first, pet)) = conflict {
                    self.log.conflicts.push(Conflict { t, lanes: (other, lane), first, second, pet });
                }
            }
        }
        for (lane, id) in on {
            self.ends[lane.0].as_mut().unwrap().last = Some((id, t));
        }
    }

    /// The lanes beside `lane` on its link.
    fn beside(&self, lane: LaneId) -> impl Iterator<Item = LaneId> + '_ {
        let index = self.graph.lane(lane).index;
        let lanes = &self.graph.link_of(lane).lanes;
        [index.checked_sub(1), Some(index + 1)].into_iter().flatten().filter_map(|k| lanes.get(k).copied())
    }

    /// The lane `lane` goes on to along leg `at` of `path`, `lane` being on that leg's link: the
    /// path's next lane, if `lane` leads to it; else a lane `lane` leads to on that lane's link
    /// which leads on to the link after it, or any there where the path ends, the nearest the
    /// path's lane across the link. None if `lane` leads to no such lane, or the path ends at
    /// `at`.
    fn onward(&self, path: &[LaneId], at: usize, lane: LaneId) -> Option<LaneId> {
        let &next = path.get(at + 1)?;
        let successors = self.graph.successors(lane);
        if successors.contains(&next) {
            return Some(next);
        }
        let (link, index) = (self.graph.lane(next).link, self.graph.lane(next).index);
        let after = path.get(at + 2).map(|&l| self.graph.lane(l).link);
        let leads_on = |l: LaneId| after.is_none_or(|a| self.graph.successors(l).iter().any(|&m| self.graph.lane(m).link == a));
        successors
            .iter()
            .copied()
            .filter(|&l| self.graph.lane(l).link == link && leads_on(l))
            .min_by_key(|&l| self.graph.lane(l).index.abs_diff(index))
    }

    /// The lanes of `lane`'s link that go on along leg `leg` of `route` by
    /// [`MicroSim::onward`], as a mask over their indices across the link: none if nothing
    /// follows.
    fn course(&self, route: &Route, leg: usize, lane: LaneId) -> u64 {
        let Route::Path(path) = route else { return 0 };
        self.graph.link_of(lane).lanes.iter().filter(|&&l| self.onward(path, leg, l).is_some()).fold(0, |m, &l| {
            let index = self.graph.lane(l).index;
            assert!(index < 64, "a link has fewer than 64 lanes");
            m | 1 << index
        })
    }

    /// How many lanes across the lane at `index` is from the nearest lane of `course`, a mask
    /// as [`MicroSim::course`] gives: 0 if it is one, or the mask is empty.
    fn off_course(course: u64, index: usize) -> usize {
        let (mut rest, mut nearest) = (course, None);
        while rest != 0 {
            let i = rest.trailing_zeros() as usize;
            nearest = Some(nearest.map_or(i.abs_diff(index), |n: usize| n.min(i.abs_diff(index))));
            rest &= rest - 1;
        }
        nearest.unwrap_or(0)
    }

    /// For each vehicle, the vehicle off course it lets in, if any: of those refused last step a
    /// lane of their link nearer their course, the rearmost whose rear the vehicle, the nearest
    /// in that lane wholly behind it, is behind.
    /// For each vehicle off course refused a lane nearer its course last step, the rearmost
    /// vehicle in that lane whose front is ahead of its rear: the one it would fall in behind.
    fn falling(&self, lanes: &[Vec<usize>]) -> Vec<Option<usize>> {
        let index: std::collections::HashMap<u64, usize> = self.vehicles.iter().enumerate().map(|(i, v)| (v.id, i)).collect();
        let mut out: Vec<Option<usize>> = vec![None; self.vehicles.len()];
        for &(id, target, why) in &self.kept {
            let Some(&c) = index.get(&id).filter(|_| !matches!(why, Kept::Incentive(_))) else { continue };
            let veh = &self.vehicles[c];
            if self.graph.lane(target).link != self.graph.lane(veh.lane).link {
                continue;
            }
            let course = self.course(&veh.route, veh.leg, veh.lane);
            if Self::off_course(course, self.graph.lane(target).index) >= Self::off_course(course, self.graph.lane(veh.lane).index) {
                continue;
            }
            let rear = veh.s - veh.driver.length;
            let into = &lanes[target.0];
            out[c] = into.get(into.partition_point(|&i| self.vehicles[i].s <= rear)).copied();
        }
        out
    }

    fn letting(&self, lanes: &[Vec<usize>]) -> Vec<Option<usize>> {
        let index: std::collections::HashMap<u64, usize> = self.vehicles.iter().enumerate().map(|(i, v)| (v.id, i)).collect();
        let mut out: Vec<Option<usize>> = vec![None; self.vehicles.len()];
        for &(id, target, why) in &self.kept {
            let Some(&c) = index.get(&id).filter(|_| !matches!(why, Kept::Incentive(_))) else { continue };
            let veh = &self.vehicles[c];
            if self.graph.lane(target).link != self.graph.lane(veh.lane).link {
                continue;
            }
            let course = self.course(&veh.route, veh.leg, veh.lane);
            if Self::off_course(course, self.graph.lane(target).index) >= Self::off_course(course, self.graph.lane(veh.lane).index) {
                continue;
            }
            let rear = veh.s - veh.driver.length;
            let into = &lanes[target.0];
            let Some(&n) = into.partition_point(|&i| self.vehicles[i].s <= rear).checked_sub(1).map(|k| &into[k]) else { continue };
            if out[n].is_none_or(|o| rear < self.vehicles[o].s - self.vehicles[o].driver.length) {
                out[n] = Some(c);
            }
        }
        out
    }

    /// On each lane before `lane`, the vehicle nearest its end if its route goes on into
    /// `lane`, with the distance from its front to that end.
    fn entering(&self, lanes: &[Vec<usize>], lane: LaneId) -> Vec<(usize, f64)> {
        self.predecessors[lane.0]
            .iter()
            .filter_map(|&p| {
                let &j = lanes[p.0].last()?;
                let f = &self.vehicles[j];
                (self.next_lane(&f.route, f.leg, p, 0) == Some(lane)).then(|| (j, self.graph.lane_length(p) - f.s))
            })
            .collect()
    }

    /// The vehicle gone on from `lane` whose rear hangs farthest back onto it, if any: on a
    /// lane after `lane`, its rearmost vehicle, in the lens, if it crossed there from `lane` and
    /// its rear is still short of the start; with that rear, m, negative, from the start.
    fn hanging_back(&self, first: &dyn Fn(LaneId) -> Option<usize>, lane: LaneId) -> Option<(usize, f64)> {
        self.graph
            .successors(lane)
            .iter()
            .filter_map(|&n| {
                let j = first(n)?;
                let l = &self.vehicles[j];
                let rear = l.s - l.driver.length;
                (l.from == Some(lane) && rear < 0.0).then_some((j, rear))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// One pass of MOBIL over every vehicle, from the start-of-step state. `acc` is what each
    /// vehicle drives by and `judged` what it would by its own set: a change compares `judged`
    /// before with the set's a after, so a queue's head on its free start is not drawn to every
    /// lane beside it by its own lower a. A vehicle changes at most once a step, and a vehicle whose leader or follower, old or new, has already moved
    /// in or out this step waits for the next. A vehicle with no follower in the new lane
    /// counts as its followers the vehicles about to cross into that lane from each lane at the
    /// junction behind, if any; one with no leader there counts as its leader a vehicle that has
    /// crossed out of that lane at the junction ahead whose rear still hangs back onto it,
    /// whichever lane it went on to. A vehicle that moves to a lane whose line is not
    /// green stops for it, however near it is, so the braking that takes counts against the
    /// change: a change is never a way through a red. With
    /// [`set_give_way_at_b_safe`](Self::set_give_way_at_b_safe), one that moves to a lane whose
    /// end gives way, and would give way there, stops for that end the same way.
    ///
    /// No vehicle moves farther off course. Where the run lets vehicles change lane for their
    /// route, one off course moves a lane nearer its course whenever the safety criterion holds
    /// and it would itself brake no harder than b_safe there, whatever the incentive; that
    /// change comes before any other it might make.
    #[allow(clippy::too_many_arguments)]
    fn change_lanes(
        &mut self,
        rule: Mobil,
        lanes: &mut [Vec<usize>],
        acc: &mut [f64],
        judged: &[f64],
        latches: &mut [Option<LaneId>],
        releases: &mut [bool],
        freed: &mut [bool],
    ) {
        let n = self.vehicles.len();
        let mut touched = vec![false; n];
        let floor = self.gap_floor;
        let idm = |p: &IdmParams, v: f64, gap: f64, v_lead: f64| p.acceleration_with(v, gap.max(1e-3), v_lead, floor);
        let t = self.time();
        let red = |lane: LaneId| self.stop_lines[lane.0].is_some_and(|l| !l.is_green(t));
        let mut moves = Vec::new();
        for c in 0..n {
            if touched[c] {
                continue;
            }
            let firsts = |l: LaneId| lanes[l.0].first().copied();
            let veh = &self.vehicles[c];
            // A vehicle whose rear is still back over the junction it has crossed does not change
            // lane: a change is instant, and would carry that rear across lanes it never drove.
            if veh.from.is_some() && veh.s < veh.driver.length {
                continue;
            }
            // The lanes of its link that lead on, found once for its own lane and those beside.
            let course = self.course(&veh.route, veh.leg, veh.lane);
            let off = Self::off_course(course, self.graph.lane(veh.lane).index);
            // The lanes beside it it may move to, none farther off course nor closed, and how far
            // off course each is.
            let targets: Vec<(LaneId, usize)> = self
                .beside(veh.lane)
                .map(|target| (target, Self::off_course(course, self.graph.lane(target).index)))
                .filter(|&(target, off_target)| off_target <= off && !self.closed[target.0])
                .collect();
            if targets.is_empty() {
                continue;
            }
            let from = &lanes[veh.lane.0];
            let pos = from.iter().position(|&i| i == c).unwrap();
            let (old_follower, old_leader) = (pos.checked_sub(1).map(|k| from[k]), from.get(pos + 1).copied());
            // The best change so far: its incentive, the lane, what is ahead there, and the new
            // follower and leader.
            type Candidate = (f64, LaneId, Ahead, Vec<usize>);
            let mut best: Option<Candidate> = None;
            // Each lane weighed and refused, and the lanes worth moving to.
            let mut refused: Vec<(LaneId, Kept)> = Vec::new();
            let mut worth: Vec<LaneId> = Vec::new();
            let politeness = self.politeness_out[veh.lane.0].unwrap_or(rule.politeness);
            // What is ahead of c in its own lane, which the keep-right rules read when c would
            // move right.
            let here =
                rule.keep_right.map(|_| self.ahead(&firsts, veh.lane, veh.s, veh.v, &veh.route, veh.leg, veh.stopping_for, old_leader));
            for (target, off_target) in targets {
                let urged = self.for_route && off_target < off;
                let into = &lanes[target.0];
                let k = into.partition_point(|&i| self.vehicles[i].s < veh.s);
                let (new_follower, new_leader) = (k.checked_sub(1).map(|k| into[k]), into.get(k).copied());
                // Followers across the junction, and the gap each would have to this vehicle.
                let across: Vec<(usize, f64)> = if new_follower.is_none() {
                    self.entering(lanes, target).into_iter().map(|(j, dist)| (j, dist + veh.s - veh.driver.length)).collect()
                } else {
                    Vec::new()
                };
                // The leader across the junction ahead: a vehicle gone on from the target whose
                // rear still hangs back onto it, and the gap this vehicle would have to that rear.
                let beyond: Option<(usize, f64)> = if new_leader.is_none() {
                    self.hanging_back(&firsts, target).map(|(j, rear)| (j, self.graph.lane_length(target) + rear - veh.s))
                } else {
                    None
                };
                let near: Vec<usize> =
                    [new_follower, new_leader, beyond.map(|b| b.0)].into_iter().flatten().chain(across.iter().map(|a| a.0)).collect();
                if near.iter().any(|&j| touched[j]) {
                    refused.push((target, Kept::Busy));
                    continue;
                }
                // Room: neither neighbour may overlap it, nor a vehicle across either junction.
                if new_leader.is_some_and(|j| self.vehicles[j].s - veh.s - self.vehicles[j].driver.length <= 0.0)
                    || new_follower.is_some_and(|j| veh.s - self.vehicles[j].s - veh.driver.length <= 0.0)
                    || across.iter().any(|&(_, gap)| gap <= 0.0)
                    || beyond.is_some_and(|(_, gap)| gap <= 0.0)
                {
                    refused.push((target, Kept::NoRoom));
                    continue;
                }
                let stopping = red(target).then_some(target);
                let ahead = self.ahead(&firsts, target, veh.s, veh.v, &veh.route, veh.leg, stopping, new_leader);
                let mut a_c_new = idm(&veh.driver, veh.v, ahead.gap, ahead.v_lead);
                if let Some(d) = ahead.line_behind_leader {
                    a_c_new = a_c_new.min(idm(&veh.driver, veh.v, d, 0.0));
                }
                // With giving way at b_safe, one that would give way at the new lane's end stops
                // for it, as for a line that is not green.
                let to_end = self.graph.lane_length(target) - veh.s;
                let wants_gap = self.yields[target.0].as_ref().is_some_and(|y| self.wants_gap(y, target, to_end, veh.v, new_leader));
                if self.give_way_at_b_safe && stopping.is_none() && wants_gap {
                    a_c_new = a_c_new.min(idm(&veh.driver, veh.v, to_end, 0.0));
                }
                if urged && a_c_new < -rule.b_safe {
                    refused.push((target, Kept::OwnBraking));
                    continue;
                }
                let (mut gain_n, mut gain_o) = (0.0, 0.0);
                if let Some(j) = new_follower {
                    // Safety asks what c's arrival costs n; the gain counts the line n stops
                    // at as well, as a_n does, or a follower braking for a red seems to gain
                    // from any leader put in front of it.
                    let f = &self.vehicles[j];
                    let behind = self.ahead(&firsts, f.lane, f.s, f.v, &f.route, f.leg, f.stopping_for, Some(c));
                    let mut a_n_new = idm(&f.driver, f.v, behind.gap, behind.v_lead);
                    if a_n_new < -rule.b_safe {
                        refused.push((target, Kept::Follower));
                        continue;
                    }
                    if let Some(d) = behind.line_behind_leader {
                        a_n_new = a_n_new.min(idm(&f.driver, f.v, d, 0.0));
                    }
                    gain_n = a_n_new - judged[j];
                }
                let mut unsafe_across = false;
                for &(j, gap) in &across {
                    // One that stops at its own line before the junction is not held by this one.
                    let f = &self.vehicles[j];
                    let stops = latches[j].is_some() || f.stopping_for == Some(f.lane);
                    let a_n_new = if stops { judged[j] } else { idm(&f.driver, f.v, gap, veh.v).min(judged[j]) };
                    unsafe_across |= a_n_new < -rule.b_safe;
                    gain_n += a_n_new - judged[j];
                }
                if unsafe_across {
                    refused.push((target, Kept::Across));
                    continue;
                }
                if let Some(j) = old_follower {
                    let f = &self.vehicles[j];
                    let behind = self.ahead(&firsts, f.lane, f.s, f.v, &f.route, f.leg, f.stopping_for, old_leader);
                    let mut a_o_new = idm(&f.driver, f.v, behind.gap, behind.v_lead);
                    if let Some(d) = behind.line_behind_leader {
                        a_o_new = a_o_new.min(idm(&f.driver, f.v, d, 0.0));
                    }
                    gain_o = a_o_new - judged[j];
                }
                let incentive = match rule.keep_right {
                    None => a_c_new - judged[c] + politeness * (gain_n + gain_o) - rule.threshold,
                    Some(k) => {
                        // The right lane's acceleration, capped behind a slower vehicle ahead in
                        // the left lane that is not in congested traffic.
                        let eur = |a_right: f64, a_left: f64, left: &Ahead| {
                            if left.vehicle && veh.v > left.v_lead && left.v_lead > k.v_crit {
                                a_right.min(a_left)
                            } else {
                                a_right
                            }
                        };
                        if self.graph.lane(target).index < self.graph.lane(veh.lane).index {
                            let here = here.as_ref().expect("computed under the keep-right rules");
                            eur(a_c_new, judged[c], here) - judged[c] + politeness * gain_o - (rule.threshold - k.bias)
                        } else {
                            a_c_new - eur(judged[c], a_c_new, &ahead) + politeness * gain_n - (rule.threshold + k.bias)
                        }
                    }
                };
                let score = if urged { f64::INFINITY } else { incentive };
                if !(urged || incentive > 0.0) {
                    refused.push((target, Kept::Incentive(incentive)));
                } else {
                    worth.push(target);
                    if best.as_ref().is_none_or(|b| score > b.0) {
                        best = Some((score, target, ahead, near));
                    }
                }
            }
            let id = veh.id;
            let Some((score, target, ahead, new)) = best else {
                self.kept.extend(refused.into_iter().map(|(l, k)| (id, l, k)));
                continue;
            };
            if [old_follower, old_leader].iter().flatten().any(|&j| touched[j]) {
                self.kept.extend(refused.into_iter().map(|(l, k)| (id, l, k)));
                self.kept.extend(worth.into_iter().map(|l| (id, l, Kept::Busy)));
                continue;
            }
            for j in [Some(c), old_follower, old_leader].into_iter().flatten().chain(new) {
                touched[j] = true;
            }
            let mover = &self.vehicles[c];
            let mut a = idm(&mover.driver, mover.v, ahead.gap, ahead.v_lead);
            if let Some(d) = ahead.line_behind_leader {
                a = a.min(idm(&mover.driver, mover.v, d, 0.0));
            }
            acc[c] = a;
            latches[c] = ahead.latch;
            releases[c] = ahead.release;
            freed[c] = ahead.v_lead >= self.start_delay.1 && ahead.line_behind_leader.is_none();
            let from = self.vehicles[c].lane;
            lanes[from.0].retain(|&i| i != c);
            let k = lanes[target.0].partition_point(|&i| self.vehicles[i].s < self.vehicles[c].s);
            lanes[target.0].insert(k, c);
            moves.push((c, target, score == f64::INFINITY));
        }
        for (c, target, urged) in moves {
            let stopping = self.stop_lines[target.0].is_some_and(|l| !l.is_green(t));
            let veh = &mut self.vehicles[c];
            self.changed.push((veh.id, veh.lane, target, urged));
            veh.stopping_for = stopping.then_some(target);
            veh.lane = target;
            if let Route::Path(path) = &mut veh.route {
                path[veh.leg] = target;
            }
            self.log.lane_changes += 1;
            self.log.route_changes += usize::from(urged);
        }
    }

    /// Runs whole steps until the clock reaches `t`.
    pub fn run_until(&mut self, t: f64) {
        while self.time() + 0.5 * self.dt < t {
            self.step();
        }
    }

    /// Inserts at most one waiting vehicle per source, by [`MicroSim::insert`].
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
            if self.insert(lane, route, f64::INFINITY).is_some() {
                self.feeds[f].waiting -= 1;
            }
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
    fn new_drivers_take_over_the_cars_and_the_heavy_vehicles_on_the_road() {
        let p = lankershim();
        let mut g = LaneGraph::new();
        let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([500.0, 0.0]));
        let link = g.add_link(a, b, 500.0, 1);
        let lane = g.link(link).lanes[0];
        let mut sim = MicroSim::new(g, p, 0.1, StopDecision { reaction: 0.0, deceleration: p.b });
        let truck = IdmParams { v0: p.v0 * 2.0 / 3.0, length: 12.0, ..p };
        let car = sim.place(lane, 100.0, 10.0, Route::Follow);
        let heavy = sim.place_as(lane, 300.0, 10.0, Route::Follow, truck);
        sim.set_heavy(heavy);
        let (slow, slow_truck) = (IdmParams { v0: 15.0, ..p }, IdmParams { v0: 12.0, ..truck });
        sim.set_drivers(slow, None);
        let driver = |sim: &MicroSim, id: u64| *sim.vehicles().iter().find(|v| v.id == id).unwrap().driver();
        assert_eq!((driver(&sim, car), driver(&sim, heavy), *sim.idm()), (slow, truck, slow));
        sim.set_drivers(p, Some(slow_truck));
        assert_eq!((driver(&sim, car), driver(&sim, heavy)), (p, slow_truck));
    }

    #[test]
    fn a_cap_holds_a_vehicle_under_the_limit_it_drives_by_and_lifts_with_it() {
        let p = lankershim();
        let mut g = LaneGraph::new();
        let js: Vec<_> = (0..3).map(|i| g.add_junction([i as f64 * 400.0, 0.0])).collect();
        let links: Vec<LinkId> = js.windows(2).map(|w| g.add_link(w[0], w[1], 400.0, 1)).collect();
        let lanes: Vec<LaneId> = links.iter().map(|&l| g.link(l).lanes[0]).collect();
        g.connect(lanes[0], lanes[1]);
        let mut sim = MicroSim::new(g, p, 0.1, StopDecision { reaction: 0.0, deceleration: p.b });
        let id = sim.place(lanes[0], 10.0, p.v0, Route::Path(lanes.clone()));
        let at = |sim: &MicroSim| sim.vehicles().iter().find(|v| v.id == id).unwrap().clone();
        // A cap below the limit's v0 is the v0; one above it leaves the limit's; lifted, the set's.
        sim.set_link_limit(links[0], Some(SpeedLimit { limit: 10.0, share: 0.5 }));
        sim.set_link_cap(links[0], Some(8.0));
        assert_eq!((at(&sim).driver().v0, sim.link_cap(links[0])), (8.0, Some(8.0)));
        sim.set_link_cap(links[0], Some(p.v0));
        assert_eq!(at(&sim).driver().v0, p.v0 - 0.5 * (p.v0 - 10.0));
        sim.set_link_limit(links[0], None);
        sim.set_link_cap(links[0], Some(8.0));
        assert_eq!(at(&sim).driver().v0, 8.0);
        while at(&sim).lane == lanes[0] {
            sim.step();
            assert!(at(&sim).v < 8.5);
        }
        // Signed again as the next step begins, like a limit left behind.
        sim.step();
        assert_eq!((at(&sim).driver().v0, sim.link_cap(links[1])), (p.v0, None));
    }

    #[test]
    fn a_vehicle_drives_by_the_limit_on_its_link_and_leaves_it_behind() {
        let p = lankershim();
        let mut g = LaneGraph::new();
        let js: Vec<_> = (0..4).map(|i| g.add_junction([i as f64 * 400.0, 0.0])).collect();
        let links: Vec<LinkId> = js.windows(2).map(|w| g.add_link(w[0], w[1], 400.0, 1)).collect();
        let lanes: Vec<LaneId> = links.iter().map(|&l| g.link(l).lanes[0]).collect();
        for w in lanes.windows(2) {
            g.connect(w[0], w[1]);
        }
        let mut sim = MicroSim::new(g, p, 0.1, StopDecision { reaction: 0.0, deceleration: p.b });
        let limit = SpeedLimit { limit: 8.0, share: 1.0 };
        sim.set_link_limit(links[1], Some(limit));
        let id = sim.place(lanes[0], 10.0, p.v0, Route::Path(lanes.clone()));
        let at = |sim: &MicroSim| sim.vehicles().iter().find(|v| v.id == id).unwrap().clone();
        let mut slowest_on_the_limit = f64::INFINITY;
        while sim.vehicles().iter().any(|v| v.id == id) && at(&sim).lane != lanes[2] {
            sim.step();
            let v = at(&sim);
            if v.lane == lanes[1] && v.s > 300.0 {
                assert_eq!((v.driver().v0, *v.free()), (8.0, p));
                slowest_on_the_limit = slowest_on_the_limit.min((v.v - 8.0).abs());
            }
        }
        assert!(slowest_on_the_limit < 0.5, "it drives near the limit by its link's end: {slowest_on_the_limit:.2} m/s off");
        sim.step();
        assert_eq!(*at(&sim).driver(), p);
        assert_eq!((sim.link_limit(links[1]), sim.link_idm(links[1]).v0, sim.link_idm(links[0])), (Some(limit), 8.0, p));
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

    #[test]
    fn euler_moves_a_vehicle_at_its_starting_speed_and_ballistic_at_the_mean() {
        let p = lankershim();
        let step_once = |update: Update| {
            let mut g = LaneGraph::new();
            let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([2000.0, 0.0]));
            let link = g.add_link(a, b, 2000.0, 1);
            let lane = g.link(link).lanes[0];
            let mut sim = MicroSim::new(g, p, 0.25, StopDecision { reaction: 0.0, deceleration: p.b });
            sim.set_update(update);
            sim.place(lane, 100.0, 0.0, Route::Follow);
            sim.step();
            (sim.vehicles()[0].s, sim.vehicles()[0].v)
        };
        // From rest on open road the IDM accelerates at a: both reach a·dt, and only the
        // ballistic update moves, by half a·dt².
        let ((sb, vb), (se, ve)) = (step_once(Update::Ballistic), step_once(Update::Euler));
        assert!((vb - p.a * 0.25).abs() < 1e-9 && (ve - vb).abs() < 1e-12, "{vb} {ve}");
        assert!((sb - 100.0 - 0.5 * p.a * 0.0625).abs() < 1e-9, "{sb}");
        assert_eq!(se, 100.0);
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
        sim.add_stop_line(StopLine { lane: inl, cycle, offset: 0.0, green_start, green_end, amber: 0.0, hold: None });
        sim.add_source(Source { lane: inl, headway, start: 0.0, route: Route::Path(vec![inl, out]) });
        (sim, inl)
    }

    #[test]
    fn a_vehicle_whose_path_ends_at_a_stop_line_leaves_there_crossing_nothing() {
        let (mut sim, inl) = junction(60.0, 30.0, 4.0);
        let id = sim.place(inl, 300.0, 10.0, Route::Path(vec![inl]));
        for _ in 0..(120.0 / sim.dt()) as usize {
            sim.step();
        }
        assert!(sim.vehicle(id).is_none(), "it has left");
        assert!(sim.log().crossings.iter().any(|c| c.vehicle != id), "the others cross");
        assert!(!sim.log().crossings.iter().any(|c| c.vehicle == id), "it crossed the line");
        assert!(!sim.log().conflicts.iter().any(|c| c.first == id || c.second == id));
    }

    /// An approach and an exit through an unsignalled junction, and the two links' ids.
    fn through() -> (MicroSim, LaneId, LinkId, LinkId) {
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
        let approach = g.add_link(a, b, 400.0, 1);
        let exit = g.add_link(b, c, 300.0, 1);
        let (inl, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
        g.connect(inl, out);
        let sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        (sim, inl, approach, exit)
    }

    #[test]
    fn a_vehicle_holds_for_a_crossing_in_use_at_either_side_of_the_junction_and_goes_once_it_clears() {
        for near in [true, false] {
            let (mut sim, inl, approach, exit) = through();
            let id = sim.place(inl, 200.0, 0.0, Route::Follow);
            let (link, at_end) = if near { (approach, true) } else { (exit, false) };
            sim.set_crossing_in_use(link, at_end, true);
            sim.run_until(60.0);
            let v = sim.vehicle(id).expect("it holds on the approach");
            assert_eq!(v.lane, inl);
            assert!(v.v < 0.2 && sim.graph().lane_length(inl) - v.s < lankershim().s0 + 0.5, "at {} m and {} m/s", v.s, v.v);
            sim.set_crossing_in_use(link, at_end, false);
            sim.run_until(120.0);
            assert_eq!(sim.log().exited, 1);
            assert_eq!(sim.log().over_walkers, 0);
        }
    }

    #[test]
    fn only_the_vehicle_whose_lane_end_is_ahead_is_held_for_walkers_and_never_at_red() {
        let (mut sim, inl, approach, _) = through();
        let head = sim.place(inl, 200.0, 0.0, Route::Follow);
        sim.place(inl, 150.0, 0.0, Route::Follow);
        sim.set_crossing_in_use(approach, true, true);
        sim.run_until(60.0);
        assert_eq!(sim.held_for_walkers(), [head]);
        assert!((sim.log().held_for_walkers - 60.0).abs() < 0.1, "{}", sim.log().held_for_walkers);
        sim.set_crossing_in_use(approach, true, false);
        sim.step();
        assert!(sim.held_for_walkers().is_empty());

        let (mut sim, inl) = junction_from(60.0, 30.0, 60.0, 1e9);
        sim.place(inl, 200.0, 0.0, Route::Follow);
        sim.set_crossing_in_use(sim.graph().lane(inl).link, true, true);
        sim.run_until(20.0);
        assert!(sim.held_for_walkers().is_empty(), "at red the line holds it");
        assert_eq!(sim.log().held_for_walkers, 0.0);
    }

    #[test]
    fn a_vehicle_that_can_no_longer_stop_drives_over_a_crossing_in_use_and_is_counted() {
        let (mut sim, inl, _, exit) = through();
        sim.place(inl, 398.0, 14.0, Route::Follow);
        sim.set_crossing_in_use(exit, false, true);
        sim.run_until(1.0);
        assert_eq!(sim.log().over_walkers, 1);
        assert_eq!(sim.vehicles()[0].lane, sim.graph().link(exit).lanes[0]);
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
    fn each_vehicle_that_leaves_logs_its_metres_and_seconds() {
        let (mut sim, _) = junction(60.0, 30.0, 2.5);
        sim.run_until(900.0);
        let t = sim.time();
        let log = sim.log();
        assert_eq!(log.legs.len(), log.exited);
        // A vehicle that exits drove the whole 700 m, and every vehicle's metres together are
        // the links' metres.
        assert!(log.legs.iter().all(|l| (l.metres - 700.0).abs() < 1e-6), "{:?}", log.legs.first());
        let driven: f64 = log.legs.iter().map(|l| l.metres).chain(sim.vehicles().iter().map(|v| v.leg_at(t).metres)).sum();
        assert!((driven - log.link_metres.iter().sum::<f64>()).abs() < 1e-6);
        // A red light slows some trips: the mean speeds spread below the free speed.
        let speeds: Vec<f64> = log.legs.iter().map(Leg::mean_speed).collect();
        let (lo, hi) = speeds.iter().fold((f64::INFINITY, 0.0f64), |(lo, hi), &v| (lo.min(v), hi.max(v)));
        assert!(lo < 0.6 * hi && hi < lankershim().v0, "{lo:.1} to {hi:.1} m/s");
        let taken = sim.take_off(|_| true).len();
        assert_eq!(sim.log().legs.len(), sim.log().exited + taken);
    }

    #[test]
    fn a_vehicle_crossing_into_an_outside_lane_is_handed_off() {
        // Green throughout; the exit is outside the run.
        let (mut sim, inl) = junction_from(60.0, 0.0, 60.0, 4.0);
        let out = sim.graph().successors(inl)[0];
        sim.set_outside(out, true);
        sim.run_until(300.0);
        let handed = sim.take_handoffs();
        let log = sim.log();
        assert_eq!(log.exited, 0);
        assert!(handed.len() > 50, "{} handed off", handed.len());
        assert_eq!(log.handed_off, handed.len());
        assert_eq!(log.inserted, log.handed_off + sim.vehicles().len());
        assert!(handed.iter().all(|h| h.lane == out && h.v > 0.0));
        assert!(sim.take_handoffs().is_empty());
        // Each leg ends at the approach's end, where the vehicle left the run.
        assert_eq!(sim.log().legs.len(), handed.len());
        assert!(sim.log().legs.iter().all(|l| (l.metres - 400.0).abs() < 1e-6 && l.mean_speed() > 0.0));
    }

    #[test]
    fn a_boundary_leader_at_rest_holds_vehicles_short_of_the_outside_lane() {
        let (mut sim, inl) = junction_from(60.0, 0.0, 60.0, 4.0);
        let out = sim.graph().successors(inl)[0];
        sim.set_outside(out, true);
        sim.set_boundary(out, Some((0.0, 0.0)));
        sim.run_until(300.0);
        assert!(sim.take_handoffs().is_empty());
        let len = sim.graph().lane_length(inl);
        let front = sim.vehicles().iter().map(|v| v.s).fold(0.0, f64::max);
        assert!(front < len && front > len - lankershim().s0 - 0.5, "front {front:.2} m of {len} m");
        assert!(sim.log().min_gap > 0.0);
        // Open road beyond lets them go.
        sim.set_boundary(out, None);
        sim.run_until(400.0);
        assert!(!sim.take_handoffs().is_empty());
    }

    #[test]
    fn insert_leaves_room_for_a_vehicle_coming_off_the_lane_behind() {
        let (mut sim, inl) = junction_from(60.0, 0.0, 60.0, 1e9);
        sim.take_off(|_| true);
        let out = sim.graph().successors(inl)[0];
        let len = sim.graph().lane_length(inl);
        sim.place(inl, len - 6.0, 10.0, Route::Path(vec![inl, out]));
        assert!(sim.insert(out, Route::Path(vec![out]), 10.0).is_none());
        sim.run_until(10.0);
        assert!(sim.insert(out, Route::Path(vec![out]), 10.0).is_some());
    }

    #[test]
    fn take_off_removes_vehicles_and_counts_them_handed_off() {
        let (mut sim, inl) = junction_from(60.0, 30.0, 60.0, 4.0);
        sim.run_until(60.0);
        let (n, total) = (sim.vehicles().iter().filter(|v| v.lane == inl).count(), sim.vehicles().len());
        assert!(n > 0 && n < total, "{n} of {total} on the approach");
        let gone = sim.take_off(|l| l == inl);
        assert_eq!(gone.len(), n);
        assert_eq!(sim.vehicles().len(), total - n);
        sim.set_outside(inl, true);
        assert_eq!(sim.log().handed_off, n);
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
    fn a_queue_s_head_moves_off_with_the_free_start_a_and_the_cars_behind_it_by_the_set_s() {
        // Red from 0 to 30 s, a vehicle every 3 s: a queue stands at the line by the green.
        let (mut sim, _) = junction_from(60.0, 30.0, 60.0, 3.0);
        sim.set_free_start(1.9, 60.0);
        sim.run_until(30.0);
        let ids: Vec<u64> = sim.vehicles().iter().map(|v| v.id).collect();
        assert!(ids.len() > 3, "{} vehicles", ids.len());
        assert!(sim.is_free_starting(ids[0]), "the head waits at the line with no one ahead");
        assert!(ids[1..].iter().all(|&id| !sim.is_free_starting(id)), "the cars behind follow a leader");
        sim.run_until(31.0);
        // A second of the green from a standstill: near 1.9 m/s, where the set's a gives near 3.8.
        let v = sim.vehicle(ids[0]).unwrap().v;
        assert!(v > 1.6 && v < 1.95, "head at {v} m/s");
        assert!(sim.is_free_starting(ids[0]));
    }

    #[test]
    fn a_head_with_a_vehicle_within_the_clear_distance_past_its_line_moves_off_by_the_set_s_a() {
        // A vehicle standing 30 m into the exit is within 60 m of the head; one 100 m in is not.
        for (at, free) in [(30.0, false), (100.0, true)] {
            let (mut sim, inl) = junction_from(60.0, 30.0, 60.0, 1e9);
            sim.set_free_start(1.9, 60.0);
            let out = sim.graph().successors(inl)[0];
            sim.run_until(29.9);
            sim.place(out, at, 0.0, Route::Follow);
            sim.run_until(31.0);
            let head = sim.vehicles().iter().find(|v| v.lane == inl).unwrap();
            assert_eq!(sim.is_free_starting(head.id), free, "a vehicle {at} m into the exit");
            assert_eq!(head.v < 1.95, free, "head at {} m/s with a vehicle {at} m into the exit", head.v);
        }
    }

    #[test]
    fn a_vehicle_that_crosses_the_network_logs_each_link_s_length() {
        let (mut sim, _) = junction_from(60.0, 0.0, 60.0, 1e9);
        sim.run_until(120.0);
        assert_eq!(sim.log().exited, 1);
        let m = &sim.log().link_metres;
        assert!((m[0] - 400.0).abs() < 1e-9 && (m[1] - 300.0).abs() < 1e-9, "{m:?}");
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
        sim.add_stop_line(StopLine { lane: inl, cycle: 1e9, offset: 0.0, green_start: 0.0, green_end: 1.0, amber: 0.0, hold: None });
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

    /// Kesting, Treiber and Helbing's Table 1 values with the IDM, as traffic-design exports
    /// them, and a politeness from their swept range; here only test inputs.
    fn mobil(politeness: f64) -> Mobil {
        Mobil { politeness, b_safe: 4.0, threshold: 0.1, keep_right: None }
    }

    /// A 400 m two-lane approach whose kerb lane ends at a line that is never green, both lanes
    /// feeding a one-lane exit, or only the kerb lane if `outer_connects` is false.
    fn blocked_kerb_lane(outer_connects: bool) -> (MicroSim, LaneId, LaneId, LaneId) {
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
        let (approach, exit) = (g.add_link(a, b, 400.0, 2), g.add_link(b, c, 300.0, 1));
        let (kerb, outer, out) = (g.link(approach).lanes[0], g.link(approach).lanes[1], g.link(exit).lanes[0]);
        g.connect(kerb, out);
        if outer_connects {
            g.connect(outer, out);
        }
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        sim.add_stop_line(StopLine { lane: kerb, cycle: 1e9, offset: 0.0, green_start: 0.0, green_end: 0.0, amber: 0.0, hold: None });
        (sim, kerb, outer, out)
    }

    #[test]
    fn vehicles_leave_a_blocked_lane_for_the_free_one_beside_it() {
        let (mut sim, kerb, _, _) = blocked_kerb_lane(true);
        sim.add_source(Source { lane: kerb, headway: 4.0, start: 0.0, route: Route::Follow });
        sim.set_lane_changes(mobil(0.5));
        sim.run_until(600.0);
        let log = sim.log();
        assert!(log.exited > 100, "{} exited", log.exited);
        // Each car moves out once, and none moves back.
        assert!(log.lane_changes >= log.exited && log.lane_changes <= log.inserted, "{} changes", log.lane_changes);
        assert!(log.crossings.iter().all(|c| c.lane != kerb), "nothing crosses the kerb lane's line");
        assert!(log.min_gap > 0.0, "min gap {}", log.min_gap);
    }

    #[test]
    fn without_mobil_a_blocked_lane_holds_its_vehicles() {
        let (mut sim, kerb, _, _) = blocked_kerb_lane(true);
        sim.add_source(Source { lane: kerb, headway: 4.0, start: 0.0, route: Route::Follow });
        sim.run_until(300.0);
        assert_eq!((sim.log().exited, sim.log().lane_changes), (0, 0));
    }

    #[test]
    fn no_vehicle_changes_into_a_lane_closed_to_changes() {
        let (mut sim, kerb, outer, _) = blocked_kerb_lane(true);
        sim.add_source(Source { lane: kerb, headway: 4.0, start: 0.0, route: Route::Follow });
        sim.set_lane_changes(mobil(0.5));
        sim.close_to_changes(outer, true);
        sim.run_until(300.0);
        assert_eq!((sim.log().exited, sim.log().lane_changes), (0, 0));
    }

    #[test]
    fn vehicles_still_change_out_of_a_lane_closed_to_changes() {
        let (mut sim, kerb, _, _) = blocked_kerb_lane(true);
        sim.add_source(Source { lane: kerb, headway: 4.0, start: 0.0, route: Route::Follow });
        sim.set_lane_changes(mobil(0.5));
        sim.close_to_changes(kerb, true);
        sim.run_until(300.0);
        assert!(sim.log().exited > 50 && sim.log().lane_changes >= sim.log().exited, "{:?}", sim.log());
    }

    #[test]
    fn a_vehicle_placed_with_its_own_set_drives_by_it_and_is_followed_by_its_length() {
        let (mut sim, kerb, _, _) = blocked_kerb_lane(true);
        let truck = IdmParams { v0: 10.0, length: 12.0, ..lankershim() };
        sim.place_as(kerb, 200.0, 0.0, Route::Follow, truck);
        sim.place(kerb, 100.0, 0.0, Route::Follow);
        sim.run_until(120.0);
        let (lead, back) = (&sim.vehicles()[0], &sim.vehicles()[1]);
        assert_eq!((*lead.driver(), *back.driver()), (truck, lankershim()));
        // Both queue at the line; the car stops s0 behind the truck's rear, 12 m back from its front.
        let gap = lead.s - back.s - truck.length;
        assert!(lead.v < 0.01 && back.v < 0.01 && (gap - truck.s0).abs() < 0.1, "gap {gap}");
    }

    #[test]
    fn on_open_road_each_vehicle_settles_at_its_own_desired_speed() {
        let mut g = LaneGraph::new();
        let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([5000.0, 0.0]));
        let road = g.add_link(a, b, 5000.0, 1);
        let lane = g.link(road).lanes[0];
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        let slow = IdmParams { v0: 10.0, ..lankershim() };
        sim.place_as(lane, 1000.0, 10.0, Route::Follow, slow);
        sim.place(lane, 0.0, 0.0, Route::Follow);
        sim.run_until(60.0);
        let v: Vec<f64> = sim.vehicles().iter().map(|v| v.v).collect();
        assert!((v[0] - 10.0).abs() < 0.01, "the slow one keeps 10 m/s: {v:?}");
        assert!(v[1] > 10.0 && v[1] <= lankershim().v0, "the car behind is not held to it yet: {v:?}");
    }

    #[test]
    fn a_change_is_refused_where_the_route_cannot_go_on_from_the_new_lane() {
        let (mut sim, kerb, _, out) = blocked_kerb_lane(false);
        sim.add_source(Source { lane: kerb, headway: 4.0, start: 0.0, route: Route::Path(vec![kerb, out]) });
        sim.set_lane_changes(mobil(0.5));
        sim.run_until(300.0);
        assert_eq!((sim.log().exited, sim.log().lane_changes), (0, 0));
    }

    #[test]
    fn a_path_whose_vehicle_changed_lane_may_still_be_extended() {
        // A one-lane feeder onto the kerb lane of a blocked approach: the vehicle moves out, and
        // its path's feeder lane no longer leads to the lane it is on.
        let mut g = LaneGraph::new();
        let js: Vec<_> = [-300.0, 0.0, 400.0, 700.0, 1000.0].iter().map(|&x| g.add_junction([x, 0.0])).collect();
        let (feeder, approach) = (g.add_link(js[0], js[1], 300.0, 1), g.add_link(js[1], js[2], 400.0, 2));
        let (exit, beyond) = (g.add_link(js[2], js[3], 300.0, 1), g.add_link(js[3], js[4], 300.0, 1));
        let (feed, kerb, outer) = (g.link(feeder).lanes[0], g.link(approach).lanes[0], g.link(approach).lanes[1]);
        let (out, on) = (g.link(exit).lanes[0], g.link(beyond).lanes[0]);
        for (a, b) in [(feed, kerb), (kerb, out), (outer, out), (out, on)] {
            g.connect(a, b);
        }
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        sim.add_stop_line(StopLine { lane: kerb, cycle: 1e9, offset: 0.0, green_start: 0.0, green_end: 0.0, amber: 0.0, hold: None });
        sim.set_lane_changes(mobil(0.5));
        let id = sim.place(feed, 0.0, 10.0, Route::Path(vec![feed, kerb, out]));
        while sim.vehicles()[0].lane != outer {
            sim.step();
            assert!(sim.time() < 120.0, "the vehicle never moved out");
        }
        sim.extend_route(id, &[on]);
        assert_eq!(sim.vehicles()[0].route(), &Route::Path(vec![feed, outer, out, on]));
    }

    /// A 400 m two-lane approach whose kerb lane feeds one exit and whose outer lane another,
    /// with vehicles fed onto the kerb lane on routes to the outer lane's exit.
    fn fork() -> (MicroSim, LaneId, LaneId) {
        let mut g = LaneGraph::new();
        let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]));
        let (c, d) = (g.add_junction([700.0, 0.0]), g.add_junction([400.0, 300.0]));
        let approach = g.add_link(a, b, 400.0, 2);
        let (ahead, left) = (g.add_link(b, c, 300.0, 1), g.add_link(b, d, 300.0, 1));
        let (kerb, outer) = (g.link(approach).lanes[0], g.link(approach).lanes[1]);
        let (straight, turn) = (g.link(ahead).lanes[0], g.link(left).lanes[0]);
        g.connect(kerb, straight);
        g.connect(outer, turn);
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        sim.add_source(Source { lane: kerb, headway: 4.0, start: 0.0, route: Route::Path(vec![kerb, turn]) });
        sim.set_lane_changes(mobil(0.5));
        (sim, straight, turn)
    }

    #[test]
    fn a_vehicle_changes_lane_to_take_the_turn_its_route_asks_for() {
        let (mut sim, _, _) = fork();
        sim.set_route_lane_changes();
        sim.run_until(300.0);
        let log = sim.log();
        assert!(log.exited > 50, "{} exited", log.exited);
        assert_eq!(log.missed, 0);
        assert!(log.route_changes >= log.exited && log.route_changes == log.lane_changes, "{log:?}");
    }

    #[test]
    fn a_vehicle_that_does_not_change_lane_misses_its_turn_and_goes_on_where_its_lane_leads() {
        // Only MOBIL's incentive moves a vehicle across, when it would gain by it.
        let (mut sim, straight, _) = fork();
        sim.run_until(300.0);
        let log = sim.log().clone();
        assert!(log.exited > 50, "{} exited", log.exited);
        assert_eq!(log.route_changes, 0);
        assert!(log.missed > 10 && log.missed + log.lane_changes <= log.inserted, "{log:?}");
        let misses = sim.take_misses();
        assert!(misses.len() == log.missed && misses.iter().all(|m| m.lane == straight));
    }

    #[test]
    fn a_vehicle_that_misses_its_turn_onto_a_lane_closed_to_entry_swerves_to_another_lanes_way_on() {
        // The kerb lane leads only straight on, closed: off course, a vehicle takes the outer
        // lane's turn at the line rather than drive the closed street.
        let (mut sim, straight, turn) = fork();
        sim.close_to_entry(straight, true);
        sim.run_until(300.0);
        let log = sim.log().clone();
        assert!(log.exited > 50, "{} exited", log.exited);
        assert_eq!((log.route_changes, log.missed), (0, 0), "{log:?}");
        let (ahead, left) = (sim.graph().lane(straight).link, sim.graph().lane(turn).link);
        assert_eq!(log.link_metres[ahead.0], 0.0);
        assert!(log.link_metres[left.0] > 0.0);
    }

    #[test]
    fn waiting_for_course_a_vehicle_beside_a_standing_queue_stops_and_takes_its_turn() {
        // The fork's approach, its outer lane packed with a standing queue to its red line until
        // 60 s, and a vehicle on the kerb lane bound for the outer lane's exit: with no room
        // beside it, it misses its turn, unless it waits at its lane's end for the queue to move.
        let run = |wait: bool| {
            let mut g = LaneGraph::new();
            let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]));
            let (c, d) = (g.add_junction([700.0, 0.0]), g.add_junction([400.0, 300.0]));
            let approach = g.add_link(a, b, 400.0, 2);
            let (ahead, left) = (g.add_link(b, c, 300.0, 1), g.add_link(b, d, 300.0, 1));
            let (kerb, outer) = (g.link(approach).lanes[0], g.link(approach).lanes[1]);
            let (straight, turn) = (g.link(ahead).lanes[0], g.link(left).lanes[0]);
            g.connect(kerb, straight);
            g.connect(outer, turn);
            let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
            sim.add_stop_line(StopLine { lane: outer, cycle: 1e9, offset: 0.0, green_start: 60.0, green_end: 1e9, amber: 0.0, hold: None });
            sim.set_lane_changes(mobil(0.5));
            sim.set_route_lane_changes();
            sim.set_wait_for_course(wait);
            let mut s = 399.0;
            while s > 100.0 {
                sim.place(outer, s, 0.0, Route::Path(vec![outer, turn]));
                s -= 7.5;
            }
            let id = sim.place(kerb, 150.0, 10.0, Route::Path(vec![kerb, turn]));
            let mut lanes = Vec::new();
            while sim.time() < 200.0 {
                sim.step();
                if let Some(v) = sim.vehicle(id).filter(|v| lanes.last() != Some(&v.lane)) {
                    lanes.push(v.lane);
                }
            }
            (sim.log().missed, lanes.contains(&turn), lanes.contains(&straight))
        };
        let (missed, turned, straight_on) = run(false);
        assert!(missed == 1 && !turned && straight_on, "{missed} missed");
        let (missed, turned, straight_on) = run(true);
        assert!(missed == 0 && turned && !straight_on, "{missed} missed");
    }

    #[test]
    fn keep_clear_by_rest_counts_a_slow_rearmost_vehicle_that_would_stop_near_the_start() {
        // The rearmost vehicle on the exit has its rear 1 m in at 2 m/s: above the speed that
        // all but stands, but it would come to rest well within a vehicle and s0 of the start.
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([500.0, 0.0]));
        let exit = g.add_link(b, c, 100.0, 1);
        g.add_link(a, b, 400.0, 1);
        let out = g.link(exit).lanes[0];
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        sim.set_keep_clear(true);
        sim.place(out, lankershim().length + 1.0, 2.0, Route::Path(vec![out]));
        let lanes = sim.by_lane();
        let first = |l: LaneId| lanes[l.0].first().copied();
        assert!(!sim.no_room(&first, out));
        sim.set_keep_clear_rest(true);
        assert!(sim.no_room(&first, out));
    }

    #[test]
    fn keep_clear_does_not_hide_a_leader_whose_rear_is_still_over_the_junction() {
        // A vehicle stands 3 m short of its line; past it, one that has just crossed has its rear
        // 4 m short of the exit's start, slowing so that it would rest within a vehicle and s0 of
        // the start. Keeping clear by rest, the vehicle behind still sees it as its leader.
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([500.0, 0.0]));
        let (approach, exit) = (g.add_link(a, b, 400.0, 1), g.add_link(b, c, 100.0, 1));
        let (ins, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
        g.connect(ins, out);
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        sim.set_keep_clear(true);
        sim.set_keep_clear_rest(true);
        sim.place(out, lankershim().length - 4.0, 2.0, Route::Path(vec![out]));
        let id = sim.place(ins, 397.0, 0.0, Route::Path(vec![ins, out]));
        let lanes = sim.by_lane();
        let first = |l: LaneId| lanes[l.0].first().copied();
        let v = sim.vehicle(id).unwrap().clone();
        let a = sim.ahead(&first, v.lane, v.s, v.v, &v.route, v.leg, None, None);
        assert!(a.vehicle && a.gap < 0.0, "gap {}", a.gap);
    }

    #[test]
    fn keep_clear_a_vehicle_holds_at_its_line_while_the_lane_past_it_is_full_to_its_start() {
        // A short exit full to its start, standing at its red line until 60 s, and a vehicle
        // coming up to the junction on green. Keeping clear it stands at its own line until the
        // exit moves; else it drives onto the junction behind the exit's last vehicle.
        let run = |keep: bool| {
            let mut g = LaneGraph::new();
            let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([430.0, 0.0]));
            let (approach, exit) = (g.add_link(a, b, 400.0, 1), g.add_link(b, c, 30.0, 1));
            let (ins, out) = (g.link(approach).lanes[0], g.link(exit).lanes[0]);
            g.connect(ins, out);
            let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
            sim.add_stop_line(StopLine { lane: out, cycle: 1e9, offset: 0.0, green_start: 60.0, green_end: 1e9, amber: 0.0, hold: None });
            sim.set_keep_clear(keep);
            let mut s = 29.0;
            while s > 5.0 {
                sim.place(out, s, 0.0, Route::Path(vec![out]));
                s -= 7.0;
            }
            let id = sim.place(ins, 300.0, 10.0, Route::Path(vec![ins, out]));
            while sim.time() < 55.0 {
                sim.step();
            }
            sim.vehicle(id).map(|v| v.lane == ins)
        };
        assert_eq!(run(true), Some(true));
        assert_eq!(run(false), Some(false));
    }

    #[test]
    fn let_in_a_vehicle_standing_at_its_lane_end_beside_a_queue_moving_off_gets_its_lane() {
        // The fork's approach, its outer lane a standing queue to its red line until 20 s, and a
        // vehicle at the kerb lane's red line, beside that queue's head, bound for the outer lane's
        // exit. When the queue moves off it changes lane sooner if those behind let it in.
        let run = |let_in: bool| {
            let mut g = LaneGraph::new();
            let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]));
            let (c, d) = (g.add_junction([700.0, 0.0]), g.add_junction([400.0, 300.0]));
            let approach = g.add_link(a, b, 400.0, 2);
            let (ahead, left) = (g.add_link(b, c, 300.0, 1), g.add_link(b, d, 300.0, 1));
            let (kerb, outer) = (g.link(approach).lanes[0], g.link(approach).lanes[1]);
            let (straight, turn) = (g.link(ahead).lanes[0], g.link(left).lanes[0]);
            g.connect(kerb, straight);
            g.connect(outer, turn);
            let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
            sim.add_stop_line(StopLine { lane: outer, cycle: 1e9, offset: 0.0, green_start: 20.0, green_end: 1e9, amber: 0.0, hold: None });
            sim.add_stop_line(StopLine { lane: kerb, cycle: 1e9, offset: 0.0, green_start: 1e9, green_end: 1e9, amber: 0.0, hold: None });
            sim.set_lane_changes(mobil(0.5));
            sim.set_route_lane_changes();
            sim.set_let_in(let_in);
            let mut s = 399.0;
            while s > 250.0 {
                sim.place(outer, s, 0.0, Route::Path(vec![outer, turn]));
                s -= 7.0;
            }
            let id = sim.place(kerb, 397.0, 0.0, Route::Path(vec![kerb, turn]));
            let mut seen = false;
            while sim.time() < 200.0 {
                sim.step();
                seen |= sim.letting_in().iter().any(|&(_, c)| c == id);
                if sim.vehicle(id).is_none_or(|v| v.lane != kerb) {
                    return (sim.time(), seen);
                }
            }
            (f64::INFINITY, seen)
        };
        let ((without, held_without), (with, held_with)) = (run(false), run(true));
        assert!(with < 30.0 && without > 50.0, "let in at {with}, not at {without}");
        assert!(held_with && !held_without, "a vehicle held back for it: {held_with} with letting in, {held_without} without");
    }

    #[test]
    fn fall_in_a_vehicle_off_course_beside_a_long_queue_reaches_its_lane() {
        // A 120 m approach, its kerb lane a standing queue at red from its line back to 30 m of
        // its start, leading to a side street; its outer lane leads straight on. A vehicle comes
        // on in the outer lane at speed bound for the side street. Without falling in it passes
        // beside the queue and misses; falling in, it slows behind the queue's tail and takes
        // the kerb lane.
        let run = |fall_in: bool| {
            let mut g = LaneGraph::new();
            let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([120.0, 0.0]));
            let (c, d) = (g.add_junction([420.0, 0.0]), g.add_junction([120.0, -300.0]));
            let approach = g.add_link(a, b, 120.0, 2);
            let (ahead, right) = (g.add_link(b, c, 300.0, 1), g.add_link(b, d, 300.0, 1));
            let (kerb, outer) = (g.link(approach).lanes[0], g.link(approach).lanes[1]);
            let (straight, turn) = (g.link(ahead).lanes[0], g.link(right).lanes[0]);
            g.connect(kerb, turn);
            g.connect(outer, straight);
            let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
            sim.add_stop_line(StopLine { lane: kerb, cycle: 1e9, offset: 0.0, green_start: 1e9, green_end: 1e9, amber: 0.0, hold: None });
            sim.set_lane_changes(mobil(0.5));
            sim.set_route_lane_changes();
            sim.set_fall_in(fall_in);
            let mut s = 119.0;
            while s > 40.0 {
                sim.place(kerb, s, 0.0, Route::Path(vec![kerb, turn]));
                s -= 7.0;
            }
            let id = sim.place(outer, 6.0, 12.0, Route::Path(vec![outer, turn]));
            let mut seen = false;
            while sim.time() < 60.0 {
                sim.step();
                seen |= sim.falling_in().iter().any(|&(v, _)| v == id);
                match sim.vehicle(id).map(|v| v.lane) {
                    Some(l) if l == kerb => return (true, seen),
                    Some(l) if l == outer => {}
                    _ => return (false, seen),
                }
            }
            (false, seen)
        };
        let ((without, fell_without), (with, fell_with)) = (run(false), run(true));
        assert!(with && !without, "took the kerb lane: {with} falling in, {without} not");
        assert!(fell_with && !fell_without, "fell in: {fell_with} with the trial, {fell_without} without");
    }

    #[test]
    fn a_vehicle_moves_past_a_stopped_one_onto_any_lane_that_leads_to_its_next_link() {
        // Two lanes, each leading to the same lane on the next link, and the kerb lane to a side
        // street too; the kerb lane red. A vehicle stands at the kerb lane's end, and another
        // comes up behind it. On a path into the next link's kerb lane it moves to the open lane,
        // which leads to that link as well, and goes on in its other lane, missing nothing; on a
        // path into the side street, which only the kerb lane leads to, it stays.
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
        let d = g.add_junction([400.0, -300.0]);
        let (approach, exit, side) = (g.add_link(a, b, 400.0, 2), g.add_link(b, c, 300.0, 2), g.add_link(b, d, 300.0, 1));
        let (ins, outs, side) = (g.link(approach).lanes.clone(), g.link(exit).lanes.clone(), g.link(side).lanes[0]);
        for (&i, &o) in ins.iter().zip(&outs) {
            g.connect(i, o);
        }
        g.connect(ins[0], side);
        let run = |route: Route| {
            let mut sim = MicroSim::new(g.clone(), lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
            sim.add_stop_line(StopLine {
                lane: ins[0],
                cycle: 1000.0,
                offset: 0.0,
                green_start: 900.0,
                green_end: 1000.0,
                amber: 0.0,
                hold: None,
            });
            sim.set_lane_changes(mobil(1.0));
            sim.set_route_lane_changes();
            sim.place(ins[0], 390.0, 0.0, Route::Path(vec![ins[0], outs[0]]));
            let id = sim.place(ins[0], 250.0, 10.0, route);
            // The lanes it is ever on.
            let mut on = Vec::new();
            while sim.time() < 60.0 {
                sim.step();
                if let Some(v) = sim.vehicle(id).filter(|v| on.last() != Some(&v.lane)) {
                    on.push(v.lane);
                }
            }
            (on, sim.log().missed)
        };
        assert_eq!(run(Route::Path(vec![ins[0], outs[0]])), (vec![ins[0], ins[1], outs[1]], 0));
        assert_eq!(run(Route::Path(vec![ins[0], side])).0, vec![ins[0]]);
    }

    #[test]
    fn a_vehicle_closer_behind_its_leader_than_its_s0_is_recorded_with_the_gap() {
        // One lane, three vehicles standing: the second 2 m behind the first, inside s0, and the
        // third 4 m behind the second, outside it. Only the second is recorded.
        let mut g = LaneGraph::new();
        let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]));
        let link = g.add_link(a, b, 400.0, 1);
        let lane = g.link(link).lanes[0];
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        let route = || Route::Path(vec![lane]);
        let first = sim.place(lane, 200.0, 0.0, route());
        let second = sim.place(lane, 193.0, 0.0, route());
        sim.place(lane, 184.0, 0.0, route());
        sim.step();
        let close = sim.close_gaps();
        assert_eq!(close.len(), 1, "{close:?}");
        assert_eq!((close[0].0, close[0].1), (second, first));
        assert!((close[0].2 - 2.0).abs() < 1e-9, "{close:?}");
    }

    #[test]
    fn a_lane_change_is_recorded_with_the_lanes_and_whether_it_was_for_the_route() {
        // The kerb lane red for good. With both lanes leading on, a vehicle with no route behind
        // the line moves out by MOBIL's incentive; with only the kerb lane leading on, one in the
        // outer lane bound on moves into the kerb lane for its route. Each change is recorded
        // for the step that made it and no other.
        let first = |outer_connects: bool, lane: fn(LaneId, LaneId) -> LaneId, route: fn(LaneId, LaneId) -> Route| {
            let (mut sim, kerb, outer, out) = blocked_kerb_lane(outer_connects);
            sim.set_lane_changes(mobil(0.5));
            sim.set_route_lane_changes();
            let id = sim.place(lane(kerb, outer), 300.0, 5.0, route(outer, out));
            while sim.time() < 60.0 {
                sim.step();
                if let [c] = sim.changed_lanes() {
                    let c = *c;
                    sim.step();
                    assert!(sim.changed_lanes().is_empty(), "{:?}", sim.changed_lanes());
                    return (c, id, kerb, outer);
                }
            }
            panic!("no change");
        };
        let (c, id, kerb, outer) = first(true, |kerb, _| kerb, |_, _| Route::Follow);
        assert_eq!(c, (id, kerb, outer, false));
        let (c, id, kerb, outer) = first(false, |_, outer| outer, |outer, out| Route::Path(vec![outer, out]));
        assert_eq!(c, (id, outer, kerb, true));
    }

    #[test]
    fn a_vehicle_that_keeps_its_lane_is_recorded_with_why() {
        // Two lanes, the kerb lane's line red throughout, two vehicles standing at it; the other
        // lane has no line. The first is bound for a side street only the kerb lane leads to, so
        // has no lane to move to. With a vehicle coming fast just behind it in the other lane, the
        // second stays for that follower; with none, it moves over.
        let run = |follower: bool| {
            let mut g = LaneGraph::new();
            let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
            let d = g.add_junction([400.0, -300.0]);
            let (approach, exit) = (g.add_link(a, b, 400.0, 2), g.add_link(b, c, 300.0, 2));
            let side = g.add_link(b, d, 300.0, 1);
            let (ins, outs) = (g.link(approach).lanes.clone(), g.link(exit).lanes.clone());
            for (&i, &o) in ins.iter().zip(&outs) {
                g.connect(i, o);
            }
            let side = g.link(side).lanes[0];
            g.connect(ins[0], side);
            let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
            sim.add_stop_line(StopLine {
                lane: ins[0],
                cycle: 1000.0,
                offset: 0.0,
                green_start: 999.0,
                green_end: 1000.0,
                amber: 0.0,
                hold: None,
            });
            sim.set_lane_changes(mobil(0.5));
            sim.place(ins[0], 399.0, 0.0, Route::Path(vec![ins[0], side]));
            let id = sim.place(ins[0], 390.0, 0.0, Route::Path(vec![ins[0], outs[0]]));
            if follower {
                sim.place(ins[1], 375.0, 15.0, Route::Path(vec![ins[1], outs[1]]));
            }
            sim.step();
            let kept: Vec<(LaneId, Kept)> = sim.kept_lanes().iter().filter(|k| k.0 == id).map(|k| (k.1, k.2)).collect();
            (kept, sim.vehicle(id).unwrap().lane, ins)
        };
        let (kept, lane, ins) = run(true);
        assert_eq!(kept, vec![(ins[1], Kept::Follower)]);
        assert_eq!(lane, ins[0]);
        let (kept, lane, ins) = run(false);
        assert!(kept.is_empty(), "{kept:?}");
        assert_eq!(lane, ins[1]);
    }

    #[test]
    fn a_queue_s_head_on_its_free_start_is_judged_by_its_set_s_a_and_keeps_its_lane() {
        // Two lanes, both red for 10 s, and one vehicle waiting at the kerb lane's line, the
        // other lane empty. Released, it moves off by the free-start a; were its own lane judged
        // by that and the other by the set's, the other would always look better.
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
        let (approach, exit) = (g.add_link(a, b, 400.0, 2), g.add_link(b, c, 300.0, 2));
        let (ins, outs) = (g.link(approach).lanes.clone(), g.link(exit).lanes.clone());
        for (&i, &o) in ins.iter().zip(&outs) {
            g.connect(i, o);
        }
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        for &lane in &ins {
            sim.add_stop_line(StopLine { lane, cycle: 1000.0, offset: 0.0, green_start: 10.0, green_end: 1000.0, amber: 0.0, hold: None });
        }
        sim.set_lane_changes(mobil(0.5));
        sim.set_free_start(1.9, 60.0);
        let id = sim.place(ins[0], 395.0, 0.0, Route::Path(vec![ins[0], outs[0]]));
        let mut freed = false;
        while sim.time() < 25.0 {
            sim.step();
            freed |= sim.is_free_starting(id);
        }
        assert!(freed, "it moves off as the queue's head");
        assert_eq!(sim.log().lane_changes, 0);
    }

    #[test]
    fn a_vehicle_stopping_for_a_red_does_not_change_back_and_forth() {
        // Two lanes, each with the same fixed-time line, the kerb lane fed four times as
        // often. At each red, the follower in the other lane brakes for its line either way,
        // so a change gains it nothing and no vehicle should go back to a lane it left.
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
        let (approach, exit) = (g.add_link(a, b, 400.0, 2), g.add_link(b, c, 300.0, 2));
        let (ins, outs) = (g.link(approach).lanes.clone(), g.link(exit).lanes.clone());
        for (&i, &o) in ins.iter().zip(&outs) {
            g.connect(i, o);
        }
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        for &lane in &ins {
            sim.add_stop_line(StopLine { lane, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 30.0, amber: 0.0, hold: None });
        }
        sim.add_source(Source { lane: ins[0], headway: 2.5, start: 0.0, route: Route::Follow });
        sim.add_source(Source { lane: ins[1], headway: 10.0, start: 0.0, route: Route::Follow });
        sim.set_lane_changes(mobil(1.0));
        let mut changes = std::collections::HashMap::new();
        while sim.time() < 600.0 {
            sim.step();
            for v in sim.vehicles() {
                let e = changes.entry(v.id).or_insert((v.lane, 0));
                if e.0 != v.lane && ins.contains(&v.lane) && ins.contains(&e.0) {
                    e.1 += 1;
                }
                e.0 = v.lane;
            }
        }
        assert!(sim.log().lane_changes > 0);
        let most = changes.values().map(|c| c.1).max().unwrap();
        assert!(most <= 1, "a vehicle changed lane {most} times");
    }

    /// A two-lane road, 2 km, with a driver faster than the run's.
    fn two_lane_road() -> (MicroSim, LaneId, LaneId, IdmParams) {
        let mut g = LaneGraph::new();
        let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([2000.0, 0.0]));
        let road = g.add_link(a, b, 2000.0, 2);
        let (right, left) = (g.link(road).lanes[0], g.link(road).lanes[1]);
        let sim = MicroSim::new(g, lankershim(), 0.25, StopDecision { reaction: 1.0, deceleration: 3.07 });
        let fast = IdmParams { v0: 120.0 / 3.6, t: 1.2, a: 1.5, b: 2.0, delta: 4.0, s0: 2.0, s1: 0.0, length: 4.0 };
        (sim, right, left, fast)
    }

    #[test]
    fn under_the_keep_right_rules_a_lone_vehicle_moves_right_and_under_the_symmetric_it_stays() {
        let lane_after = |keep_right: Option<KeepRight>| {
            let (mut sim, right, left, fast) = two_lane_road();
            sim.place_as(left, 100.0, 30.0, Route::Follow, fast);
            sim.set_lane_changes(Mobil { keep_right, ..mobil(0.0) });
            sim.step();
            (sim.vehicles()[0].lane, right, left)
        };
        let (lane, _, left) = lane_after(None);
        assert_eq!(lane, left);
        let (lane, right, _) = lane_after(Some(KeepRight { bias: 0.3, v_crit: 60.0 / 3.6 }));
        assert_eq!(lane, right);
    }

    #[test]
    fn under_the_keep_right_rules_a_vehicle_does_not_pass_on_the_right_above_the_critical_speed() {
        // A car at 30 m/s in the left lane, 50 m behind one at 25 m/s; the right lane is free.
        // With no bias, the only thing that can move it right is the gain of the free lane.
        // The rule against passing on the right caps that gain at nothing while the car ahead
        // is faster than v_crit; under v_crit, in congested traffic, it does not.
        let changes = |keep_right: Option<KeepRight>| {
            let (mut sim, _, left, fast) = two_lane_road();
            sim.place_as(left, 150.0, 25.0, Route::Follow, IdmParams { v0: 25.0, ..fast });
            sim.place_as(left, 100.0, 30.0, Route::Follow, fast);
            sim.set_lane_changes(Mobil { keep_right, ..mobil(0.0) });
            sim.step();
            sim.log().lane_changes
        };
        assert_eq!(changes(None), 1);
        assert_eq!(changes(Some(KeepRight { bias: 0.0, v_crit: 60.0 / 3.6 })), 0);
        assert_eq!(changes(Some(KeepRight { bias: 0.0, v_crit: 100.0 / 3.6 })), 1);
    }

    #[test]
    fn a_lane_may_set_the_politeness_of_a_vehicle_changing_out_of_it() {
        // A car at 15 m/s in the right lane, 60 m behind one at 10 m/s, gains a little by
        // moving left; a car 120 m back in the left lane at 30 m/s would brake safely but hard
        // for it. At p 1 that cost outweighs the gain; at p 0 it does not count.
        let changes = |run_p: f64, out_of_right: Option<f64>| {
            let (mut sim, right, left, fast) = two_lane_road();
            sim.place_as(right, 260.0, 10.0, Route::Follow, IdmParams { v0: 10.0, ..fast });
            sim.place_as(right, 200.0, 15.0, Route::Follow, fast);
            sim.place_as(left, 80.0, 30.0, Route::Follow, fast);
            sim.set_lane_changes(mobil(run_p));
            sim.set_politeness_out_of(right, out_of_right);
            sim.step();
            sim.log().lane_changes
        };
        assert_eq!(changes(1.0, None), 0);
        assert_eq!(changes(0.0, None), 1);
        assert_eq!(changes(1.0, Some(0.0)), 1);
    }

    #[test]
    fn a_change_that_would_brake_the_new_follower_past_b_safe_is_refused() {
        // A car standing at the never-green line, with one closing at 20 m/s in the
        // outer lane: 20 m behind, it would have to brake hard; 150 m behind, it need not.
        let changes_with_follower_at = |behind: f64| {
            let (mut sim, kerb, outer, out) = blocked_kerb_lane(true);
            sim.place(kerb, 397.0, 0.0, Route::Path(vec![kerb, out]));
            sim.place(outer, 397.0 - behind, 20.0, Route::Path(vec![outer, out]));
            sim.set_lane_changes(mobil(0.0));
            sim.step();
            sim.log().lane_changes
        };
        assert_eq!(changes_with_follower_at(20.0), 0);
        assert_eq!(changes_with_follower_at(150.0), 1);
    }

    #[test]
    fn a_change_is_refused_in_front_of_a_vehicle_about_to_cross_into_the_new_lane() {
        // Past the junction, a car stands in the kerb lane of a two-lane exit, with another
        // just behind it, in the gap, and a third arriving in the outer lane at 15 m/s. A change
        // to the outer lane would put the second car a metre and a half in front of the third:
        // refused. With the third 100 m back, there is room.
        let changes_with_arrival_at = |short: f64| {
            let mut g = LaneGraph::new();
            let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
            let (approach, exit) = (g.add_link(a, b, 400.0, 2), g.add_link(b, c, 300.0, 2));
            let (ins, outs) = (g.link(approach).lanes.clone(), g.link(exit).lanes.clone());
            for (&i, &o) in ins.iter().zip(&outs) {
                g.connect(i, o);
            }
            let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
            sim.place(outs[0], 12.0, 0.0, Route::Path(vec![outs[0]]));
            sim.place(outs[0], 1.0, 0.0, Route::Path(vec![outs[0]]));
            sim.place(ins[1], 400.0 - short, 15.0, Route::Path(vec![ins[1], outs[1]]));
            sim.set_lane_changes(mobil(0.0));
            sim.step();
            sim.log().lane_changes
        };
        assert_eq!(changes_with_arrival_at(4.5), 0);
        assert_eq!(changes_with_arrival_at(100.0), 1);
    }

    #[test]
    fn a_change_is_refused_under_a_rear_hanging_back_from_the_lane_after() {
        // At a junction, the kerb lane of a two-lane approach leads both straight on and into a
        // turn; the outer lane only straight on. A 19.8 m vehicle has just crossed from the kerb
        // lane into the turn, its rear still some 19 m back over the kerb lane. In the outer
        // lane a car stands a metre behind another, and the kerb lane beside it reads empty
        // along its own route straight on. A change under the hanging rear is refused; from
        // 20 m further back, with room to that rear, it is made.
        let changes_with_car_at = |front: f64| {
            let mut g = LaneGraph::new();
            let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]));
            let (c, d) = (g.add_junction([700.0, 0.0]), g.add_junction([400.0, 300.0]));
            let (approach, straight, turn) = (g.add_link(a, b, 400.0, 2), g.add_link(b, c, 300.0, 1), g.add_link(b, d, 300.0, 1));
            let ins = g.link(approach).lanes.clone();
            let (on, off) = (g.link(straight).lanes[0], g.link(turn).lanes[0]);
            g.connect(ins[0], off);
            g.connect(ins[0], on);
            g.connect(ins[1], on);
            let mut sim = MicroSim::new(g, lankershim(), 0.25, StopDecision { reaction: 1.0, deceleration: 3.07 });
            let long = IdmParams { length: 19.8, ..lankershim() };
            let id = sim.place_as(ins[0], 399.5, 5.0, Route::Path(vec![ins[0], off]), long);
            sim.place(ins[1], front + 6.0, 0.0, Route::Path(vec![ins[1], on]));
            sim.place(ins[1], front, 0.0, Route::Path(vec![ins[1], on]));
            sim.step();
            let v = sim.vehicle(id).unwrap();
            assert!(v.lane == off && v.from() == Some(ins[0]) && v.s < long.length, "crossed to {:?} at {}", v.lane, v.s);
            sim.set_lane_changes(mobil(0.0));
            sim.step();
            sim.log().lane_changes
        };
        assert_eq!(changes_with_car_at(390.0), 0);
        assert_eq!(changes_with_car_at(370.0), 1);
    }

    #[test]
    fn a_vehicle_whose_rear_is_still_over_the_junction_does_not_change_lane_until_it_is_clear() {
        // A two-lane approach leads straight on, lane to lane. A 19.8 m vehicle crosses in the
        // kerb lane with a car standing 30 m past the line there and the other lane empty: the
        // change it wants waits until its rear is clear of the junction.
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]));
        let (approach, straight) = (g.add_link(a, b, 400.0, 2), g.add_link(b, c, 300.0, 2));
        let (ins, ons) = (g.link(approach).lanes.clone(), g.link(straight).lanes.clone());
        g.connect(ins[0], ons[0]);
        g.connect(ins[1], ons[1]);
        let mut sim = MicroSim::new(g, lankershim(), 0.25, StopDecision { reaction: 1.0, deceleration: 3.07 });
        let long = IdmParams { length: 19.8, ..lankershim() };
        let id = sim.place_as(ins[1], 399.5, 5.0, Route::Path(vec![ins[1], ons[1]]), long);
        sim.place(ons[1], 30.0, 0.0, Route::Path(vec![ons[1]]));
        sim.step();
        let v = sim.vehicle(id).unwrap();
        assert!(v.lane == ons[1] && v.from() == Some(ins[1]) && v.s < long.length, "crossed to {:?} at {}", v.lane, v.s);
        sim.set_lane_changes(mobil(0.0));
        let mut changed_at = None;
        for _ in 0..80 {
            sim.step();
            if sim.log().lane_changes > 0 {
                changed_at = Some(sim.vehicle(id).unwrap().s);
                break;
            }
        }
        let s = changed_at.expect("the change is made once the rear is clear");
        assert!(s >= long.length && s < long.length + 4.0, "changed at {s}");
    }

    #[test]
    fn a_rear_hanging_back_from_a_lane_the_route_does_not_take_leads_a_vehicle_all_the_same() {
        // A one-lane approach leads straight on and into a turn. A 19.8 m vehicle has just
        // crossed into the turn, its rear still back over the approach; a car 30 m short of the
        // line is routed straight on. Its leader is that rear, not the open road its route shows.
        let mut g = LaneGraph::new();
        let (a, b) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]));
        let (c, d) = (g.add_junction([700.0, 0.0]), g.add_junction([400.0, 300.0]));
        let (approach, straight, turn) = (g.add_link(a, b, 400.0, 1), g.add_link(b, c, 300.0, 1), g.add_link(b, d, 300.0, 1));
        let (inl, on, off) = (g.link(approach).lanes[0], g.link(straight).lanes[0], g.link(turn).lanes[0]);
        g.connect(inl, off);
        g.connect(inl, on);
        let mut sim = MicroSim::new(g, lankershim(), 0.25, StopDecision { reaction: 1.0, deceleration: 3.07 });
        let long = IdmParams { length: 19.8, ..lankershim() };
        let crossed = sim.place_as(inl, 399.5, 5.0, Route::Path(vec![inl, off]), long);
        sim.step();
        let lead = sim.vehicle(crossed).unwrap().clone();
        let rear = lead.s - long.length;
        assert!(lead.lane == off && rear < 0.0, "crossed to {:?} at {}", lead.lane, lead.s);
        let id = sim.place(inl, 370.0, 10.0, Route::Path(vec![inl, on]));
        let v = sim.vehicle(id).unwrap().clone();
        let lanes = sim.by_lane();
        let first = |l: LaneId| lanes[l.0].first().copied();
        let a = sim.ahead(&first, v.lane, v.s, v.v, &v.route, v.leg, None, None);
        assert!(a.vehicle && (a.gap - (30.0 + rear)).abs() < 1e-9 && a.v_lead == lead.v, "gap {}", a.gap);
        assert_eq!(a.leader, Some(0));
    }

    #[test]
    fn a_leader_that_crossed_from_another_approach_is_read_at_the_exit_lane_s_start() {
        // Two one-lane approaches meet at one exit. A 19.8 m vehicle has just crossed from the
        // first, its rear still back over that approach; a car stands 1.5 m short of the second's
        // line. The car's leader is that vehicle, read at the exit's start: a 1.5 m gap, never the
        // negative one its rear would give projected back along the car's own approach.
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([500.0, 0.0]));
        let d = g.add_junction([400.0, -400.0]);
        let (first_in, second_in, exit) = (g.add_link(a, b, 400.0, 1), g.add_link(d, b, 400.0, 1), g.add_link(b, c, 100.0, 1));
        let (one, two, out) = (g.link(first_in).lanes[0], g.link(second_in).lanes[0], g.link(exit).lanes[0]);
        g.connect(one, out);
        g.connect(two, out);
        let mut sim = MicroSim::new(g, lankershim(), 0.25, StopDecision { reaction: 1.0, deceleration: 3.07 });
        let long = IdmParams { length: 19.8, ..lankershim() };
        let crossed = sim.place_as(one, 399.5, 5.0, Route::Path(vec![one, out]), long);
        sim.step();
        let lead = sim.vehicle(crossed).unwrap().clone();
        assert!(lead.lane == out && lead.s - long.length < 0.0, "crossed to {:?} at {}", lead.lane, lead.s);
        let id = sim.place(two, 398.5, 0.0, Route::Path(vec![two, out]));
        let v = sim.vehicle(id).unwrap().clone();
        let lanes = sim.by_lane();
        let first = |l: LaneId| lanes[l.0].first().copied();
        let a = sim.ahead(&first, v.lane, v.s, v.v, &v.route, v.leg, None, None);
        assert!(a.vehicle && (a.gap - 1.5).abs() < 1e-9 && a.v_lead == lead.v, "gap {}", a.gap);
        assert_eq!(a.across, Some(0));
        // The step records the pair, and nothing else that step: the long vehicle's leader is
        // nobody, and the car reads it on the lane after its own.
        sim.step();
        let across = sim.across_leaders();
        assert_eq!(across.len(), 1);
        assert!(across[0].0 == id && across[0].1 == crossed && across[0].3 == 0, "{across:?}");
        assert!((across[0].2 - 1.5).abs() < 1e-9, "gap {}", across[0].2);
        // The step's hardest asked braking is the car's, at a stand under its jam distance,
        // asked by that leader across, and it moved nothing.
        let h = sim.hardest_asked().expect("the car braked");
        assert!(h.vehicle == id && h.by == Asked::Across && h.v == 0.0 && (h.measure - 1.5).abs() < 1e-9, "{h:?}");
        assert!(h.asked > 0.0 && sim.vehicle(id).unwrap().v == 0.0, "{h:?}");
        let log = sim.log();
        assert!(log.max_braking == h.asked && log.max_braking_applied == 0.0, "{log:?}");
    }

    #[test]
    fn a_vehicle_standing_at_a_red_on_another_lane_in_does_not_hide_one_arriving() {
        // As above, with the third car 4.5 m short, and a side road into the outer exit lane
        // whose car stands at its red line, nearer the junction than the third. The change
        // would still put the second car in front of the third: refused.
        let mut g = LaneGraph::new();
        let (a, b, c, d) =
            (g.add_junction([0.0, 0.0]), g.add_junction([400.0, 0.0]), g.add_junction([700.0, 0.0]), g.add_junction([400.0, -200.0]));
        let (approach, exit, side) = (g.add_link(a, b, 400.0, 2), g.add_link(b, c, 300.0, 2), g.add_link(d, b, 200.0, 1));
        let (ins, outs, side) = (g.link(approach).lanes.clone(), g.link(exit).lanes.clone(), g.link(side).lanes[0]);
        for (&i, &o) in ins.iter().zip(&outs) {
            g.connect(i, o);
        }
        g.connect(side, outs[1]);
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        sim.add_stop_line(StopLine { lane: side, cycle: 60.0, offset: 0.0, green_start: 30.0, green_end: 60.0, amber: 0.0, hold: None });
        sim.place(outs[0], 12.0, 0.0, Route::Path(vec![outs[0]]));
        sim.place(outs[0], 1.0, 0.0, Route::Path(vec![outs[0]]));
        sim.place(ins[1], 400.0 - 4.5, 15.0, Route::Path(vec![ins[1], outs[1]]));
        sim.place(side, 200.0 - 4.2, 0.0, Route::Path(vec![side, outs[1]]));
        sim.set_lane_changes(mobil(0.0));
        sim.step();
        assert_eq!(sim.log().lane_changes, 0);
    }

    #[test]
    fn a_stop_line_window_may_wrap_past_the_end_of_its_cycle() {
        let l = StopLine { lane: LaneId(0), cycle: 60.0, offset: 10.0, green_start: 50.0, green_end: 20.0, amber: 4.0, hold: None };
        assert!(l.is_green(5.0)); // 55 s into the cycle
        assert!(l.is_green(25.0)); // 15 s
        assert!(l.is_amber(32.0)); // 22 s
        assert!(l.is_red(40.0)); // 30 s
        let l = StopLine { green_start: 10.0, green_end: 58.0, ..l };
        assert!(l.is_amber(9.0)); // 59 s
        assert!(l.is_amber(11.0)); // 1 s
        assert!(l.is_red(13.0)); // 3 s
    }

    #[test]
    fn a_hold_splits_a_stop_line_s_green_with_an_amber_and_a_red() {
        let l =
            StopLine { lane: LaneId(0), cycle: 90.0, offset: 0.0, green_start: 0.0, green_end: 39.0, amber: 5.0, hold: Some((8.0, 14.0)) };
        assert!(l.is_green(7.5));
        assert!(l.is_amber(8.5));
        assert!(l.is_red(13.5));
        assert!(l.is_green(14.5));
        assert!(l.is_amber(40.0));
        assert_eq!(l.until_green(10.0), 4.0);
        assert_eq!(l.until_green(50.0), 40.0);
        assert_eq!(l.green_before(20.0), (14.0, 25.0));
        assert_eq!(l.green_before(10.0), (0.0, 8.0));
        assert_eq!(l.green_share(), 33.0 / 90.0);
        let open = StopLine { hold: None, ..l };
        assert_eq!(open.green_before(20.0), (0.0, 39.0));
        assert_eq!(open.until_green(50.0), 40.0);
    }

    #[test]
    fn an_amber_as_long_as_gazis_herman_and_maradudin_ask_leaves_no_one_crossing_on_red() {
        let stop = StopDecision { reaction: 1.0, deceleration: 3.07 };
        let p = lankershim();
        let amber = stop.dilemma_free_amber(p.v0, p.length);
        // δ + v/(2a) + L/v at v0, the fastest any vehicle drives.
        assert!((amber - (1.0 + 19.99 / 6.14 + 5.0 / 19.99)).abs() < 1e-9);
        let (mut sim, inl) = junction(60.0, 30.0, 2.5);
        sim.add_stop_line(StopLine { lane: inl, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 30.0, amber, hold: None });
        sim.run_until(900.0);
        let log = sim.log();
        assert!(log.crossings.iter().any(|c| c.on_amber), "no one went on amber");
        assert!(!log.crossings.iter().any(|c| c.on_red), "someone crossed on red");
    }

    /// Two single-lane streets crossing at b: one from the west, one from the south, each fed
    /// every `headway` seconds, the south `lag` seconds behind, with the point where their
    /// paths cross named.
    fn crossing_streets(headway: f64, lag: f64) -> (MicroSim, LaneId, LaneId) {
        crossing_streets_fed(headway, headway, lag)
    }

    /// As [`crossing_streets`], the west fed every `west` seconds and the south every `south`
    /// from `lag`; an infinite headway feeds none.
    fn crossing_streets_fed(west_headway: f64, south_headway: f64, lag: f64) -> (MicroSim, LaneId, LaneId) {
        let mut g = LaneGraph::new();
        let b = g.add_junction([400.0, 400.0]);
        let (w, e) = (g.add_junction([0.0, 400.0]), g.add_junction([700.0, 400.0]));
        let (s, n) = (g.add_junction([400.0, 0.0]), g.add_junction([400.0, 700.0]));
        let lane = |g: &mut LaneGraph, a, b, len| {
            let l = g.add_link(a, b, len, 1);
            g.link(l).lanes[0]
        };
        let (west, east) = (lane(&mut g, w, b, 400.0), lane(&mut g, b, e, 300.0));
        let (south, north) = (lane(&mut g, s, b, 400.0), lane(&mut g, b, n, 300.0));
        g.connect(west, east);
        g.connect(south, north);
        let mut sim = MicroSim::new(g, lankershim(), 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        let start = |h: f64, at: f64| if h.is_finite() { at } else { f64::INFINITY };
        sim.add_source(Source { lane: west, headway: west_headway, start: start(west_headway, 0.0), route: Route::Follow });
        sim.add_source(Source { lane: south, headway: south_headway, start: start(south_headway, lag), route: Route::Follow });
        sim.add_conflict(west, south);
        (sim, west, south)
    }

    #[test]
    fn crossing_streets_with_no_signal_run_into_each_other_at_their_conflict_point() {
        let (mut sim, _, _) = crossing_streets(2.0, 0.0);
        sim.run_until(300.0);
        let log = sim.log();
        assert!(!log.conflicts.is_empty());
        assert!(log.conflicts.iter().any(|c| c.pet == 0.0), "no vehicle met another on the point");
    }

    #[test]
    fn signals_with_an_all_red_hold_the_post_encroachment_time_above_it() {
        let (mut sim, west, south) = crossing_streets(4.0, 1.0);
        let stop = StopDecision { reaction: 1.0, deceleration: 3.07 };
        let amber = stop.dilemma_free_amber(lankershim().v0, lankershim().length).ceil();
        let all_red = 2.0;
        let green = 30.0 - amber - all_red;
        sim.add_stop_line(StopLine { lane: west, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: green, amber, hold: None });
        sim.add_stop_line(StopLine { lane: south, cycle: 60.0, offset: 30.0, green_start: 0.0, green_end: green, amber, hold: None });
        sim.run_until(900.0);
        let log = sim.log();
        // About one switch each way per cycle, so about 30 in 900 s.
        assert!(log.conflicts.len() >= 25, "{} conflicts", log.conflicts.len());
        let least = log.conflicts.iter().map(|c| c.pet).fold(f64::INFINITY, f64::min);
        assert!(least >= all_red, "least PET {least:.2} s against an all-red of {all_red} s");
        let (w, s) = (
            log.conflicts.iter().filter(|c| c.lanes == (south, west)).count(),
            log.conflicts.iter().filter(|c| c.lanes == (west, south)).count(),
        );
        assert!(w > 0 && s > 0, "{w} arrivals from the west after the south, {s} the other way");
    }

    /// Fambro, Messer and Andersen's headways with a left-turn lane, as traffic-design exports
    /// them; here only a test input.
    const FAMBRO: GapAcceptance = GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 };

    #[test]
    fn a_lane_that_gives_way_waits_out_gaps_shorter_than_the_critical_gap() {
        let (mut sim, west, south) = crossing_streets(3.0, 0.0);
        sim.set_yield(south, &[west], FAMBRO);
        sim.run_until(300.0);
        let north = sim.graph().successors(south)[0];
        assert_eq!(sim.log().link_metres[sim.graph().lane(north).link.0], 0.0, "a south vehicle took a gap of 3 s");
        let held =
            sim.vehicles().iter().filter(|v| v.lane == south).map(|v| sim.graph().lane_length(south) - v.s).fold(f64::INFINITY, f64::min);
        assert!(held < sim.idm().s0 + 0.5, "the first south vehicle stands {held:.1} m short of the point");
        // What it judges: the west's next vehicle comes sooner than the critical gap.
        let (gap, _) = sim.yield_margins(south, held, 0.0).unwrap();
        assert!(gap < FAMBRO.critical_gap, "a gap of {gap:.2} s in hand");
        assert!(sim.yield_margins(west, 10.0, 0.0).is_none());
    }

    #[test]
    fn with_give_way_at_b_safe_a_vehicle_too_near_to_stop_comfortably_still_gives_way() {
        let (mut sim, west, south) = crossing_streets(3.0, 0.0);
        sim.set_yield(south, &[west], FAMBRO);
        sim.set_lane_changes(mobil(0.2));
        sim.run_until(60.0);
        // At 15 m/s, 40 m short: past stopping by the decision, within stopping at b_safe.
        let (v, dist) = (15.0, 40.0);
        assert!(sim.stop.stopping_distance(v) > dist && v * v / (2.0 * mobil(0.2).b_safe) <= dist);
        assert!(!sim.gives_way(south, dist, v, None), "off, it goes whatever the gap");
        sim.set_give_way_at_b_safe(true);
        assert!(sim.gives_way(south, dist, v, None), "on, it gives way");
        assert!(!sim.gives_way(south, 20.0, v, None), "one that could not stop at b_safe still goes");
    }

    #[test]
    fn a_vehicle_giving_way_is_named_with_whether_walkers_would_hold_it_too() {
        let (mut sim, west, south) = crossing_streets(3.0, 0.0);
        sim.set_yield(south, &[west], FAMBRO);
        sim.run_until(300.0);
        let first = |sim: &MicroSim| sim.vehicles().iter().filter(|v| v.lane == south).max_by(|a, b| a.s.total_cmp(&b.s)).unwrap().id;
        assert_eq!(sim.giving_way(), [(first(&sim), false)]);
        sim.set_crossing_in_use(sim.graph().lane(south).link, true, true);
        sim.step();
        assert_eq!(sim.giving_way(), [(first(&sim), true)]);
        assert!(sim.held_for_walkers().is_empty(), "giving way is what holds it");
    }

    #[test]
    fn with_yield_on_amber_a_vehicle_giving_way_goes_early_in_the_amber() {
        // Walkers hold the south's head at its line through its green and clear as it ends.
        let went = |on: bool| {
            let (mut sim, west, south) = crossing_streets_fed(f64::INFINITY, 4.0, 0.0);
            sim.set_yield(south, &[west], FAMBRO);
            sim.set_yield_on_amber(on);
            sim.add_stop_line(StopLine {
                lane: south,
                cycle: 200.0,
                offset: 0.0,
                green_start: 0.0,
                green_end: 100.0,
                amber: 5.0,
                hold: None,
            });
            let link = sim.graph().lane(south).link;
            sim.set_crossing_in_use(link, true, true);
            sim.run_until(100.0);
            let north = sim.graph().lane(sim.graph().successors(south)[0]).link;
            assert_eq!(sim.log().link_metres[north.0], 0.0, "a south vehicle went past the walkers");
            sim.set_crossing_in_use(link, true, false);
            sim.run_until(105.0);
            sim.log().link_metres[north.0]
        };
        assert_eq!(went(false), 0.0, "off, the south's head went on the amber");
        assert!(went(true) > 0.0, "on, the south's head stopped for the amber");
    }

    #[test]
    fn with_yield_on_amber_stoppable_no_vehicle_giving_way_crosses_on_red() {
        // The south, giving way to an empty west, comes up to its line at speed through amber
        // after amber.
        let on_red = |stoppable: bool| {
            let (mut sim, west, south) = crossing_streets_fed(f64::INFINITY, 4.7, 0.0);
            sim.set_yield(south, &[west], FAMBRO);
            sim.set_yield_on_amber(true);
            sim.set_yield_on_amber_stoppable(stoppable);
            sim.add_stop_line(StopLine {
                lane: south,
                cycle: 60.0,
                offset: 0.0,
                green_start: 0.0,
                green_end: 30.0,
                amber: 5.0,
                hold: None,
            });
            sim.run_until(1200.0);
            let log = sim.log();
            let amber = log.crossings.iter().filter(|c| c.lane == south && c.on_amber && !c.on_red).count();
            (log.crossings.iter().filter(|c| c.lane == south && c.on_red).count(), amber)
        };
        let (red, _) = on_red(false);
        assert!(red > 0, "yield on amber alone sent none over on red");
        let (red, amber) = on_red(true);
        assert_eq!(red, 0, "stoppable, a vehicle crossed on red");
        assert!(amber > 0, "stoppable, none crossed on amber");
    }

    #[test]
    fn with_yield_on_amber_reach_a_vehicle_giving_way_crosses_on_amber_not_red() {
        // As above, the south comes up to its line through amber after amber, the west empty.
        let crossed = |reach: bool| {
            let (mut sim, west, south) = crossing_streets_fed(f64::INFINITY, 4.7, 0.0);
            sim.set_yield(south, &[west], FAMBRO);
            sim.set_yield_on_amber(true);
            sim.set_yield_on_amber_reach(reach);
            sim.add_stop_line(StopLine {
                lane: south,
                cycle: 60.0,
                offset: 0.0,
                green_start: 0.0,
                green_end: 30.0,
                amber: 5.0,
                hold: None,
            });
            sim.run_until(1200.0);
            let log = sim.log();
            let amber = log.crossings.iter().filter(|c| c.lane == south && c.on_amber && !c.on_red).count();
            (log.crossings.iter().filter(|c| c.lane == south && c.on_red).count(), amber)
        };
        let (red, _) = crossed(false);
        assert!(red > 0, "yield on amber alone sent none over on red");
        let (red, amber) = crossed(true);
        assert_eq!(red, 0, "with reach, a vehicle crossed on red");
        assert!(amber > 0, "with reach, none crossed on amber");
    }

    #[test]
    fn with_walker_holds_reckoned_a_lane_that_gives_way_goes_while_walkers_hold_the_stream() {
        // The south waits out the west's 3 s gaps; then walkers hold the west at its end.
        let went = |reckoned: bool| {
            let (mut sim, west, south) = crossing_streets(3.0, 0.0);
            sim.set_yield(south, &[west], FAMBRO);
            sim.set_walker_holds_reckoned(reckoned);
            sim.run_until(300.0);
            let north = sim.graph().lane(sim.graph().successors(south)[0]).link;
            assert_eq!(sim.log().link_metres[north.0], 0.0, "a south vehicle took a gap of 3 s");
            sim.set_crossing_in_use(sim.graph().lane(west).link, true, true);
            sim.run_until(360.0);
            sim.log().link_metres[north.0]
        };
        assert_eq!(went(false), 0.0, "off, the held west is counted as arriving");
        assert!(went(true) > 0.0, "on, no south vehicle went while walkers held the west");
    }

    #[test]
    fn a_lane_that_gives_way_takes_gaps_and_leaves_the_point_clear() {
        let (mut sim, west, south) = crossing_streets_fed(12.0, 4.0, 0.0);
        sim.set_yield(south, &[west], FAMBRO);
        sim.run_until(900.0);
        let log = sim.log();
        let north = sim.graph().successors(south)[0];
        assert!(log.link_metres[sim.graph().lane(north).link.0] > 0.0, "no south vehicle went");
        // The stream given way to never has to reach the point while a vehicle that went is
        // on it, nor soon after.
        let least = log.conflicts.iter().filter(|c| c.lanes == (south, west)).map(|c| c.pet).fold(f64::INFINITY, f64::min);
        assert!(least.is_finite() && least > 1.0, "least PET of the west behind the south {least:.2} s");
    }

    #[test]
    fn a_lane_that_gives_way_does_not_start_across_a_queue_whose_green_is_due() {
        // The west queues at red while the south, with no line, gives way to it; when the west
        // turns green the south's last vehicle has long cleared the point.
        let (mut sim, west, south) = crossing_streets_fed(2.0, 3.0, 0.0);
        sim.add_stop_line(StopLine { lane: west, cycle: 60.0, offset: 0.0, green_start: 30.0, green_end: 55.0, amber: 5.0, hold: None });
        sim.set_yield(south, &[west], FAMBRO);
        sim.run_until(900.0);
        let log = sim.log();
        let behind: Vec<f64> = log.conflicts.iter().filter(|c| c.lanes == (south, west)).map(|c| c.pet).collect();
        assert!(behind.len() >= 10, "{} times the west came after the south", behind.len());
        let least = behind.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(least > 1.0, "least PET of the west behind the south {least:.2} s");
    }

    #[test]
    fn vehicles_going_through_one_gap_follow_at_the_turn_headway() {
        let run = |gives_way: bool| {
            let (mut sim, west, south) = crossing_streets_fed(f64::INFINITY, 1.0, 0.0);
            if gives_way {
                sim.set_yield(south, &[west], FAMBRO);
            }
            sim.run_until(300.0);
            let before = sim.log().exited;
            sim.run_until(900.0);
            (sim.log().exited - before) as f64 / 600.0
        };
        let (free, yielding) = (run(false), run(true));
        assert!(free > 1.0 / 2.5 + 0.02, "{free:.3} a second with no yield");
        // No more than one every turn headway; a little less, as each judges by the soonest
        // the one ahead could go.
        assert!(yielding <= 1.0 / 2.5 && yielding > 0.95 / 2.5, "{yielding:.3} a second giving way to an empty street");
    }
}
