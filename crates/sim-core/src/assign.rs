//! Macro assignment (docs/decisions.md §2): trips between links, routed over the network so
//! that no trip could arrive sooner by another route, at the costs the routes' own flows give.
//!
//! The network is a set of arcs, each a way through one link and out by one movement, or out of
//! the network. An arc costs its free-flow time slowed by the BPR volume-delay function at its
//! flow over its capacity. Routes are found by conjugate Frank–Wolfe: all trips on their cheapest
//! routes, then a step toward a mix of the cheapest routes at the new costs and the point the
//! last step headed for, conjugate to the last direction, as long a step as lowers Beckmann's
//! objective most, until the relative gap closes. Which assignment to run is the caller's; this
//! module knows nothing of where trips or the BPR values come from.
//!
//! An assignment can start from flows already found for the same trips on the same network, as
//! a warm start: if nothing it reads has changed, it is near equilibrium from the first step and
//! stops in few iterations or none.
//!
//! A meso movement that gives way has a capacity that depends on the flow it gives way to, and
//! may charge each vehicle crossing on it a wait that does too, so for a network with one the
//! assignment is run again at the capacities and waits the flows give, until they settle. Each
//! run is priced at, and starts from, the mean of the flows of the runs before it, by successive
//! averages: priced at the last run's flows alone, trips on routes of nearly the same cost can
//! swap between them at every run and never settle.
//!
//! A meso movement with a line may instead be charged the HCM 2000 control delay at its own
//! flow, its uniform term rising as its queue takes longer to clear and its incremental term as
//! its flow nears and passes its capacity, in place of BPR's slowing; see [`ControlDelay`].
//!
//! Some trips may be marked, as a class among the trips, to follow on the routes found: they
//! take every step the trips take, toward the same mix of the cheapest routes the trips are put
//! on and as long a step, so their flows are the share of the equilibrium's that Frank–Wolfe's own
//! routes give them, and the trips' flows are what they would be unmarked. The marked trips do
//! not price the arcs; the trips do.
//!
//! The result is a flow on each arc. Meso counts vehicles by movement, so what it takes from
//! an assignment is each link's turning shares, and routes belong to the trips that produced
//! them, not to the vehicles meso loads.

use crate::meso::{MesoSim, Movement};
use crate::micro::StopLine;
use crate::network::LinkId;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

/// The BPR volume-delay function in its travel-time form: t = t₀·(1 + a·(v/c)ᵇ).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bpr {
    pub a: f64,
    pub b: f64,
}

impl Bpr {
    /// Travel time at flow `v` over capacity `c`, from free-flow time `t0`.
    pub fn time(&self, t0: f64, v: f64, c: f64) -> f64 {
        t0 * (1.0 + self.a * (v / c).powf(self.b))
    }

    /// The time integrated over flow from 0 to `v`: one arc's part of Beckmann's objective.
    fn integral(&self, t0: f64, v: f64, c: f64) -> f64 {
        t0 * (v + self.a * c / (self.b + 1.0) * (v / c).powf(self.b + 1.0))
    }
}

/// The HCM 2000 control delay at a signalized lane group with random arrivals and no queue at
/// the start of the period, d = d1·PF + d2, its progression factor PF 1: with X the flow over
/// the capacity and g/C the share of the cycle the line is open,
/// d1 = 0.5·C·(1 − g/C)²/(1 − min(1, X)·g/C) and
/// d2 = 900·T·[(X − 1) + √((X − 1)² + 8·k·I·X/(c·T))], T in hours and c vehicles an hour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ControlDelay {
    /// k, the incremental delay factor.
    pub k: f64,
    /// I, the upstream filtering or metering adjustment.
    pub filtering: f64,
    /// T, the analysis period, s.
    pub period: f64,
}

impl ControlDelay {
    /// Seconds a vehicle is delayed at flow `v` on a line open `open` of its cycle with capacity
    /// `c`, vehicles a second, whose uniform term at no flow is `red`. For one closed stretch of
    /// the cycle, `red` is 0.5·C·(1 − g/C)², so d1 is `red` over 1 − min(1, X)·g/C; a line closed
    /// more than once a cycle is charged its own `red` (see [`red_wait`]) over the same, as each
    /// red's queue grows with the same arrivals and clears at the same saturation flow.
    pub fn delay(&self, red: f64, open: f64, v: f64, c: f64) -> f64 {
        let x = v / c;
        let uniform = red / (1.0 - x.min(1.0) * open);
        let incremental =
            self.period / 4.0 * ((x - 1.0) + ((x - 1.0).powi(2) + 8.0 * self.k * self.filtering * x / (c * self.period)).sqrt());
        uniform + incremental
    }
}

/// The HCM 2000 pedestrian adjustment for permitted turns at a signal, FHWA's conflict-zone
/// occupancy procedure, without bicycles: with pedestrians over the crosswalk a turn crosses at
/// v_pedg a second of their green, no more than its cap, the conflict zone is occupied
/// OCC_pedg = v_pedg·t_ped1 up to the break and OCC_0 + v_pedg·t_ped2 above it. An opposed left
/// turn whose opposing queue clears g_q into the pedestrians' green g_p meets
/// OCC_pedg·(1 − k_q·g_q/g_p), times e^(−t_s·v_o) at opposing flow v_o; a turn that is not opposed
/// meets OCC_pedg. With more receiving lanes than turning ones only k_rec of it is lost, and
/// f = 1 − (1 − A_pbT)·(1 − P_A) for a movement of turners only, P_A the share turning while
/// protected, no less than the floor for a left turn if opposed, for a right turn if not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PedestrianTurns {
    /// t_ped1 and t_ped2, s of green a pedestrian a second of green occupies below and above the
    /// break.
    pub occupancy_time_low: f64,
    pub occupancy_time_high: f64,
    /// OCC_0, the intercept above the break.
    pub occupancy_intercept_high: f64,
    /// v_pedg1, the break, and v_pedg_max, the cap, pedestrians a second of green.
    pub flow_break: f64,
    pub flow_cap: f64,
    /// k_q, the weight of the opposing queue's clearance.
    pub queue_weight: f64,
    /// k_rec, the share of the occupancy lost with more receiving lanes than turning ones.
    pub receiving_lane_factor: f64,
    /// t_s, s, the screening time of each opposing vehicle.
    pub screening_time: f64,
    /// f_Rpb_min and f_Lpb_min.
    pub floor_right: f64,
    pub floor_left: f64,
}

impl PedestrianTurns {
    /// OCC_pedg, at `v_pedg` pedestrians a second of their green, capped.
    pub fn occupancy(&self, v_pedg: f64) -> f64 {
        let v = v_pedg.min(self.flow_cap);
        if v <= self.flow_break {
            v * self.occupancy_time_low
        } else {
            self.occupancy_intercept_high + v * self.occupancy_time_high
        }
    }

    /// The factor on the saturation flow of a movement of turners across `cw` on the cycle
    /// `cycle`, of which `protected` turn while it is not walked, from `turning` lanes into
    /// `receiving`; if opposed, at opposing flow v_o a second whose queue clears g_q s into the
    /// walk, as `(v_o, g_q)`.
    pub fn factor(&self, cw: &Crosswalk, cycle: f64, protected: f64, turning: usize, receiving: usize, opposed: Option<(f64, f64)>) -> f64 {
        let walked = cw.walked;
        let occ = self.occupancy(cw.pedestrians * cycle / walked);
        let occ_r = match opposed {
            Some((_, g_q)) if g_q >= walked => return 1.0,
            Some((v_o, g_q)) => occ * (1.0 - self.queue_weight * g_q / walked) * (-self.screening_time * v_o).exp(),
            None => occ,
        };
        let lost = if receiving > turning { self.receiving_lane_factor * occ_r } else { occ_r };
        let floor = if opposed.is_some() { self.floor_left } else { self.floor_right };
        (1.0 - lost * (1.0 - protected)).max(floor)
    }
}

/// Pedestrians over a crosswalk an assignment prices the turns across: walkers a second over
/// the cycle, both ways, and when in its line's cycle their green starts and how long it runs, s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crosswalk {
    pub pedestrians: f64,
    pub start: f64,
    pub walked: f64,
}

/// What an arc with a line is charged for it under a [`ControlDelay`]: its uniform term at no
/// flow and the share of its cycle it is open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Signal {
    pub red: f64,
    pub open: f64,
    pub delay: ControlDelay,
}

/// A way through `link` and on into `to`, or out of the network where `to` is none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc {
    pub link: LinkId,
    pub to: Option<LinkId>,
    /// Seconds to cross the link with the road to itself.
    pub free_time: f64,
    /// Vehicles a second.
    pub capacity: f64,
    /// Seconds added to every crossing whatever the arc's own flow, which BPR does not slow: a
    /// driver's wait, giving way with no one ahead of it, for a gap in what it gives way to.
    pub wait: f64,
    /// The control delay charged at its line in place of BPR's slowing, or none.
    pub signal: Option<Signal>,
}

impl Arc {
    /// Seconds to cross at flow `v`: the free-flow time slowed by `bpr`, or with its line's
    /// control delay, and the wait.
    pub fn time(&self, bpr: Bpr, v: f64) -> f64 {
        match self.signal {
            Some(s) => self.free_time + s.delay.delay(s.red, s.open, v, self.capacity) + self.wait,
            None => bpr.time(self.free_time, v, self.capacity) + self.wait,
        }
    }

    /// The time integrated over flow from 0 to `v`: the arc's part of Beckmann's objective. The
    /// control delay's is taken by Simpson's rule over 64 strips.
    fn integral(&self, bpr: Bpr, v: f64) -> f64 {
        match self.signal {
            Some(_) => {
                const N: usize = 64;
                let h = v / N as f64;
                let f = |k: usize| self.time(bpr, k as f64 * h);
                h / 3.0 * (f(0) + f(N) + (1..N).map(|k| if k % 2 == 1 { 4.0 } else { 2.0 } * f(k)).sum::<f64>())
            }
            None => bpr.integral(self.free_time, v, self.capacity) + self.wait * v,
        }
    }
}

/// Trips entering the network on `origin` and leaving it from `destination`, vehicles a second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trips {
    pub origin: LinkId,
    pub destination: LinkId,
    pub rate: f64,
}

/// When to stop: once the relative gap is below `relative_gap`, or after `max_iterations`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Convergence {
    pub max_iterations: usize,
    pub relative_gap: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assignment {
    /// Vehicles a second on each arc, in the order of the arcs assigned.
    pub flows: Vec<f64>,
    /// Vehicles a second of the marked trips on each arc, in the same order, or none if no
    /// trips were marked: see [`assign_meso_marked`].
    pub marked: Vec<f64>,
    /// How much cheaper all trips would be on the cheapest routes at the final costs, as a
    /// share of what they cost on the routes assigned. Zero at equilibrium.
    pub relative_gap: f64,
    pub iterations: usize,
}

impl Assignment {
    /// The share of the flow through `link` bound for each link out of it, or none if no
    /// flow passes through it or it leaves the network.
    pub fn turns(&self, arcs: &[Arc], link: LinkId) -> Option<Vec<(LinkId, f64)>> {
        let out: Vec<(LinkId, f64)> =
            arcs.iter().zip(&self.flows).filter(|(a, _)| a.link == link).filter_map(|(a, &f)| a.to.map(|to| (to, f))).collect();
        let total: f64 = out.iter().map(|o| o.1).sum();
        (total > 0.0).then(|| out.into_iter().map(|(to, f)| (to, f / total)).collect())
    }

    /// The share of the flow through each link with a way on that leaves the network there, by
    /// its arc out, for every such link, in the order of the links, and zero where no flow passes
    /// through it: what [`MesoSim::set_sink`] takes.
    pub fn sinks(&self, arcs: &[Arc], links: usize) -> Vec<(LinkId, f64)> {
        let (mut total, mut out, mut on, mut off) = (vec![0.0; links], vec![0.0; links], vec![false; links], vec![false; links]);
        for (a, &f) in arcs.iter().zip(&self.flows) {
            total[a.link.0] += f;
            match a.to {
                Some(_) => on[a.link.0] = true,
                None => (off[a.link.0], out[a.link.0]) = (true, out[a.link.0] + f),
            }
        }
        (0..links).filter(|&l| on[l] && off[l]).map(|l| (LinkId(l), if total[l] > 0.0 { out[l] / total[l] } else { 0.0 })).collect()
    }

    /// [`turns`](Self::turns) for every link of a network of `links` links that has them, in
    /// the order of the links, found in one pass over `arcs` rather than one for each link.
    pub fn all_turns(&self, arcs: &[Arc], links: usize) -> Vec<(LinkId, Vec<(LinkId, f64)>)> {
        let mut out: Vec<Vec<(LinkId, f64)>> = vec![Vec::new(); links];
        for (a, &f) in arcs.iter().zip(&self.flows) {
            if let Some(to) = a.to {
                out[a.link.0].push((to, f));
            }
        }
        out.into_iter()
            .enumerate()
            .filter_map(|(l, out)| {
                let total: f64 = out.iter().map(|o| o.1).sum();
                (total > 0.0).then(|| (LinkId(l), out.into_iter().map(|(to, f)| (to, f / total)).collect()))
            })
            .collect()
    }
}

/// The arcs of `meso`'s network: one for each movement out of each link, with the capacity of
/// its lanes on the curve of the link it leaves (see [`MesoSim::link_flow_density`]) for the
/// share of the cycle its line is open (see [`MesoSim::open_share`]), and one out of the network
/// for each link with no movement out and each sink (see [`MesoSim::add_sink`]); none into a
/// closed link (see [`MesoSim::set_closed`]).
/// Free-flow time is the link's length at its curve's free speed, and an arc waits the mean of a
/// lone driver's wait at its line's red; see [`red_wait`]. If meso names a control delay (see
/// [`MesoSim::set_control_delay`]), an arc with a line is charged it instead of BPR's slowing
/// and that wait. A movement that gives way is priced as giving way to no flow; see [`arcs_at`].
pub fn arcs(meso: &MesoSim) -> Vec<Arc> {
    arcs_at(meso, &[])
}

/// As [`arcs`], with `flows` on those arcs, in their order, or none. While a movement that
/// gives way is open and any movement it gives way to is too, each of its lanes carries no
/// more than Drew's capacity (see [`GapAcceptance::capacity`](crate::yielding::GapAcceptance::capacity))
/// at the flow on the arcs it gives way to, and never more than the curve's capacity. If meso
/// charges a vehicle giving way the wait for its gap (see [`MesoSim::set_giving_way_delay`]),
/// so does its arc: [Adams' delay](crate::yielding::GapAcceptance::adams_delay) at that flow,
/// over the share of the time the movement is open that a movement it gives way to is too, on
/// top of its wait at red.
/// BPR's slowing is the delay of the arc's own flow against its capacity, and the wait a lone
/// driver's, so the two add.
/// If meso names a pedestrian adjustment (see [`MesoSim::set_pedestrian_turns`]), each movement
/// with a line into a link with a crosswalk over its start (see [`MesoSim::set_crosswalk`]) that
/// is open while the crosswalk is walked has its capacity scaled by [`PedestrianTurns::factor`],
/// as a movement of turners only, protected while open and not walked, from its lanes into the
/// link's, and, if it gives way, opposed by the flow on the arcs it gives way to with their queue
/// cleared as the walk starts.
pub fn arcs_at(meso: &MesoSim, flows: &[f64]) -> Vec<Arc> {
    let g = meso.graph();
    let mut arcs = Vec::new();
    // The arc of each movement, by the links it is from and to.
    let mut index = HashMap::new();
    for l in 0..g.link_count() {
        let link = LinkId(l);
        let fd = meso.link_flow_density(link);
        let free_time = g.link(link).length / fd.free_speed();
        let movements = meso.movements(link);
        if movements.is_empty() || meso.sink(link).is_some() {
            arcs.push(Arc {
                link,
                to: None,
                free_time,
                capacity: g.link(link).lanes.len() as f64 * fd.capacity(),
                wait: 0.0,
                signal: None,
            });
        }
        for m in movements.iter().filter(|m| !meso.closed(m.to)) {
            let open = meso.open_share(m);
            assert!(open > 0.0, "the movement from link {l} to link {} is never open", m.to.0);
            index.entry((link, m.to)).or_insert(arcs.len());
            let red = red_wait(meso, m);
            let (wait, signal) = match meso.control_delay() {
                Some(delay) if m.signal.is_some() => (0.0, Some(Signal { red, open, delay })),
                _ => (red, None),
            };
            arcs.push(Arc { link, to: Some(m.to), free_time, capacity: m.lanes as f64 * fd.capacity() * open, wait, signal });
        }
    }
    for arc in &mut arcs {
        let Some(to) = arc.to else {
            continue;
        };
        let m = meso.movements(arc.link).iter().find(|m| m.to == to).unwrap();
        let Some(y) = &m.yields else {
            continue;
        };
        let opposing: Vec<&Movement> = y.to.iter().map(|&(l, o)| meso.movements(l).iter().find(|m| m.to == o).unwrap()).collect();
        let (alone, beside) = shares(meso, m, &opposing);
        let fd = meso.link_flow_density(arc.link);
        let q: f64 = y.to.iter().map(|o| index.get(o).map_or(0.0, |&i| flows.get(i).copied().unwrap_or(0.0))).sum();
        arc.capacity = m.lanes as f64 * (fd.capacity() * alone + y.gap.capacity(q).min(fd.capacity()) * beside);
        if meso.giving_way_delay() && beside > 0.0 {
            arc.wait += y.gap.adams_delay(q) * beside / (alone + beside);
        }
    }
    if let Some(p) = meso.pedestrian_turns() {
        for arc in &mut arcs {
            let Some(to) = arc.to else {
                continue;
            };
            let m = meso.movements(arc.link).iter().find(|m| m.to == to).unwrap();
            let (Some(s), Some(cw)) = (m.signal, meso.crosswalk(to)) else {
                continue;
            };
            let (open, walked) = walked_share(meso, &s, &cw);
            if walked == 0.0 {
                continue;
            }
            // An opposed turn's opposing queue is taken to have cleared as the walk starts.
            let opposed = m
                .yields
                .as_ref()
                .map(|y| (y.to.iter().map(|o| index.get(o).map_or(0.0, |&i| flows.get(i).copied().unwrap_or(0.0))).sum::<f64>(), 0.0));
            let receiving = g.link(to).lanes.len();
            arc.capacity *= p.factor(&cw, s.cycle, 1.0 - walked / open, m.lanes, receiving, opposed);
        }
    }
    arcs
}

/// The shares of the cycle a movement on `s` is open, as in [`MesoSim::open_share`], and open
/// while `cw` is walked; sampled at a thousand points of the cycle.
fn walked_share(meso: &MesoSim, s: &StopLine, cw: &Crosswalk) -> (f64, f64) {
    let used = meso.amber_used(s, meso.capacity_speed(meso.graph().lane(s.lane).link));
    let (mut open, mut walked) = (0.0, 0.0);
    const N: usize = 1000;
    for k in 0..N {
        let t = (k as f64 + 0.5) * s.cycle / N as f64;
        if s.is_green(t) || (s.is_amber(t) && s.since_green_end(t) < used) {
            open += 1.0;
            if (t - cw.start).rem_euclid(s.cycle) < cw.walked {
                walked += 1.0;
            }
        }
    }
    (open / N as f64, walked / N as f64)
}

/// The mean seconds a driver arriving at a moment of `m`'s cycle drawn at random, with no one
/// queued ahead of it, waits for its line to open: over each stretch of r seconds the line is
/// closed, r²/2 over the cycle; none if it has no line. Open is green and the amber meso lets
/// vehicles arriving at the curve's speed at capacity use, as [`arcs_at`] reckons it when a
/// movement gives way; sampled at a thousand points of the cycle. Webster's uniform delay at no
/// flow.
pub fn red_wait(meso: &MesoSim, m: &Movement) -> f64 {
    let Some(s) = m.signal else {
        return 0.0;
    };
    let used = meso.amber_used(&s, meso.capacity_speed(meso.graph().lane(s.lane).link));
    const N: usize = 1000;
    let dt = s.cycle / N as f64;
    let open = |k: usize| {
        let t = (k as f64 + 0.5) * dt;
        s.is_green(t) || (s.is_amber(t) && s.since_green_end(t) < used)
    };
    let Some(first) = (0..N).find(|&k| open(k)) else {
        return f64::INFINITY;
    };
    let (mut sum, mut run) = (0.0, 0usize);
    for k in (first + 1..=first + N).map(|k| k % N) {
        if open(k) {
            sum += (run as f64 * dt).powi(2) / 2.0;
            run = 0;
        } else {
            run += 1;
        }
    }
    sum / s.cycle
}

/// The shares of the cycle `m` is open, as in [`MesoSim::open_share`], while every movement in
/// `opposing` is red, and while any is not; sampled at a thousand points of the cycle.
fn shares(meso: &MesoSim, m: &Movement, opposing: &[&Movement]) -> (f64, f64) {
    let lines: Vec<StopLine> = m.signal.iter().chain(opposing.iter().filter_map(|o| o.signal.as_ref())).copied().collect();
    let Some(cycle) = lines.first().map(|l| l.cycle) else {
        return (0.0, 1.0);
    };
    assert!(lines.iter().all(|l| l.cycle == cycle), "a movement and those it gives way to share a cycle");
    let used = m.signal.map_or(0.0, |s| meso.amber_used(&s, meso.capacity_speed(meso.graph().lane(s.lane).link)));
    let (mut alone, mut beside) = (0.0, 0.0);
    const N: usize = 1000;
    for k in 0..N {
        let t = (k as f64 + 0.5) * cycle / N as f64;
        let open = m.signal.is_none_or(|s| s.is_green(t) || (s.is_amber(t) && s.since_green_end(t) < used));
        if !open {
            continue;
        }
        if opposing.iter().any(|o| o.signal.is_none_or(|s| !s.is_red(t))) {
            beside += 1.0;
        } else {
            alone += 1.0;
        }
    }
    (alone / N as f64, beside / N as f64)
}

/// Routes `trips` on `meso`'s arcs to user equilibrium under `bpr`, again at the capacities
/// and waits [`arcs_at`] gives the flows each time, until no arc's capacity moves by more than
/// 1%, nor its wait by more than 1% of its free-flow time and wait, or
/// `rounds` more times. The first assignment starts from nothing and each after it from the
/// mean of the flows of those before it, at which it is priced. The arcs of the last
/// assignment, and the assignment; the iterations are those of the last.
pub fn assign_meso(meso: &MesoSim, trips: &[Trips], bpr: Bpr, until: Convergence, rounds: usize) -> (Vec<Arc>, Assignment) {
    assign_meso_marked(meso, trips, &[], bpr, until, rounds, None)
}

/// As [`assign_meso`], starting from `flows` on meso's arcs, in their order: an assignment of
/// the same `trips` on the same network. The arcs are priced at those flows from the start.
pub fn assign_meso_from(
    meso: &MesoSim,
    trips: &[Trips],
    bpr: Bpr,
    until: Convergence,
    rounds: usize,
    flows: &[f64],
) -> (Vec<Arc>, Assignment) {
    assign_meso_marked(meso, trips, &[], bpr, until, rounds, Some((flows, &[])))
}

/// As [`assign_meso`], following `marked` on the trips' routes (see the module's account): each
/// marked trip should be some part of a trip between the same links, and the marked flows are
/// the [`Assignment`]'s `marked`. Starts from `from`'s flows on meso's arcs, in their order, if
/// given, as [`assign_meso_from`] does, and from its marked flows if there is one for each arc,
/// else from the marked trips all on their cheapest routes at the costs the flows give.
pub fn assign_meso_marked(
    meso: &MesoSim,
    trips: &[Trips],
    marked: &[Trips],
    bpr: Bpr,
    until: Convergence,
    rounds: usize,
    from: Option<(&[f64], &[f64])>,
) -> (Vec<Arc>, Assignment) {
    let links = meso.graph().link_count();
    let (arcs, a) = match from {
        Some((flows, m)) => {
            let arcs = arcs_at(meso, flows);
            let a = descend_from(links, &arcs, trips, marked, bpr, until, flows, m);
            (arcs, a)
        }
        None => {
            let arcs = arcs(meso);
            let cost: Vec<f64> = arcs.iter().map(|a| a.time(bpr, 0.0)).collect();
            let (x, xm) = all_or_nothing(links, &arcs, trips, marked, &cost);
            let a = descend(links, &arcs, trips, marked, bpr, until, x, xm);
            (arcs, a)
        }
    };
    settle(meso, trips, marked, bpr, until, rounds, arcs, a)
}

/// Runs `a`, found on `arcs`, again at the capacities and waits the mean of the rounds' flows
/// gives, each round from that mean, until no arc's capacity moves by more than 1%, nor its wait
/// by more than 1% of its free-flow time and wait, or `rounds` more times. The first round's
/// mean is `a`'s flows, so an assignment that has settled stops at once.
#[allow(clippy::too_many_arguments)]
fn settle(
    meso: &MesoSim,
    trips: &[Trips],
    marked: &[Trips],
    bpr: Bpr,
    until: Convergence,
    rounds: usize,
    mut arcs: Vec<Arc>,
    mut a: Assignment,
) -> (Vec<Arc>, Assignment) {
    let links = meso.graph().link_count();
    let (mut mean, mut mean_marked) = (a.flows.clone(), a.marked.clone());
    for k in 1..=rounds {
        let next = arcs_at(meso, &mean);
        let settled = |n: &Arc, o: &Arc| {
            (n.capacity - o.capacity).abs() <= 0.01 * o.capacity && (n.wait - o.wait).abs() <= 0.01 * (o.free_time + o.wait)
        };
        if next.iter().zip(&arcs).all(|(n, o)| settled(n, o)) {
            break;
        }
        arcs = next;
        a = descend_from(links, &arcs, trips, marked, bpr, until, &mean, &mean_marked);
        let w = 1.0 / (k + 1) as f64;
        mean.iter_mut().zip(&a.flows).for_each(|(m, f)| *m += w * (f - *m));
        mean_marked.iter_mut().zip(&a.marked).for_each(|(m, f)| *m += w * (f - *m));
    }
    (arcs, a)
}

/// Routes `trips` over `arcs` on a network of `links` links to user equilibrium under `bpr`.
/// Panics if a destination has no arc out of the network or cannot be reached.
pub fn assign(links: usize, arcs: &[Arc], trips: &[Trips], bpr: Bpr, until: Convergence) -> Assignment {
    let cost: Vec<f64> = arcs.iter().map(|a| a.time(bpr, 0.0)).collect();
    let (x, _) = all_or_nothing(links, arcs, trips, &[], &cost);
    descend(links, arcs, trips, &[], bpr, until, x, Vec::new())
}

/// As [`assign`], starting from `flows` on `arcs`, which must carry `trips`: an assignment of
/// them, as a warm start. Panics if there is not one flow for each arc.
pub fn assign_from(links: usize, arcs: &[Arc], trips: &[Trips], bpr: Bpr, until: Convergence, flows: &[f64]) -> Assignment {
    descend_from(links, arcs, trips, &[], bpr, until, flows, &[])
}

/// Frank–Wolfe from `flows`, and `marked`'s from `marked_flows` if there is one for each arc,
/// else from the marked trips all on their cheapest routes at the costs `flows` give.
#[allow(clippy::too_many_arguments)]
fn descend_from(
    links: usize,
    arcs: &[Arc],
    trips: &[Trips],
    marked: &[Trips],
    bpr: Bpr,
    until: Convergence,
    flows: &[f64],
    marked_flows: &[f64],
) -> Assignment {
    assert_eq!(flows.len(), arcs.len(), "a warm start needs one flow for each arc");
    let xm = if marked.is_empty() {
        Vec::new()
    } else if marked_flows.len() == arcs.len() {
        marked_flows.to_vec()
    } else {
        let cost: Vec<f64> = arcs.iter().zip(flows).map(|(a, &v)| a.time(bpr, v)).collect();
        all_or_nothing(links, arcs, &[], marked, &cost).1
    };
    descend(links, arcs, trips, marked, bpr, until, flows.to_vec(), xm)
}

/// Conjugate Frank–Wolfe (Mitradjieva and Lindberg) from `x`, `marked` following from `xm`: each
/// step heads for a mix of the point the last one headed for and the trips all on their cheapest
/// routes, conjugate to the last direction at the slopes of the arcs' times, so the descent does
/// not zigzag as plain Frank–Wolfe's does near equilibrium. The point stays a mix of cheapest
/// routes, so the trips are always routed, and the gap is measured against those routes alone.
#[allow(clippy::too_many_arguments)]
fn descend(
    links: usize,
    arcs: &[Arc],
    trips: &[Trips],
    marked: &[Trips],
    bpr: Bpr,
    until: Convergence,
    mut x: Vec<f64>,
    mut xm: Vec<f64>,
) -> Assignment {
    for a in arcs {
        assert!(a.capacity > 0.0 && a.free_time > 0.0, "link {} has an arc without capacity or length", a.link.0);
    }
    let cost = |x: &[f64]| -> Vec<f64> { arcs.iter().zip(x).map(|(a, &v)| a.time(bpr, v)).collect() };
    let mut relative_gap = f64::INFINITY;
    let mut iterations = 0;
    // The point each step heads for, and the marked trips' flows there.
    let (mut s, mut sm): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    while iterations < until.max_iterations {
        let c = cost(&x);
        let (y, ym) = all_or_nothing(links, arcs, trips, marked, &c);
        let now: f64 = x.iter().zip(&c).map(|(v, t)| v * t).sum();
        let best: f64 = y.iter().zip(&c).map(|(v, t)| v * t).sum();
        relative_gap = if now > 0.0 { (now - best) / now } else { 0.0 };
        if relative_gap < until.relative_gap {
            break;
        }
        if s.is_empty() {
            (s, sm) = (y, ym);
        } else {
            let alpha = conjugate(arcs, bpr, &x, &s, &y);
            s.iter_mut().zip(&y).for_each(|(v, &w)| *v = alpha * *v + (1.0 - alpha) * w);
            sm.iter_mut().zip(&ym).for_each(|(v, &w)| *v = alpha * *v + (1.0 - alpha) * w);
        }
        let lambda = line_search(arcs, bpr, &x, &s);
        for (v, w) in x.iter_mut().zip(&s) {
            *v += lambda * (w - *v);
        }
        for (v, w) in xm.iter_mut().zip(&sm) {
            *v += lambda * (w - *v);
        }
        iterations += 1;
    }
    Assignment { flows: x, marked: xm, relative_gap, iterations }
}

/// How much of `s`, the point the last step headed for from where `x` now is, the next keeps
/// against `y`, the cheapest routes at `x`'s costs: the share that makes the new direction
/// conjugate to the last at the slopes of the arcs' times at `x`, taken numerically so that any
/// arc's time serves, kept within 0 and 0.99 so that each step takes some of the cheapest routes.
fn conjugate(arcs: &[Arc], bpr: Bpr, x: &[f64], s: &[f64], y: &[f64]) -> f64 {
    let (mut n, mut d) = (0.0, 0.0);
    for (i, a) in arcs.iter().enumerate() {
        let (lo, hi) = ((x[i] - 1e-4 * a.capacity).max(0.0), x[i] + 1e-4 * a.capacity);
        let slope = (a.time(bpr, hi) - a.time(bpr, lo)) / (hi - lo);
        n += (s[i] - x[i]) * slope * (y[i] - x[i]);
        d += (s[i] - x[i]) * slope * (y[i] - s[i]);
    }
    if d == 0.0 {
        0.0
    } else {
        (n / d).clamp(0.0, 0.99)
    }
}

/// Beckmann's objective: the sum over arcs of each arc's time integrated over its flow.
pub fn objective(arcs: &[Arc], bpr: Bpr, flows: &[f64]) -> f64 {
    arcs.iter().zip(flows).map(|(a, &v)| a.integral(bpr, v)).sum()
}

/// The step from `x` toward `y` that lowers the objective most, by bisection on its slope.
fn line_search(arcs: &[Arc], bpr: Bpr, x: &[f64], y: &[f64]) -> f64 {
    let slope = |l: f64| -> f64 { arcs.iter().zip(x.iter().zip(y)).map(|(a, (&v, &w))| (w - v) * a.time(bpr, v + l * (w - v))).sum() };
    if slope(1.0) <= 0.0 {
        return 1.0;
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if slope(mid) > 0.0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    0.5 * (lo + hi)
}

#[derive(PartialEq)]
struct Reached(f64, usize);

impl Eq for Reached {}

impl Ord for Reached {
    /// Cheapest first, then lowest link, so that ties break the same way every run.
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
    }
}

impl PartialOrd for Reached {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Each link's arcs on to another, as (link, arc), in the order of the arcs: those of link `l`
/// are `on[first[l]..first[l + 1]]`; and each link's arc out of the network, if it has one.
struct Adjacency {
    first: Vec<usize>,
    on: Vec<(usize, usize)>,
    exit: Vec<Option<usize>>,
}

fn adjacency(links: usize, arcs: &[Arc]) -> Adjacency {
    let mut first = vec![0; links + 1];
    let mut exit: Vec<Option<usize>> = vec![None; links];
    for (i, a) in arcs.iter().enumerate() {
        match a.to {
            Some(_) => first[a.link.0 + 1] += 1,
            None => exit[a.link.0] = Some(i),
        }
    }
    for l in 0..links {
        first[l + 1] += first[l];
    }
    let mut on = vec![(0, 0); first[links]];
    let mut next = first.clone();
    for (i, a) in arcs.iter().enumerate() {
        if let Some(to) = a.to {
            on[next[a.link.0]] = (to.0, i);
            next[a.link.0] += 1;
        }
    }
    Adjacency { first, on, exit }
}

/// The first of `trips` whose destination has no arc out of the network or cannot be reached
/// from its origin over `arcs` on a network of `links` links, if any: a trip [`assign`] would
/// panic on.
pub fn unreachable(links: usize, arcs: &[Arc], trips: &[Trips]) -> Option<Trips> {
    let Adjacency { first, on, exit } = adjacency(links, arcs);
    let mut from: Option<(usize, Vec<bool>)> = None;
    trips.iter().copied().find(|t| {
        let (o, d) = (t.origin.0, t.destination.0);
        if from.as_ref().is_none_or(|(f, _)| *f != o) {
            let (mut seen, mut stack) = (vec![false; links], vec![o]);
            seen[o] = true;
            while let Some(l) = stack.pop() {
                for &(to, _) in &on[first[l]..first[l + 1]] {
                    if !seen[to] {
                        seen[to] = true;
                        stack.push(to);
                    }
                }
            }
            from = Some((o, seen));
        }
        exit[d].is_none() || !from.as_ref().is_some_and(|(_, seen)| seen[d])
    })
}

/// Each of `trips`' cheapest routes at arc costs `cost`, as the arcs it takes in order, the
/// last its arc out of the network: the routes all-or-nothing puts each trip on. Panics if a
/// destination has no arc out of the network or cannot be reached.
pub fn cheapest_routes(links: usize, arcs: &[Arc], trips: &[Trips], cost: &[f64]) -> Vec<Vec<usize>> {
    let Adjacency { first, on, exit } = adjacency(links, arcs);
    let (mut dist, mut heap, mut via) = (vec![f64::INFINITY; links], BinaryHeap::new(), vec![NONE; links]);
    // One tree an origin: a tree depends on its origin alone, so its trips are taken together.
    let mut order: Vec<usize> = (0..trips.len()).collect();
    order.sort_by_key(|&k| trips[k].origin);
    let mut routes = vec![Vec::new(); trips.len()];
    let mut grown = None;
    for k in order {
        let (o, d) = (trips[k].origin.0, trips[k].destination.0);
        if grown != Some(o) {
            tree(&on, &first, cost, o, &mut dist, &mut heap, &mut via);
            grown = Some(o);
        }
        let e = exit[d].unwrap_or_else(|| panic!("link {d} is a destination with no way out of the network"));
        assert!(d == o || via[d] != NONE, "link {d} cannot be reached from link {o}");
        let mut route = vec![e];
        let mut l = d;
        while via[l] != NONE {
            route.push(via[l]);
            l = arcs[via[l]].link.0;
        }
        route.reverse();
        routes[k] = route;
    }
    routes
}

/// Every trip on its cheapest route at arc costs `cost`, and every marked trip on the same
/// route as a trip between its links: the flows of each, or none of the marked if none are.
fn all_or_nothing(links: usize, arcs: &[Arc], trips: &[Trips], marked: &[Trips], cost: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let Adjacency { first, on, exit } = adjacency(links, arcs);
    // The trips, then the marked, by origin, lowest first, each origin's in the order given.
    let all: Vec<(&Trips, bool)> = trips.iter().map(|t| (t, false)).chain(marked.iter().map(|t| (t, true))).collect();
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by_key(|&t| all[t].0.origin);
    let origins: Vec<&[usize]> = order.chunk_by(|&a, &b| all[a].0.origin == all[b].0.origin).collect();
    let threads = if links < PARALLEL_LINKS { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get()) };
    let batch = threads * ORIGINS_A_THREAD;
    let mut vias: Vec<Vec<usize>> = vec![vec![NONE; links]; batch.min(origins.len())];
    // The link each arc is through, to walk a route back by.
    let back: Vec<usize> = arcs.iter().map(|a| a.link.0).collect();
    let (mut flows, mut marks) = (vec![0.0; arcs.len()], vec![0.0; if marked.is_empty() { 0 } else { arcs.len() }]);
    for these in origins.chunks(batch) {
        let from: Vec<usize> = these.iter().map(|o| all[o[0]].0.origin.0).collect();
        let run = from.len().div_ceil(threads);
        let (on, first) = (&on, &first);
        let trees = move |from: &[usize], vias: &mut [Vec<usize>]| {
            let (mut dist, mut heap) = (vec![f64::INFINITY; links], BinaryHeap::new());
            for (&origin, via) in from.iter().zip(vias) {
                tree(on, first, cost, origin, &mut dist, &mut heap, via);
            }
        };
        if threads <= 1 {
            trees(&from, &mut vias);
        } else {
            std::thread::scope(|scope| {
                for (from, vias) in from.chunks(run).zip(vias.chunks_mut(run)) {
                    scope.spawn(move || trees(from, vias));
                }
            });
        }
        for ((o, &origin), via) in these.iter().zip(&from).zip(&vias) {
            for &(t, is_marked) in o.iter().map(|&t| &all[t]) {
                let to = if is_marked { &mut marks } else { &mut flows };
                let d = t.destination.0;
                let e = exit[d].unwrap_or_else(|| panic!("link {d} is a destination with no way out of the network"));
                assert!(d == origin || via[d] != NONE, "link {d} cannot be reached from link {origin}");
                to[e] += t.rate;
                let mut l = d;
                while via[l] != NONE {
                    to[via[l]] += t.rate;
                    l = back[via[l]];
                }
            }
        }
    }
    (flows, marks)
}

/// Links at or above which all-or-nothing finds its origins' cheapest routes on the machine's
/// cores; below it the threads cost more than they save. Each origin's routes are found from
/// the costs alone and its trips' flows added in the order of the origins, so the flows are the
/// same either way.
const PARALLEL_LINKS: usize = 4096;

/// Origins whose routes each core finds before all-or-nothing adds their trips' flows: enough
/// that starting threads costs little against the routes, few enough that the routes found
/// and not yet added stay small.
const ORIGINS_A_THREAD: usize = 4;

/// No arc: the link is the origin, or not reached.
const NONE: usize = usize::MAX;

/// Finds in `via` the arc by which each link is entered most cheaply from `origin` at arc costs
/// `cost`, or [`NONE`], over the arcs on from each link `l`, `on[first[l]..first[l + 1]]`, as
/// (link, arc); `dist` and `heap` are its working room. Ties break toward the lowest link.
fn tree(
    on: &[(usize, usize)],
    first: &[usize],
    cost: &[f64],
    origin: usize,
    dist: &mut [f64],
    heap: &mut BinaryHeap<Reached>,
    via: &mut [usize],
) {
    dist.fill(f64::INFINITY);
    via.fill(NONE);
    dist[origin] = 0.0;
    heap.push(Reached(0.0, origin));
    while let Some(Reached(d, l)) = heap.pop() {
        if d > dist[l] {
            continue;
        }
        for &(n, i) in &on[first[l]..first[l + 1]] {
            if d + cost[i] < dist[n] {
                dist[n] = d + cost[i];
                via[n] = i;
                heap.push(Reached(dist[n], n));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BPR: Bpr = Bpr { a: 0.15, b: 4.0 };
    const UNTIL: Convergence = Convergence { max_iterations: 500, relative_gap: 1e-6 };

    fn arc(link: usize, to: Option<usize>, free_time: f64, capacity: f64) -> Arc {
        Arc { link: LinkId(link), to: to.map(LinkId), free_time, capacity, wait: 0.0, signal: None }
    }

    /// From link 0 to link 3 by link 1 or by link 2, whose arcs on to 3 take `t1` and `t2`
    /// seconds free and carry `c1` and `c2` vehicles a second.
    fn two_routes(t1: f64, c1: f64, t2: f64, c2: f64) -> Vec<Arc> {
        vec![
            arc(0, Some(1), 10.0, 10.0),
            arc(0, Some(2), 10.0, 10.0),
            arc(1, Some(3), t1, c1),
            arc(2, Some(3), t2, c2),
            arc(3, None, 10.0, 10.0),
        ]
    }

    fn trips(rate: f64) -> Vec<Trips> {
        vec![Trips { origin: LinkId(0), destination: LinkId(3), rate }]
    }

    #[test]
    fn the_bpr_time_at_capacity_is_its_free_time_and_a_more() {
        assert!((BPR.time(20.0, 0.5, 0.5) - 23.0).abs() < 1e-12);
        assert_eq!(BPR.time(20.0, 0.0, 0.5), 20.0);
    }

    #[test]
    fn two_equal_routes_share_the_trips_equally() {
        let arcs = two_routes(30.0, 0.5, 30.0, 0.5);
        let a = assign(4, &arcs, &trips(0.8), BPR, UNTIL);
        assert!((a.flows[2] - 0.4).abs() < 1e-3 && (a.flows[3] - 0.4).abs() < 1e-3, "{:?}", a.flows);
        assert!(a.relative_gap < 1e-6);
    }

    #[test]
    fn a_cheapest_route_is_the_arcs_all_or_nothing_loads() {
        let arcs = two_routes(30.0, 0.5, 60.0, 0.5);
        let cost: Vec<f64> = arcs.iter().map(|a| a.free_time).collect();
        let mut both = trips(0.05);
        both.push(Trips { origin: LinkId(3), destination: LinkId(3), rate: 0.01 });
        assert_eq!(cheapest_routes(4, &arcs, &both, &cost), vec![vec![0, 2, 4], vec![4]]);
        let costly: Vec<f64> = cost.iter().enumerate().map(|(i, &c)| if i == 2 { 100.0 } else { c }).collect();
        assert_eq!(cheapest_routes(4, &arcs, &trips(0.05), &costly), vec![vec![1, 3, 4]]);
        let (loaded, _) = all_or_nothing(4, &arcs, &trips(0.05), &[], &costly);
        assert_eq!(loaded.iter().map(|&f| f > 0.0).collect::<Vec<_>>(), [false, true, false, true, true]);
    }

    #[test]
    fn light_traffic_takes_only_the_quicker_route() {
        let arcs = two_routes(30.0, 0.5, 60.0, 0.5);
        let a = assign(4, &arcs, &trips(0.05), BPR, UNTIL);
        assert_eq!(a.flows[3], 0.0);
        assert!((a.flows[2] - 0.05).abs() < 1e-12);
    }

    #[test]
    fn heavy_traffic_spreads_until_the_routes_used_cost_the_same() {
        let arcs = two_routes(30.0, 0.5, 40.0, 0.5);
        let a = assign(4, &arcs, &trips(1.2), BPR, UNTIL);
        let (t1, t2) = (BPR.time(30.0, a.flows[2], 0.5), BPR.time(40.0, a.flows[3], 0.5));
        assert!(a.flows[3] > 0.1, "{:?}", a.flows);
        assert!((t1 - t2).abs() < 0.01 * t1, "{t1:.3} s against {t2:.3} s");
        assert!((a.flows[2] + a.flows[3] - 1.2).abs() < 1e-9);
        assert!((a.flows[4] - 1.2).abs() < 1e-12);
    }

    #[test]
    fn marked_trips_follow_the_trips_routes_and_leave_their_flows_as_they_were() {
        let arcs = two_routes(30.0, 0.5, 40.0, 0.5);
        let cost: Vec<f64> = arcs.iter().map(|a| a.free_time).collect();
        let marked = trips(0.3);
        let (x, xm) = all_or_nothing(4, &arcs, &trips(1.2), &marked, &cost);
        let a = descend(4, &arcs, &trips(1.2), &marked, BPR, UNTIL, x, xm);
        assert_eq!(a.flows, assign(4, &arcs, &trips(1.2), BPR, UNTIL).flows);
        assert!(a.flows[3] > 0.1, "{:?}", a.flows);
        for (m, f) in a.marked.iter().zip(&a.flows) {
            assert!((m - 0.25 * f).abs() < 1e-12, "{:?} of {:?}", a.marked, a.flows);
        }
        // A warm start without marked flows puts the marked on the cheapest routes at its costs.
        let warm = descend_from(4, &arcs, &trips(1.2), &marked, BPR, UNTIL, &a.flows, &[]);
        assert_eq!(warm.marked.len(), arcs.len());
        assert!(assign(4, &arcs, &trips(1.2), BPR, UNTIL).marked.is_empty());
    }

    #[test]
    fn equilibrium_lowers_the_objective_below_all_or_nothing() {
        let arcs = two_routes(30.0, 0.5, 40.0, 0.5);
        let cost: Vec<f64> = arcs.iter().map(|a| a.free_time).collect();
        let (aon, _) = all_or_nothing(4, &arcs, &trips(1.2), &[], &cost);
        let a = assign(4, &arcs, &trips(1.2), BPR, UNTIL);
        assert!(objective(&arcs, BPR, &a.flows) < objective(&arcs, BPR, &aon));
    }

    #[test]
    fn a_warm_start_from_equilibrium_stops_at_once_and_from_elsewhere_finds_it() {
        let arcs = two_routes(30.0, 0.5, 40.0, 0.5);
        let a = assign(4, &arcs, &trips(1.2), BPR, UNTIL);
        let again = assign_from(4, &arcs, &trips(1.2), BPR, UNTIL, &a.flows);
        assert_eq!(again.iterations, 0);
        assert_eq!(again.flows, a.flows);
        // All on the slower route: feasible, and far from equilibrium.
        let slow = assign_from(4, &arcs, &trips(1.2), BPR, UNTIL, &[0.0, 1.2, 0.0, 1.2, 1.2]);
        assert!(slow.relative_gap < 1e-6);
        assert!((slow.flows[2] - a.flows[2]).abs() < 1e-3, "{:?} against {:?}", slow.flows, a.flows);
    }

    #[test]
    fn turns_are_the_flows_out_of_a_link_as_shares() {
        let arcs = two_routes(30.0, 0.5, 30.0, 0.5);
        let a = assign(4, &arcs, &trips(0.8), BPR, UNTIL);
        let turns = a.turns(&arcs, LinkId(0)).unwrap();
        assert_eq!(turns.len(), 2);
        assert!(turns.iter().all(|t| (t.1 - 0.5).abs() < 1e-3), "{turns:?}");
        assert_eq!(a.turns(&arcs, LinkId(3)), None);
    }

    #[test]
    fn a_meso_movement_carries_its_lanes_capacity_for_its_green() {
        use crate::idm::IdmParams;
        use crate::meso::FlowDensity;
        use crate::micro::StopLine;
        use crate::network::LaneGraph;
        let p = IdmParams { v0: 20.0, t: 1.0, a: 1.0, b: 1.5, delta: 4.0, s0: 2.0, s1: 0.0, length: 5.0 };
        let mut g = LaneGraph::new();
        let j: Vec<_> = (0..3).map(|i| g.add_junction([i as f64 * 200.0, 0.0])).collect();
        let (a, b) = (g.add_link(j[0], j[1], 200.0, 2), g.add_link(j[1], j[2], 200.0, 2));
        for i in 0..2 {
            g.connect(g.link(a).lanes[i], g.link(b).lanes[i]);
        }
        let lanes = g.link(a).lanes.clone();
        let fd = FlowDensity::from_idm(&p);
        let mut meso = MesoSim::new(g, fd.clone(), 1.0);
        for lane in lanes {
            meso.add_stop_line(StopLine { lane, cycle: 90.0, offset: 0.0, green_start: 60.0, green_end: 0.0, amber: 3.0, hold: None });
        }
        let arcs = arcs(&meso);
        assert_eq!(arcs.len(), 2);
        assert_eq!((arcs[0].link, arcs[0].to), (a, Some(b)));
        assert!((arcs[0].capacity - 2.0 * fd.capacity() / 3.0).abs() < 1e-12);
        assert_eq!((arcs[1].link, arcs[1].to), (b, None));
        assert!((arcs[1].capacity - 2.0 * fd.capacity()).abs() < 1e-12);
        assert!((arcs[1].free_time - 10.0).abs() < 1e-12);
        // Closed for 60 s of each 90, with no stop decision to use the amber: a driver arriving
        // at random waits 60²/2 over 90 s, and one leaving the network does not wait. Sampled
        // at a thousand points, the red is within a thousandth of the cycle.
        assert!((arcs[0].wait - 20.0).abs() < 2e-3 * 20.0, "{}", arcs[0].wait);
        assert_eq!(arcs[1].wait, 0.0);
        // Under a control delay the line's arc carries the wait as its uniform term at no flow,
        // over its green's share, and the arc out of the network is still BPR's.
        meso.set_control_delay(Some(HCM));
        let controlled = super::arcs(&meso);
        let s = controlled[0].signal.expect("the arc with a line is charged the control delay");
        assert_eq!((controlled[0].wait, s.delay), (0.0, HCM));
        assert!((s.red - arcs[0].wait).abs() < 1e-12 && (s.open - 1.0 / 3.0).abs() < 2e-3, "{s:?}");
        assert_eq!(controlled[1], arcs[1]);
        let c = controlled[0].capacity;
        assert!((controlled[0].time(BPR, 0.0) - 10.0 - s.red).abs() < 1e-9);
        assert!(controlled[0].time(BPR, 0.5 * c) > controlled[0].time(BPR, 0.0) + 1.0);
    }

    const HCM: ControlDelay = ControlDelay { k: 0.5, filtering: 1.0, period: 900.0 };

    #[test]
    fn the_control_delay_is_the_hcm_s_on_one_red_and_its_lone_driver_s_wait_at_no_flow() {
        // A 90 s cycle green for 30 s, carrying 1,800 vehicles an hour of green: c 600 an hour.
        let (cycle, g, c): (f64, f64, f64) = (90.0, 30.0, 600.0 / 3600.0);
        let red = 0.5 * cycle * (1.0 - g / cycle).powi(2);
        assert_eq!(HCM.delay(red, g / cycle, 0.0, c), red);
        for x in [0.3, 0.8, 1.0, 1.2] {
            let d1 = 0.5 * cycle * (1.0 - g / cycle).powi(2) / (1.0 - f64::min(1.0, x) * g / cycle);
            let (t, ch) = (0.25, 600.0);
            let d2 = 900.0 * t * ((x - 1.0) + ((x - 1.0).powi(2) + 8.0 * 0.5 * 1.0 * x / (ch * t)).sqrt());
            let d = HCM.delay(red, g / cycle, x * c, c);
            assert!((d - d1 - d2).abs() < 1e-9, "at X {x}: {d} against {}", d1 + d2);
        }
        // At X 1: d1 0.5·90·(2/3)²/(2/3) = 30 s, d2 225·√(8·0.5/150) ≈ 36.7 s.
        assert!((HCM.delay(red, g / cycle, c, c) - 30.0 - 225.0 * (4.0f64 / 150.0).sqrt()).abs() < 1e-9);
    }

    /// The HCM 2000 set, in seconds.
    const PEDESTRIANS: PedestrianTurns = PedestrianTurns {
        occupancy_time_low: 1.8,
        occupancy_time_high: 0.36,
        occupancy_intercept_high: 0.4,
        flow_break: 0.2778,
        flow_cap: 1.3889,
        queue_weight: 0.5,
        receiving_lane_factor: 0.6,
        screening_time: 5.0,
        floor_right: 0.03,
        floor_left: 0.1,
    };

    /// A crosswalk `pedestrians` a second cross, walked 45 s.
    fn half(pedestrians: f64) -> Crosswalk {
        Crosswalk { pedestrians, start: 0.0, walked: 45.0 }
    }

    #[test]
    fn the_pedestrian_adjustment_gives_the_procedure_s_worked_right_turns() {
        // A right-turn lane walked half its 90 s cycle: 200, 500 and 1,000 pedestrians an hour
        // keep 0.80, 0.50 and 0.40 of its saturation flow into one lane, 0.88, 0.70 and 0.64 into
        // two.
        for (v, one, two) in [(200.0, 0.80, 0.88), (500.0, 0.50, 0.70), (1000.0, 0.40, 0.64)] {
            let f = |receiving| PEDESTRIANS.factor(&half(v / 3600.0), 90.0, 0.0, 1, receiving, None);
            assert!((f(1) - one).abs() < 1e-9 && (f(2) - two).abs() < 1e-9, "at {v}: {} and {}", f(1), f(2));
        }
        // Protected half the time it loses half as much; past the cap it loses no more; the right
        // turn's floor holds only when it would lose nearly everything.
        assert!((PEDESTRIANS.factor(&half(500.0 / 3600.0), 90.0, 0.5, 1, 1, None) - 0.75).abs() < 1e-9);
        assert_eq!(PEDESTRIANS.occupancy(2.0), PEDESTRIANS.occupancy(1.3889));
        assert_eq!(PEDESTRIANS.factor(&half(1.0), 90.0, 0.0, 1, 1, None), 1.0 - (0.4 + 1.3889 * 0.36));
        // An opposed left turn: none lost once the opposing queue outlasts the walk, and less the
        // later it clears and the more opposing vehicles screen the zone.
        let opposed = |v_o, g_q| PEDESTRIANS.factor(&half(500.0 / 3600.0), 90.0, 0.0, 1, 1, Some((v_o, g_q)));
        assert_eq!(opposed(0.0, 45.0), 1.0);
        assert!((opposed(0.0, 0.0) - 0.5).abs() < 1e-9 && (opposed(0.0, 18.0) - (1.0 - 0.5 * 0.8)).abs() < 1e-9);
        assert!((opposed(0.2, 0.0) - (1.0 - 0.5 * (-1.0f64).exp())).abs() < 1e-9);
        let left = PedestrianTurns { occupancy_intercept_high: 0.95, ..PEDESTRIANS };
        assert_eq!(
            (left.factor(&half(1.0), 90.0, 0.0, 1, 1, Some((0.0, 0.0))), left.factor(&half(1.0), 90.0, 0.0, 1, 1, None)),
            (0.1, 0.03)
        );
    }

    #[test]
    fn under_a_control_delay_heavy_traffic_spreads_until_the_routes_cost_the_same() {
        let mut arcs = two_routes(30.0, 0.5, 40.0, 0.5);
        for a in &mut arcs[2..4] {
            a.signal = Some(Signal { red: 10.0, open: 0.5, delay: HCM });
        }
        let a = assign(4, &arcs, &trips(0.8), BPR, UNTIL);
        let (t1, t2) = (arcs[2].time(BPR, a.flows[2]), arcs[3].time(BPR, a.flows[3]));
        assert!(a.flows[3] > 0.1 && a.flows[2] > a.flows[3], "{:?}", a.flows);
        assert!((t1 - t2).abs() < 0.01 * t1, "{t1:.3} s against {t2:.3} s");
        let cost: Vec<f64> = arcs.iter().map(|a| a.time(BPR, 0.0)).collect();
        assert!(objective(&arcs, BPR, &a.flows) < objective(&arcs, BPR, &all_or_nothing(4, &arcs, &trips(0.8), &[], &cost).0));
        // The objective's part for an arc is its time integrated over its flow.
        let s = arcs[2];
        let by_hand: f64 = (0..10000).map(|i| s.time(BPR, (i as f64 + 0.5) * 0.4 / 10000.0) * 0.4 / 10000.0).sum();
        assert!((s.integral(BPR, 0.4) - by_hand).abs() < 1e-4 * by_hand, "{} against {by_hand}", s.integral(BPR, 0.4));
    }

    #[test]
    fn a_closed_link_has_no_arc_into_it_and_no_share_until_it_opens() {
        use crate::idm::IdmParams;
        use crate::meso::FlowDensity;
        use crate::network::LaneGraph;
        let p = IdmParams { v0: 20.0, t: 1.0, a: 1.0, b: 1.5, delta: 4.0, s0: 2.0, s1: 0.0, length: 5.0 };
        let mut g = LaneGraph::new();
        let b = g.add_junction([200.0, 200.0]);
        let ends = [[0.0, 200.0], [400.0, 200.0], [200.0, 400.0]].map(|at| g.add_junction(at));
        let [w, e, n] = [(ends[0], b), (b, ends[1]), (b, ends[2])].map(|(x, y)| g.add_link(x, y, 200.0, 1));
        g.connect(g.link(w).lanes[0], g.link(e).lanes[0]);
        g.connect(g.link(w).lanes[0], g.link(n).lanes[0]);
        let mut meso = MesoSim::new(g, FlowDensity::from_idm(&p), 1.0);
        let trips = [Trips { origin: w, destination: e, rate: 0.1 }, Trips { origin: w, destination: n, rate: 0.1 }];
        let open = arcs(&meso);
        assert_eq!(unreachable(3, &open, &trips), None);
        meso.set_closed(n, true);
        assert!(meso.closed(n) && !meso.closed(e));
        let closed = arcs(&meso);
        assert_eq!(closed.len(), open.len() - 1);
        assert!(!closed.iter().any(|a| a.to == Some(n)));
        // The trip into the closed link has no way there; the other is routed as before.
        assert_eq!(unreachable(3, &closed, &trips), Some(trips[1]));
        let (arcs_left, a) = assign_meso(&meso, &trips[..1], BPR, UNTIL, 10);
        let on = arcs_left.iter().position(|a| (a.link, a.to) == (w, Some(e))).unwrap();
        assert!((a.flows[on] - 0.1).abs() < 1e-9);
        // Shares need not name the closed link, and any given it are dropped.
        let turns = a.turns(&arcs_left, w).unwrap();
        meso.set_turns(w, &turns);
        let at = |meso: &MesoSim, to: LinkId| meso.movements(w).iter().position(|m| m.to == to).unwrap();
        assert_eq!((meso.turns(w)[at(&meso, e)], meso.turns(w)[at(&meso, n)]), (1.0, 0.0));
        meso.set_turns(w, &[(e, 1.0), (n, 3.0)]);
        assert_eq!((meso.turns(w)[at(&meso, e)], meso.turns(w)[at(&meso, n)]), (1.0, 0.0));
        meso.set_closed(n, false);
        assert_eq!(arcs(&meso), open);
        meso.set_turns(w, &[(e, 1.0), (n, 3.0)]);
        assert_eq!(meso.turns(w)[at(&meso, n)], 0.75);
    }

    #[test]
    fn a_movement_that_gives_way_carries_drew_s_capacity_at_the_flow_it_gives_way_to() {
        use crate::idm::IdmParams;
        use crate::meso::FlowDensity;
        use crate::micro::StopLine;
        use crate::network::LaneGraph;
        use crate::yielding::GapAcceptance;
        let p = IdmParams { v0: 20.0, t: 1.0, a: 1.0, b: 1.5, delta: 4.0, s0: 2.0, s1: 0.0, length: 5.0 };
        let mut g = LaneGraph::new();
        let b = g.add_junction([200.0, 200.0]);
        let ends = [[0.0, 200.0], [400.0, 200.0], [200.0, 0.0], [200.0, 400.0]].map(|at| g.add_junction(at));
        let [w, e, so, n] = [(ends[0], b), (b, ends[1]), (ends[2], b), (b, ends[3])].map(|(x, y)| g.add_link(x, y, 200.0, 1));
        g.connect(g.link(w).lanes[0], g.link(e).lanes[0]);
        g.connect(g.link(so).lanes[0], g.link(n).lanes[0]);
        let (south_lane, west_lane) = (g.link(so).lanes[0], g.link(w).lanes[0]);
        let fd = FlowDensity::from_idm(&p);
        let gap = GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 };
        let mut meso = MesoSim::new(g, fd.clone(), 1.0);
        meso.set_yield(so, n, &[(w, e)], gap);
        let trips = [Trips { origin: w, destination: e, rate: 1.0 / 6.0 }, Trips { origin: so, destination: n, rate: 0.1 }];
        let (arcs, a) = assign_meso(&meso, &trips, BPR, UNTIL, 10);
        let south = arcs.iter().position(|a| (a.link, a.to) == (so, Some(n))).unwrap();
        assert!((arcs[south].capacity - gap.capacity(1.0 / 6.0)).abs() < 1e-9, "{}", arcs[south].capacity);
        assert!((a.flows[south] - 0.1).abs() < 1e-9);
        // Signalled, the south gives way only while the west is open: for the rest of its own
        // green it has the junction to itself.
        for (lane, offset) in [(west_lane, 0.0), (south_lane, 0.0)] {
            meso.add_stop_line(StopLine {
                lane,
                cycle: 60.0,
                offset,
                green_start: 0.0,
                green_end: if lane == west_lane { 20.0 } else { 40.0 },
                amber: 0.0,
                hold: None,
            });
        }
        let arcs = arcs_at(&meso, &a.flows);
        let expect = fd.capacity() * 20.0 / 60.0 + gap.capacity(1.0 / 6.0) * 20.0 / 60.0;
        // Sampled at a thousand points, each share is within a thousandth of the cycle.
        assert!((arcs[south].capacity - expect).abs() < 2e-3 * fd.capacity(), "{} against {expect}", arcs[south].capacity);
        // With pedestrians walking the crosswalk over the north link's start for the first 20 s
        // of the south's 40, at 1,000 an hour of their green, the south's turners are protected
        // half the time and opposed by the west's flow; the west's movement crosses a crosswalk
        // walked only while it is red, and keeps its capacity.
        meso.set_pedestrian_turns(Some(PEDESTRIANS));
        meso.set_crosswalk(n, Some(Crosswalk { pedestrians: 1000.0 / 3600.0 / 3.0, start: 0.0, walked: 20.0 }));
        meso.set_crosswalk(e, Some(Crosswalk { pedestrians: 0.5, start: 25.0, walked: 30.0 }));
        let walked = arcs_at(&meso, &a.flows);
        let f = 1.0 - 0.5 * (-5.0f64 / 6.0).exp() * 0.5;
        assert!(
            (walked[south].capacity / arcs[south].capacity - f).abs() < 4e-3,
            "{} against {f}",
            walked[south].capacity / arcs[south].capacity
        );
        let west = arcs.iter().position(|a| (a.link, a.to) == (w, Some(e))).unwrap();
        assert_eq!(walked[west].capacity, arcs[west].capacity);
    }

    #[test]
    fn a_movement_that_gives_way_waits_adams_delay_while_what_it_gives_way_to_is_open_if_meso_charges_it() {
        use crate::idm::IdmParams;
        use crate::meso::FlowDensity;
        use crate::micro::StopLine;
        use crate::network::LaneGraph;
        use crate::yielding::GapAcceptance;
        let p = IdmParams { v0: 20.0, t: 1.0, a: 1.0, b: 1.5, delta: 4.0, s0: 2.0, s1: 0.0, length: 5.0 };
        let mut g = LaneGraph::new();
        let b = g.add_junction([200.0, 200.0]);
        let ends = [[0.0, 200.0], [400.0, 200.0], [200.0, 0.0], [200.0, 400.0]].map(|at| g.add_junction(at));
        let [w, e, so, n] = [(ends[0], b), (b, ends[1]), (ends[2], b), (b, ends[3])].map(|(x, y)| g.add_link(x, y, 200.0, 1));
        g.connect(g.link(w).lanes[0], g.link(e).lanes[0]);
        g.connect(g.link(so).lanes[0], g.link(n).lanes[0]);
        let (south_lane, west_lane) = (g.link(so).lanes[0], g.link(w).lanes[0]);
        let gap = GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 };
        let mut meso = MesoSim::new(g, FlowDensity::from_idm(&p), 1.0);
        meso.set_yield(so, n, &[(w, e)], gap);
        let trips = [Trips { origin: w, destination: e, rate: 1.0 / 6.0 }, Trips { origin: so, destination: n, rate: 0.1 }];
        let (arcs, a) = assign_meso(&meso, &trips, BPR, UNTIL, 10);
        let south = arcs.iter().position(|a| (a.link, a.to) == (so, Some(n))).unwrap();
        assert!(arcs.iter().all(|a| a.wait == 0.0), "meso does not charge the wait, so nor does the assignment");
        meso.set_giving_way_delay(true);
        let (arcs, charged) = assign_meso(&meso, &trips, BPR, UNTIL, 10);
        assert!((arcs[south].wait - gap.adams_delay(1.0 / 6.0)).abs() < 1e-9, "{}", arcs[south].wait);
        assert!(arcs.iter().enumerate().all(|(i, a)| i == south || a.wait == 0.0));
        assert_eq!(arcs[south].time(BPR, 0.1), BPR.time(arcs[south].free_time, 0.1, arcs[south].capacity) + arcs[south].wait);
        assert_eq!(charged.flows, a.flows, "with one route for each trip, the wait moves no flow");
        // Signalled, the south is open for 40 s of each minute and the west for 20 of them, so a
        // vehicle crossing on the south waits for its gap half the time.
        for lane in [west_lane, south_lane] {
            meso.add_stop_line(StopLine {
                lane,
                cycle: 60.0,
                offset: 0.0,
                green_start: 0.0,
                green_end: if lane == west_lane { 20.0 } else { 40.0 },
                amber: 0.0,
                hold: None,
            });
        }
        let arcs = arcs_at(&meso, &a.flows);
        // It waits too for its own red, 20 s of each minute, as every arc with a line does.
        let red = 20.0_f64.powi(2) / 2.0 / 60.0;
        assert!((arcs[south].wait - red - gap.adams_delay(1.0 / 6.0) / 2.0).abs() < 2e-3 * arcs[south].wait, "{}", arcs[south].wait);
        let west = arcs.iter().position(|a| (a.link, a.to) == (w, Some(e))).unwrap();
        let red = 40.0_f64.powi(2) / 2.0 / 60.0;
        assert!((arcs[west].wait - red).abs() < 2e-3 * red, "{}", arcs[west].wait);
    }

    #[test]
    fn a_movement_whose_wait_rises_with_its_own_route_s_flow_settles_between_the_routes() {
        use crate::idm::IdmParams;
        use crate::meso::FlowDensity;
        use crate::network::LaneGraph;
        use crate::yielding::GapAcceptance;
        // From o to d by a or by b, b a little the longer. The way on from each gives way to
        // the movement onto it, so whichever route carries the trips waits for its own gaps:
        // priced again at each round's flows alone, every trip would swap routes each round.
        let p = IdmParams { v0: 20.0, t: 1.0, a: 1.0, b: 1.5, delta: 4.0, s0: 2.0, s1: 0.0, length: 5.0 };
        let mut g = LaneGraph::new();
        let [x, s, ja, jb, t, y] =
            [[0.0, 0.0], [200.0, 0.0], [400.0, 100.0], [400.0, -100.0], [600.0, 0.0], [800.0, 0.0]].map(|at| g.add_junction(at));
        let [o, a1, b1, a2, b2, d] = [(x, s, 200.0), (s, ja, 225.0), (s, jb, 230.0), (ja, t, 225.0), (jb, t, 230.0), (t, y, 200.0)]
            .map(|(from, to, length)| g.add_link(from, to, length, 1));
        for (from, to) in [(o, a1), (o, b1), (a1, a2), (b1, b2), (a2, d), (b2, d)] {
            g.connect(g.link(from).lanes[0], g.link(to).lanes[0]);
        }
        let gap = GapAcceptance { critical_gap: 4.5, turn_headway: 2.5 };
        let mut meso = MesoSim::new(g, FlowDensity::from_idm(&p), 1.0);
        meso.set_yield(a1, a2, &[(o, a1)], gap);
        meso.set_yield(b1, b2, &[(o, b1)], gap);
        meso.set_giving_way_delay(true);
        let trips = [Trips { origin: o, destination: d, rate: 0.2 }];
        let (arcs, a) = assign_meso(&meso, &trips, BPR, UNTIL, 50);
        let at = |from, to| arcs.iter().position(|a| (a.link, a.to) == (from, Some(to))).unwrap();
        let (via_a, via_b) = (a.flows[at(o, a1)], a.flows[at(o, b1)]);
        assert!(via_a > 0.02 && via_b > 0.02, "{via_a} and {via_b}");
        let route =
            |first, second| [at(o, first), at(first, second), at(second, d)].iter().map(|&i| arcs[i].time(BPR, a.flows[i])).sum::<f64>();
        let (ta, tb) = (route(a1, a2), route(b1, b2));
        assert!((ta - tb).abs() < 0.01 * ta, "{ta} against {tb}");
        // Run again from its own flows, nothing moves.
        let (_, again) = assign_meso_from(&meso, &trips, BPR, UNTIL, 50, &a.flows);
        assert_eq!(again.flows, a.flows);
    }

    #[test]
    #[should_panic(expected = "no way out of the network")]
    fn a_destination_needs_a_way_out() {
        let arcs = vec![arc(0, Some(1), 10.0, 1.0), arc(1, Some(2), 10.0, 1.0), arc(2, None, 10.0, 1.0)];
        assign(3, &arcs, &[Trips { origin: LinkId(0), destination: LinkId(1), rate: 0.1 }], BPR, UNTIL);
    }

    #[test]
    fn a_sink_s_share_is_the_flow_leaving_there_of_all_through_it() {
        let arcs = vec![arc(0, Some(1), 10.0, 1.0), arc(1, Some(2), 10.0, 1.0), arc(1, None, 10.0, 1.0), arc(2, None, 10.0, 1.0)];
        let trips = [
            Trips { origin: LinkId(0), destination: LinkId(1), rate: 0.1 },
            Trips { origin: LinkId(0), destination: LinkId(2), rate: 0.3 },
        ];
        let a = assign(3, &arcs, &trips, BPR, UNTIL);
        let sinks = a.sinks(&arcs, 3);
        assert_eq!(sinks.len(), 1, "link 2 has no way on, so is no sink: {sinks:?}");
        assert_eq!(sinks[0].0, LinkId(1));
        assert!((sinks[0].1 - 0.25).abs() < 1e-12);
        assert_eq!(a.turns(&arcs, LinkId(1)), Some(vec![(LinkId(2), 1.0)]), "turning shares are of those going on");
    }
}
