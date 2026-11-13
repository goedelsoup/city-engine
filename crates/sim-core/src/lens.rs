//! The lens (docs/decisions.md §2): micro inside a cordon, meso everywhere else, on one lane
//! graph.
//!
//! Meso loads the whole city and holds the links inside the lens; micro drives those links and
//! treats every other lane as outside. Each meso step, a held link is offered room for what
//! micro could take at its upstream end, and what meso sends into it waits at the cordon until
//! micro has room at a lane's start; a vehicle spawns at the micro model's equilibrium speed for
//! the density it came from (`handover::spawn_speed`), no faster than the gap ahead allows. A
//! micro vehicle whose front crosses into a lane outside the lens is handed back onto that
//! lane's link, and micro vehicles approaching the cordon see, beyond it, a leader at the
//! spacing and equilibrium speed of the meso density there, so queues spill back across it.
//! Vehicles are conserved; identities and routes are not. Each crossing waits on the other
//! tier's clock, for up to about a meso step.
//!
//! A spawned vehicle's route is drawn link by link from meso's turning shares until it leaves
//! the lens or runs two of micro's lookaheads past the link it starts on, over every movement
//! out of each link, then lanes on each link chosen to need as few lane changes as can be.
//! Once less than one and a half lookaheads of it are left ahead of its vehicle, inside the
//! lens, it is carried on to two again, and the lanes of its links from the one after next are
//! chosen again with those of the links drawn on. So a vehicle sees its route as far as it
//! looks, comes to each link on a lane that leads on as on a route drawn whole, and turns by
//! the shares in effect as it nears each link. At a sink (`MesoSim::add_sink`) a route may end
//! instead, by the share leaving there, and its vehicle leaves at the end of that link's lane;
//! such a route is not carried on. A micro run that changes lane for routes moves a vehicle toward
//! its turn; one that misses its turn has a new route drawn from where it went. When the lens moves, a link leaving it gives its micro vehicles to
//! meso's cells by position, and a link entering it turns its cells' counts into micro vehicles
//! spread through those cells; what does not fit waits at the link's start.

use crate::handover::spawn_speed;
use crate::idm::{IdmParams, SpeedLimit};
use crate::meso::{FlowDensity, MesoSim};
use crate::micro::{MicroSim, Miss, Route};
use crate::network::{LaneId, LinkId};
use crate::rng::SplitMix64;
use std::collections::{HashSet, VecDeque};

/// How many of micro's lookaheads past the link it starts on a route is drawn.
const ROUTE_AHEAD: f64 = 3.0;

/// How long the lens keeps micro's misses for a front end to show, s: a memory bound, not a
/// model value.
pub const MISSES_KEPT: f64 = 60.0;
/// How many of micro's lookaheads of its route must be left ahead of a vehicle in the lens
/// before the route is carried on.
const ROUTE_LEFT: f64 = 2.5;

/// Links at or above which a micro step works out its share of the next meso step on a thread
/// of its own; below it the thread costs more than the share. The two touch nothing in common,
/// so the result is the same either way.
const OVERLAP_LINKS: usize = 4096;

pub struct Lens {
    micro: MicroSim,
    meso: MesoSim,
    inside: Vec<bool>,
    /// Vehicles meso has sent into each held link that micro has not yet spawned.
    pending: Vec<f64>,
    /// The density, per metre per lane, the vehicles pending on each link came from.
    from_density: Vec<f64>,
    /// The speed a vehicle spawns at from that density, found at the first try to spawn since it
    /// changed rather than at each, as finding it takes many evaluations of the IDM; not yet
    /// found where NaN.
    from_speed: Vec<f64>,
    /// Micro steps to a meso step.
    ratio: u64,
    /// Whether any link is inside the lens.
    open: bool,
    /// Whether meso's movements are held for crossings in use too.
    meso_walker_holds: bool,
    steps: u64,
    rng: SplitMix64,
    vehicle_seconds: f64,
    /// The ways on from each link that a route may take: each of meso's movements out of it,
    /// by index, with the link it goes to and the lanes of that link it can be entered on,
    /// where there are any. They follow from the graph alone, so are found once.
    ways: Vec<Vec<(usize, LinkId, Vec<LaneId>)>>,
    /// How heavy vehicles drive, if micro has any.
    heavy: Option<IdmParams>,
    /// The share of the vehicles entering micro on each link that are heavy.
    heavy_shares: Vec<f64>,
    /// Each link's heavy share summed over the vehicles entered on it, less the heavy vehicles
    /// entered: one is heavy once this would reach 1, so the shares are kept without a draw.
    heavy_owed: Vec<f64>,
    /// Micro vehicles whose routes end at a sink, by id; some may have gone.
    leaving: HashSet<u64>,
    /// Micro's misses over the last [`MISSES_KEPT`] s, oldest first.
    misses: VecDeque<Miss>,
}

impl Lens {
    /// Joins `micro` and `meso`, built on the same graph and not yet run, with nothing inside
    /// the lens. The meso step must be a whole number of micro steps; `seed` draws routes.
    pub fn new(mut micro: MicroSim, meso: MesoSim, seed: u64) -> Self {
        let (g, h) = (micro.graph(), meso.graph());
        assert!(g.link_count() == h.link_count() && g.lane_count() == h.lane_count(), "the tiers run on one graph");
        assert!(micro.time() == 0.0 && meso.time() == 0.0, "the tiers start together");
        let ratio = meso.dt() / micro.dt();
        assert!((ratio - ratio.round()).abs() < 1e-9 && ratio >= 1.0, "a meso step is a whole number of micro steps");
        assert!(micro.vehicles().is_empty(), "the lens starts empty");
        for l in 0..g.lane_count() {
            micro.set_outside(LaneId(l), true);
        }
        let links = meso.graph().link_count();
        let ways = (0..links)
            .map(|l| {
                let g = micro.graph();
                let r = &g.link(LinkId(l)).lanes;
                let ways = meso.movements(LinkId(l)).iter().enumerate().filter_map(|(m, mv)| {
                    let mut next: Vec<LaneId> =
                        r.iter().flat_map(|&l| g.successors(l)).copied().filter(|&n| g.lane(n).link == mv.to).collect();
                    next.sort();
                    next.dedup();
                    (!next.is_empty()).then_some((m, mv.to, next))
                });
                ways.collect()
            })
            .collect();
        let empty = spawn_speed(micro.idm(), 0.0);
        Lens {
            micro,
            meso,
            inside: vec![false; links],
            pending: vec![0.0; links],
            from_density: vec![0.0; links],
            from_speed: vec![empty; links],
            ratio: ratio.round() as u64,
            open: false,
            meso_walker_holds: false,
            steps: 0,
            rng: SplitMix64::new(seed),
            vehicle_seconds: 0.0,
            ways,
            heavy: None,
            heavy_shares: vec![0.0; links],
            heavy_owed: vec![0.0; links],
            leaving: HashSet::new(),
            misses: VecDeque::new(),
        }
    }

    pub fn micro(&self) -> &MicroSim {
        &self.micro
    }

    pub fn meso(&self) -> &MesoSim {
        &self.meso
    }

    /// Meso, to set its curve and charges on again; its links held for micro stay held.
    pub fn meso_mut(&mut self) -> &mut MesoSim {
        &mut self.meso
    }

    /// Closes `link` to vehicles, or opens it again: on meso as [`MesoSim::set_closed`], and on
    /// micro to vehicles that miss their turn ([`MicroSim::close_to_entry`]).
    pub fn set_closed(&mut self, link: LinkId, closed: bool) {
        self.meso.set_closed(link, closed);
        for lane in self.micro.graph().link(link).lanes.clone() {
            self.micro.close_to_entry(lane, closed);
        }
    }

    /// Has micro's vehicles drive by `car`, and its heavy ones, on the road and entering, by
    /// `heavy` if it is given ([`MicroSim::set_drivers`]).
    pub fn set_drivers(&mut self, car: IdmParams, heavy: Option<IdmParams>) {
        self.micro.set_drivers(car, heavy);
        if heavy.is_some() {
            self.heavy = heavy;
        }
    }

    /// Signs `link` with `limit` on both tiers, or lifts it, and caps the desired speed on it at
    /// `cap` m/s, its bend's speed, or lifts the cap: meso loads the link by `fd`
    /// ([`MesoSim::set_link_flow_density`]), refused as there, and micro's vehicles on it drive
    /// by the limit under the cap ([`MicroSim::set_link_limit`], [`MicroSim::set_link_cap`]).
    pub fn set_link_limit(&mut self, link: LinkId, limit: Option<SpeedLimit>, cap: Option<f64>, fd: FlowDensity) -> Result<(), String> {
        self.meso.set_link_flow_density(link, fd)?;
        self.micro.set_link_limit(link, limit);
        self.micro.set_link_cap(link, cap);
        Ok(())
    }

    pub fn time(&self) -> f64 {
        self.micro.time()
    }

    /// Starts both tiers `steps` micro steps on, for a lens that carries on another's, as if it
    /// had run that long: micro at that step, and meso at the end of the meso step that holds
    /// it, which it would have run already. Refused once the lens has stepped.
    pub fn start_at(&mut self, steps: u64) {
        assert!(self.steps == 0, "only a lens not yet started starts later");
        self.micro.start_at(steps);
        self.meso.start_at(steps.div_ceil(self.ratio) as f64 * self.meso.dt());
        self.steps = steps;
    }

    /// Sets meso's turning shares out of `link`, which the lens also draws routes from.
    pub fn set_turns(&mut self, link: LinkId, shares: &[(LinkId, f64)]) {
        self.meso.set_turns(link, shares);
    }

    /// Sets the share of those entering `link`, a sink, that leave the network there, in meso
    /// and in the routes the lens draws.
    pub fn set_sink(&mut self, link: LinkId, share: f64) {
        self.meso.set_sink(link, share);
    }

    /// Has micro's vehicles drive by `driver` where they are heavy, and the share of those entering
    /// micro on each link that are, by link id: entering on a link, a vehicle is heavy once the
    /// link's share summed over those that entered there, less the heavy ones, reaches 1. Heavy
    /// vehicles are marked so on micro ([`MicroSim::set_heavy`]); meso keeps none apart.
    pub fn set_heavy(&mut self, driver: IdmParams, shares: &[f64]) {
        assert_eq!(shares.len(), self.heavy_shares.len(), "a heavy share for each link");
        assert!(shares.iter().all(|s| (0.0..=1.0).contains(s)), "heavy shares lie in [0, 1]");
        self.heavy = Some(driver);
        self.heavy_shares.copy_from_slice(shares);
    }

    /// Whether the next vehicle to enter micro on `link` is heavy, and how it drives.
    fn next_driver(&self, link: LinkId) -> (bool, IdmParams) {
        match self.heavy {
            Some(h) if self.heavy_owed[link.0] + self.heavy_shares[link.0] >= 1.0 - 1e-9 => (true, h),
            _ => (false, *self.micro.idm()),
        }
    }

    /// Counts a vehicle entered on `link`, heavy or not, against its share.
    fn entered_on(&mut self, link: LinkId, heavy: bool, id: u64) {
        self.heavy_owed[link.0] += self.heavy_shares[link.0] - f64::from(u8::from(heavy));
        if heavy {
            self.micro.set_heavy(id);
        }
    }

    /// Sets the meso source onto `link` to send `rate` vehicles a second; see
    /// [`MesoSim::set_source_rate`].
    pub fn set_source_rate(&mut self, link: LinkId, rate: f64) {
        self.meso.set_source_rate(link, rate);
    }

    /// Marks a crossing over `link` as in use or not, for micro's vehicles to give way to; see
    /// [`MicroSim::set_crossing_in_use`]. Meso's movements are held for it too if
    /// [`set_meso_walker_holds`](Self::set_meso_walker_holds) is on, and otherwise do not see it.
    pub fn set_crossing_in_use(&mut self, link: LinkId, at_end: bool, in_use: bool) {
        self.micro.set_crossing_in_use(link, at_end, in_use);
        if self.meso_walker_holds {
            self.meso.set_crossing_in_use(link, at_end, in_use);
        }
    }

    /// Whether meso's movements are held for crossings in use, as [`MesoSim::set_crossing_in_use`]
    /// holds them; off, meso's vehicles see no crossing. Turning it off clears meso's crossings.
    pub fn set_meso_walker_holds(&mut self, on: bool) {
        if self.meso_walker_holds && !on {
            for l in 0..self.meso.graph().link_count() {
                for at_end in [false, true] {
                    self.meso.set_crossing_in_use(LinkId(l), at_end, false);
                }
            }
        }
        self.meso_walker_holds = on;
    }

    /// Whether micro's vehicles giving way count one held for walkers, and those behind it, as
    /// not arriving; see [`MicroSim::set_walker_holds_reckoned`]. Off by default.
    pub fn set_walker_holds_reckoned(&mut self, on: bool) {
        self.micro.set_walker_holds_reckoned(on);
    }

    /// Whether micro's vehicles giving way judge a line early in its amber by their gap; see
    /// [`MicroSim::set_yield_on_amber`]. Off by default.
    pub fn set_yield_on_amber(&mut self, on: bool) {
        self.micro.set_yield_on_amber(on);
    }

    /// Whether micro's vehicles judging a line in its amber do so only while they could still
    /// stop; see [`MicroSim::set_yield_on_amber_stoppable`]. Off by default.
    pub fn set_yield_on_amber_stoppable(&mut self, on: bool) {
        self.micro.set_yield_on_amber_stoppable(on);
    }

    /// Whether micro's vehicles judging a line in its amber do so while they could still reach
    /// it within the amber; see [`MicroSim::set_yield_on_amber_reach`]. Off by default.
    pub fn set_yield_on_amber_reach(&mut self, on: bool) {
        self.micro.set_yield_on_amber_reach(on);
    }

    /// Whether micro's vehicles off course stop at their lane's end and wait to change toward
    /// their route rather than miss their turn; see [`MicroSim::set_wait_for_course`]. Off by
    /// default.
    pub fn set_wait_for_course(&mut self, on: bool) {
        self.micro.set_wait_for_course(on);
    }

    /// Whether micro's vehicles hold back to let in a vehicle off course beside them ahead; see
    /// [`MicroSim::set_let_in`]. Off by default.
    pub fn set_let_in(&mut self, on: bool) {
        self.micro.set_let_in(on);
    }

    /// Whether micro's vehicles off course slow to fall in behind the lane nearer their course;
    /// see [`MicroSim::set_fall_in`]. Off by default.
    pub fn set_fall_in(&mut self, on: bool) {
        self.micro.set_fall_in(on);
    }

    /// Whether micro's vehicles too near a giving-way line to stop comfortably still give way
    /// while b_safe would stop them; see [`MicroSim::set_give_way_at_b_safe`]. Off by default.
    pub fn set_give_way_at_b_safe(&mut self, on: bool) {
        self.micro.set_give_way_at_b_safe(on);
    }

    /// Whether micro's vehicles keep a junction clear, holding at their line while the lane past
    /// it has no room; see [`MicroSim::set_keep_clear`]. Off by default.
    pub fn set_keep_clear(&mut self, on: bool) {
        self.micro.set_keep_clear(on);
    }

    /// Whether keeping clear judges the room by where the rearmost vehicle past the line would
    /// come to rest; see [`MicroSim::set_keep_clear_rest`]. Off by default.
    pub fn set_keep_clear_rest(&mut self, on: bool) {
        self.micro.set_keep_clear_rest(on);
    }

    /// Multiplies the rate of every meso source by `factor`; see [`MesoSim::set_demand`].
    pub fn set_demand(&mut self, factor: f64) {
        self.meso.set_demand(factor);
    }

    pub fn is_inside(&self, link: LinkId) -> bool {
        self.inside[link.0]
    }

    /// Micro's vehicles that missed their route's next lane over the last [`MISSES_KEPT`] s,
    /// oldest first, each with the lane it went into instead.
    pub fn misses(&self) -> impl Iterator<Item = &Miss> {
        self.misses.iter()
    }

    /// Vehicles waiting at the cordon to spawn in micro.
    pub fn pending(&self) -> f64 {
        self.pending.iter().sum()
    }

    /// Vehicles that have entered the city from its sources.
    pub fn entered(&self) -> f64 {
        self.meso.log().entered
    }

    /// Vehicles that have left the city, on either tier.
    pub fn exited(&self) -> f64 {
        self.meso.log().exited + self.micro.log().exited as f64
    }

    /// Vehicles in the city: on either tier, or between them.
    pub fn in_city(&self) -> f64 {
        self.micro.vehicles().len() as f64 + self.meso.vehicles() + self.meso.handed_back() + self.meso.uncollected() + self.pending()
    }

    /// Vehicles due from the city's sources that have not found room to enter.
    pub fn waiting(&self) -> f64 {
        self.meso.waiting()
    }

    /// Vehicles in the city, summed over every micro step, times the step: s.
    pub fn vehicle_seconds(&self) -> f64 {
        self.vehicle_seconds
    }

    /// Moves the lens to the links for which `inside` is true.
    pub fn set_inside(&mut self, inside: &[bool]) {
        assert_eq!(inside.len(), self.inside.len(), "one flag a link");
        let lanes_of = |lens: &Self, l: usize| lens.micro.graph().link(LinkId(l)).lanes.clone();
        // The vehicles on every link leaving the lens, taken off in one pass.
        let leaving: Vec<usize> = (0..inside.len()).filter(|&l| self.inside[l] && !inside[l]).collect();
        let mut group = vec![None; self.micro.graph().lane_count()];
        for (g, &l) in leaving.iter().enumerate() {
            for &lane in &self.micro.graph().link(LinkId(l)).lanes {
                group[lane.0] = Some(g);
            }
        }
        let mut taken = self.micro.take_off_into(leaving.len(), |lane| group[lane.0]).into_iter();
        let mut out = Vec::new();
        for (l, &now) in inside.iter().enumerate() {
            if self.inside[l] && !now {
                let lanes = lanes_of(self, l);
                let gone = taken.next().unwrap();
                let (n, _) = self.meso.take_arrivals(LinkId(l));
                let mut at: Vec<(f64, f64)> = gone.iter().map(|v| (v.s, 1.0)).collect();
                let pending = self.pending[l] + n;
                self.pending[l] = 0.0;
                // Up to half a vehicle owed is owed by the vehicle that spawned on it, the one
                // nearest the start; failing that, by the next to be handed back.
                let mut owed = 0.0;
                if pending >= 0.0 {
                    at.push((0.0, pending));
                } else if let Some(first) = at.iter_mut().min_by(|a, b| a.0.total_cmp(&b.0)) {
                    first.1 += pending;
                } else {
                    owed = pending;
                }
                self.meso.release(LinkId(l), &at);
                if owed < 0.0 {
                    self.meso.hand_in(LinkId(l), owed);
                }
                out.extend(lanes);
            }
        }
        self.micro.set_all_outside(&out);
        let entering: Vec<usize> = (0..inside.len()).filter(|&l| !self.inside[l] && inside[l]).collect();
        self.inside = inside.to_vec();
        self.open = inside.contains(&true);
        let mut counts = Vec::new();
        for &l in &entering {
            counts.push(self.meso.hold(LinkId(l)));
            for lane in lanes_of(self, l) {
                self.micro.set_outside(lane, false);
            }
        }
        // Paths that ended at the old cordon carry on where the lens has grown, as any path in
        // the lens does, before the next step.
        for (&l, counts) in entering.iter().zip(counts) {
            self.populate(LinkId(l), &counts);
        }
        self.set_boundaries();
    }

    /// Turns the counts in each of a link's cells into micro vehicles spread through the cell,
    /// from downstream; fractions carry upstream, and what does not fit waits at its start.
    fn populate(&mut self, link: LinkId, counts: &[f64]) {
        let (cell, lanes) = (self.meso.cell_length(link), self.micro.graph().link(link).lanes.clone());
        let jam = self.meso.link_flow_density(link).jam();
        let p = self.micro.link_idm(link);
        let length = self.micro.graph().link(link).length;
        // Where the vehicles already on each of the link's lanes are: those placed here are the
        // only others that can arrive on them.
        let mut on: Vec<Vec<(f64, f64)>> =
            lanes.iter().map(|&l| self.micro.on_lane(l).map(|v| (v.s, v.driver().length)).collect()).collect();
        let at = |lane: LaneId| lanes.iter().position(|&l| l == lane).unwrap();
        let mut carry = 0.0;
        for c in (0..counts.len()).rev() {
            let x = carry + counts[c];
            let n = x.floor().max(0.0);
            carry = x - n;
            if n < 1.0 {
                continue;
            }
            let k = (counts[c] / (cell * lanes.len() as f64)).min(jam);
            let v_k = spawn_speed(&p, k);
            for i in 0..n as usize {
                let (heavy, q) = self.next_driver(link);
                // Clear of the lane's start, so no follower behind it on another lane sees a
                // gap of less than s0.
                let s = (cell * (c as f64 + (i as f64 + 0.5) / n)).max(q.length + p.s0);
                // As MicroSim::fits, by the length of whichever is in front.
                let fits =
                    |lane: LaneId| on[at(lane)].iter().all(|&(x, lx)| if x >= s { x - lx - s >= p.s0 } else { s - q.length - x >= p.s0 });
                let free: Vec<LaneId> = lanes.iter().copied().filter(|&l| fits(l)).collect();
                // The lane with fewest vehicles on it.
                // It is on the link already, so past where a sink takes those leaving.
                let Some((path, ends)) =
                    self.route(link, false, &free, |_, ls| (0..ls.len()).min_by_key(|&j| on[at(ls[j])].len()).unwrap())
                else {
                    self.pending[link.0] += 1.0;
                    continue;
                };
                // No faster than it could stop from at b before the lane's end, nor than it
                // could still decide to stop at a line that is not green.
                let v = v_k.min(q.v0).min((2.0 * q.b * (length - s)).sqrt()).min(self.micro.stoppable_speed(path[0], length - s));
                on[at(path[0])].push((s, q.length));
                let id = self.micro.place_as(path[0], s, v, Route::Path(path), q);
                self.entered_on(link, heavy, id);
                if ends {
                    self.leaving.insert(id);
                }
            }
        }
        self.pending[link.0] += carry;
        self.from_density[link.0] = 0.0;
        self.from_speed[link.0] = spawn_speed(&self.micro.link_idm(link), 0.0);
    }

    /// A route from `link`, starting on one of the lanes `from`: links drawn by meso's turning
    /// shares over the movements out of each, until a link outside the lens, one with no way
    /// on, or one ROUTE_AHEAD lookaheads past `link`, then lanes chosen back from its end, those that lead on to the next link's without a
    /// lane change where there are any. `pick` chooses among the start lanes so chosen, by
    /// index. With it, whether the route ends at a sink; a vehicle may leave at `link` itself if
    /// `here`. `None` if `from` is empty.
    fn route(
        &mut self,
        link: LinkId,
        here: bool,
        from: &[LaneId],
        pick: impl Fn(&Self, &[LaneId]) -> usize,
    ) -> Option<(Vec<LaneId>, bool)> {
        self.route_for(ROUTE_AHEAD * self.micro.lookahead(), link, here, &[], from, pick)
    }

    /// As [`Lens::route`], through the links `through` after `link` first, and drawn `far`
    /// past `link` rather than ROUTE_AHEAD lookaheads.
    fn route_for(
        &mut self,
        far: f64,
        link: LinkId,
        here: bool,
        through: &[LinkId],
        from: &[LaneId],
        pick: impl Fn(&Self, &[LaneId]) -> usize,
    ) -> Option<(Vec<LaneId>, bool)> {
        if from.is_empty() {
            return None;
        }
        let (ways, ends) = self.draw_ways(far, link, here, through);
        let g = self.micro.graph();
        // On each link, the lanes a vehicle may be on as it enters it.
        let mut reach: Vec<&[LaneId]> = vec![from];
        let mut cur = link;
        for w in ways {
            let (_, to, next) = &self.ways[cur.0][w];
            reach.push(next);
            cur = *to;
        }
        // Back from the end, the lanes on each link that lead on to the next link's; all it may be
        // entered on, where none does. Each as a mask over the link's lanes in `reach`.
        assert!(reach.iter().all(|r| r.len() < 64), "a link has fewer than 64 lanes");
        let all = |r: &[LaneId]| (1u64 << r.len()) - 1;
        let mut valid = vec![0u64; reach.len()];
        let last = reach.len() - 1;
        valid[last] = all(reach[last]);
        for j in (0..last).rev() {
            let (next, mask) = (reach[j + 1], valid[j + 1]);
            let leads = |n: &LaneId| next.iter().position(|x| x == n).is_some_and(|i| mask >> i & 1 == 1);
            let on = reach[j].iter().enumerate().filter(|(_, &l)| g.successors(l).iter().any(leads)).fold(0, |m, (i, _)| m | 1 << i);
            valid[j] = if on == 0 { all(reach[j]) } else { on };
        }
        let lanes = |j: usize| {
            let mask = valid[j];
            reach[j].iter().enumerate().filter(move |&(i, _)| mask >> i & 1 == 1).map(|(_, &l)| l)
        };
        let start: Vec<LaneId> = lanes(0).collect();
        let mut path = Vec::with_capacity(reach.len());
        path.push(start[pick(self, &start)]);
        let g = self.micro.graph();
        // The fewest lane changes from `prev` to a lane of its link that connects to `next`.
        let changes = |prev: LaneId, next: LaneId| {
            let index = g.lane(prev).index;
            g.link_of(prev).lanes.iter().filter(|&&l| g.successors(l).contains(&next)).map(|&l| g.lane(l).index.abs_diff(index)).min()
        };
        for j in 1..reach.len() {
            let prev = *path.last().unwrap();
            path.push(lanes(j).filter_map(|l| changes(prev, l).map(|c| (c, l))).min_by_key(|&(c, _)| c).unwrap().1);
        }
        Some((path, ends))
    }

    /// The ways a route from `link` takes, each by its index among the ways out of the link
    /// before it: into the links `through` first, then drawn by meso's turning shares over the
    /// movements out of each, until a link outside the lens, one with no way on, or one `far`
    /// past `link`; or, by the share leaving there, a sink, where the route ends, and which the
    /// second value says. The share leaving takes part of the same draw as the turning shares,
    /// so where no sink is reached the draws are as they would be with none. `link` is a sink
    /// a vehicle may leave at only if `here`.
    fn draw_ways(&mut self, far: f64, link: LinkId, here: bool, through: &[LinkId]) -> (Vec<usize>, bool) {
        let g = self.micro.graph();
        let (mut ways, mut cur, mut beyond) = (Vec::new(), link, 0.0);
        loop {
            let options = &self.ways[cur.0];
            if let Some(&to) = through.get(ways.len()) {
                let j = options.iter().position(|o| o.1 == to).expect("the links carried through follow each other");
                beyond += g.link(to).length;
                ways.push(j);
                cur = to;
                continue;
            }
            if (!ways.is_empty() && (!self.inside[cur.0] || beyond >= far)) || ways.len() >= g.link_count() {
                break;
            }
            let share = |m: usize| self.meso.turns(cur).get(m).copied().unwrap_or(0.0);
            if options.is_empty() {
                break;
            }
            let total: f64 = options.iter().map(|o| share(o.0)).sum();
            let scale = if total > 0.0 { total } else { options.len() as f64 };
            let mut x = self.rng.uniform(0.0, 1.0) * scale;
            if let Some(sink) = self.meso.sink(cur).filter(|&s| s > 0.0 && (here || !ways.is_empty())) {
                if x < sink * scale {
                    return (ways, true);
                }
                x = (x - sink * scale) / (1.0 - sink);
            }
            let mut chosen = options.len() - 1;
            for (j, o) in options.iter().enumerate() {
                let w = if total > 0.0 { share(o.0) } else { 1.0 };
                if x < w {
                    chosen = j;
                    break;
                }
                x -= w;
            }
            let to = options[chosen].1;
            beyond += g.link(to).length;
            ways.push(chosen);
            cur = to;
        }
        (ways, false)
    }

    /// Sets what micro vehicles see beyond each lane outside the lens: a leader at the spacing
    /// and equilibrium speed of the meso density in its link's first cell, counting vehicles
    /// handed back and waiting to enter it; open road where that is empty. The leader stands
    /// a standstill gap nearer than that spacing puts it, so that at jam a follower stops that
    /// gap short of the line rather than on it, where any creep would hand it into a full link.
    fn set_boundaries(&mut self) {
        let at_rest = self.micro.vehicle_length() + self.micro.idm().s0;
        for l in 0..self.inside.len() {
            if self.inside[l] {
                continue;
            }
            let link = LinkId(l);
            let lanes = self.micro.graph().link(link).lanes.len();
            let waiting = self.meso.inbound(link).max(0.0) / (self.meso.cell_length(link) * lanes as f64);
            let fd = self.meso.link_flow_density(link);
            let k = (self.meso.density(link, 0) + waiting).min(fd.jam());
            let leader = (k > 1e-9).then(|| ((1.0 / k - at_rest).max(0.0), fd.flow(k) / k));
            for i in 0..lanes {
                let lane = self.micro.graph().link(link).lanes[i];
                self.micro.set_boundary(lane, leader);
            }
        }
    }

    /// Advances one micro step, and a meso step first when one falls due. While micro runs,
    /// each micro step also works out its share of the next meso step ahead of it, on a thread
    /// of its own while micro steps, so that the meso step's work is spread over the micro steps
    /// between; with the lens empty, frames carry whole meso steps, which run on the machine's
    /// cores at once.
    pub fn step(&mut self) {
        let rears = self.steps.is_multiple_of(self.ratio).then(|| self.step_meso());
        self.spawn(rears);
        self.carry_on();
        if self.open {
            // Micro's step reads nothing of meso's, and what micro hands meso after it marks the
            // links it changes to be worked out again, so the two run at once.
            let (micro, meso) = (&mut self.micro, &mut self.meso);
            let (part, parts) = ((self.steps % self.ratio) as usize, self.ratio as usize);
            if meso.graph().link_count() < OVERLAP_LINKS {
                meso.work_ahead(part, parts);
                micro.step();
            } else {
                std::thread::scope(|s| {
                    s.spawn(|| meso.work_ahead(part, parts));
                    micro.step();
                });
            }
        } else {
            self.micro.step();
        }
        for h in self.micro.take_handoffs() {
            let link = self.micro.graph().lane(h.lane).link;
            self.meso.hand_in(link, 1.0);
        }
        // A vehicle that missed its turn goes on from where it went, if it is still in the lens.
        let misses = self.micro.take_misses();
        let now = self.micro.time();
        while self.misses.front().is_some_and(|m| m.t < now - MISSES_KEPT) {
            self.misses.pop_front();
        }
        self.misses.extend(misses.iter().copied());
        for m in misses {
            let link = self.micro.graph().lane(m.lane).link;
            let here = self.micro.vehicle(m.vehicle).is_some_and(|v| v.lane == m.lane);
            if here && self.inside[link.0] && !self.meso.movements(link).is_empty() {
                if let Some((path, ends)) = self.route(link, true, &[m.lane], |_, _| 0) {
                    self.micro.extend_route(m.vehicle, &path[1..]);
                    if ends {
                        self.leaving.insert(m.vehicle);
                    } else {
                        self.leaving.remove(&m.vehicle);
                    }
                }
            }
        }
        if !self.leaving.is_empty() && self.steps.is_multiple_of(self.ratio) {
            let micro = &self.micro;
            self.leaving.retain(|&id| micro.vehicle(id).is_some());
        }
        self.steps += 1;
        self.vehicle_seconds += self.in_city() * self.micro.dt();
    }

    /// Carries on each path that ends on a link inside the lens with a way on, once less than
    /// ROUTE_LEFT lookaheads of it are left ahead of its vehicle, until ROUTE_AHEAD are. The
    /// lanes of its links from the one after next, or after the line it is stopping at, are
    /// chosen again with those of the links drawn on, so that it comes to each on a lane that
    /// leads on, as it would on a route drawn whole.
    fn carry_on(&mut self) {
        let g = self.micro.graph();
        let (left, far) = (ROUTE_LEFT * self.micro.lookahead(), ROUTE_AHEAD * self.micro.lookahead());
        // Each vehicle to carry on, the lane of its path to choose again from, and the distance
        // to that lane's end.
        let short: Vec<(u64, usize, f64)> = self
            .micro
            .vehicles()
            .iter()
            .filter_map(|v| {
                let Route::Path(path) = v.route() else { return None };
                let link = g.lane(*path.last().unwrap()).link;
                if !self.inside[link.0] || self.ways[link.0].is_empty() || self.leaving.contains(&v.id) {
                    return None;
                }
                let held = v.stopping_for().and_then(|l| path[v.leg()..].iter().position(|&p| p == l)).map_or(0, |p| v.leg() + p + 1);
                let k = (v.leg() + 2).max(held).min(path.len() - 1);
                let to = |j: usize| g.lane_length(v.lane) - v.s + path[v.leg() + 1..=j].iter().map(|&l| g.lane_length(l)).sum::<f64>();
                (to(path.len() - 1) < left).then(|| (v.id, k, to(k)))
            })
            .collect();
        for (id, k, end) in short {
            let g = self.micro.graph();
            let veh = self.micro.vehicle(id).unwrap();
            let Route::Path(path) = veh.route() else { unreachable!() };
            let (lane, link) = (path[k], g.lane(path[k]).link);
            let through: Vec<LinkId> = path[k + 1..].iter().map(|&l| g.lane(l).link).collect();
            // On the last lane of its path, it carries on from there; else from any lane the
            // way from the lane before enters, the fewest lane changes from it, then the nearest
            // the one it had.
            let on_last = k == veh.leg();
            let before = path[k.saturating_sub(1)];
            let from: Vec<LaneId> = if on_last {
                vec![lane]
            } else {
                self.ways[g.lane(before).link.0].iter().find(|w| w.1 == link).map_or_else(Vec::new, |w| w.2.clone())
            };
            let at = g.lane(lane).index;
            let keep = |me: &Self, start: &[LaneId]| {
                let g = me.micro.graph();
                let index = g.lane(before).index;
                let changes = |l: LaneId| {
                    g.link_of(before)
                        .lanes
                        .iter()
                        .filter(|&&m| g.successors(m).contains(&l))
                        .map(|&m| g.lane(m).index.abs_diff(index))
                        .min()
                        .unwrap_or(usize::MAX)
                };
                (0..start.len()).min_by_key(|&i| (changes(start[i]), g.lane(start[i]).index.abs_diff(at))).unwrap()
            };
            // Its draws carry on from the last link of its path, where none has been drawn yet.
            if let Some((new, ends)) = self.route_for(far - end, link, true, &through, &from, keep) {
                if on_last {
                    self.micro.extend_route(id, &new[1..]);
                } else {
                    self.micro.redraw_route(id, k, &new);
                }
                if ends {
                    self.leaving.insert(id);
                }
            }
        }
    }

    /// Offers each held link room for what micro could take at its start in a meso step, less
    /// the vehicles already due to spawn there; runs meso; collects what it sent into the lens.
    /// Returns the rears of the last vehicles on each lane, as [`Lens::spawn`] reads them, found
    /// in the same pass as those near each link's start.
    fn step_meso(&mut self) -> Vec<f64> {
        let dt = self.meso.dt();
        // The vehicles within a cell of each inside link's start, counted in one pass.
        let mut near = vec![0usize; self.inside.len()];
        let mut rears = vec![f64::INFINITY; self.micro.graph().lane_count()];
        for v in self.micro.vehicles() {
            rears[v.lane.0] = rears[v.lane.0].min(v.s - v.driver().length);
            let link = self.micro.graph().lane(v.lane).link;
            if self.inside[link.0] && v.s < self.meso.cell_length(link) {
                near[link.0] += 1;
            }
        }
        for (l, near) in near.into_iter().enumerate() {
            if !self.inside[l] {
                continue;
            }
            let link = LinkId(l);
            let reach = self.meso.cell_length(link);
            let lanes = &self.micro.graph().link(link).lanes;
            let k = near as f64 / (reach * lanes.len() as f64);
            // A vehicle spawns once half of it is pending, so only those count against room.
            let room = lanes.len() as f64 * self.meso.link_flow_density(link).supply(k) * dt - self.pending[l].round().max(0.0);
            self.meso.set_room(link, room);
        }
        self.meso.step();
        for l in 0..self.inside.len() {
            if !self.inside[l] {
                continue;
            }
            let (n, k) = self.meso.take_arrivals(LinkId(l));
            if n > 0.0 {
                let before = self.pending[l].max(0.0);
                self.from_density[l] = (before * self.from_density[l] + n * k) / (before + n);
                self.from_speed[l] = f64::NAN;
                self.pending[l] += n;
            }
        }
        self.set_boundaries();
        rears
    }

    /// Spawns at most one vehicle per held link once at least half a vehicle is pending, on the
    /// start lane with the most room among those with room that its route can use without a
    /// lane change, or else among all with room, if micro has room there. Spawning
    /// at a half rather than a whole puts a vehicle in micro when the middle of its meso count
    /// has arrived, not its end, which would hold every vehicle half a headway at the cordon;
    /// so up to half a vehicle may be owed. `rears` are those of the last vehicles on each lane,
    /// if found already since micro last moved.
    fn spawn(&mut self, rears: Option<Vec<f64>>) {
        let p = *self.micro.idm();
        // The rear of the last vehicle on each lane, from the lane's start, found once: a spawn
        // on one link's lanes changes no other link's.
        let mut rears = rears.unwrap_or_default();
        for l in 0..self.inside.len() {
            if !self.inside[l] || self.pending[l] < 0.5 {
                continue;
            }
            if rears.is_empty() {
                rears = vec![f64::INFINITY; self.micro.graph().lane_count()];
                for v in self.micro.vehicles() {
                    rears[v.lane.0] = rears[v.lane.0].min(v.s - v.driver().length);
                }
            }
            let link = LinkId(l);
            let lanes = self.micro.graph().link(link).lanes.clone();
            let rear = |lane: LaneId| rears[lane.0];
            let free: Vec<LaneId> = lanes.iter().copied().filter(|&lane| rear(lane) > p.s0).collect();
            if self.from_speed[l].is_nan() {
                self.from_speed[l] = spawn_speed(&self.micro.link_idm(link), self.from_density[l]);
            }
            let v = self.from_speed[l];
            // A vehicle enters no faster than v, so where every free lane is crowded at v no insert
            // can succeed. Its route's links are drawn all the same, as the draws move the run's
            // random numbers on, but no lanes are chosen for them.
            if !free.is_empty() && free.iter().all(|&lane| self.micro.crowded(lane, v)) {
                self.draw_ways(ROUTE_AHEAD * self.micro.lookahead(), link, true, &[]);
                continue;
            }
            let Some((path, ends)) =
                self.route(link, true, &free, |_, ls| (0..ls.len()).max_by(|&a, &b| rear(ls[a]).total_cmp(&rear(ls[b]))).unwrap())
            else {
                continue;
            };
            let (heavy, q) = self.next_driver(link);
            if let Some(id) = self.micro.insert_as(path[0], Route::Path(path), v, q) {
                self.pending[l] -= 1.0;
                self.entered_on(link, heavy, id);
                if ends {
                    self.leaving.insert(id);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idm::IdmParams;
    use crate::meso::{FlowDensity, Source};
    use crate::micro::{StopDecision, StopLine};
    use crate::network::LaneGraph;

    const P: IdmParams = IdmParams { v0: 19.99, t: 1.114, a: 3.814, b: 1.086, delta: 4.0, s0: 2.983, s1: 0.0, length: 5.0 };

    /// A straight road of `n` links of 200 m and `lanes` lanes, as a lens with nothing inside,
    /// fed at `headway` onto its first link; and its links.
    fn road(n: usize, lanes: usize, headway: f64) -> (Lens, Vec<LinkId>) {
        let mut g = LaneGraph::new();
        let js: Vec<_> = (0..=n).map(|i| g.add_junction([i as f64 * 200.0, 0.0])).collect();
        let links: Vec<LinkId> = js.windows(2).map(|w| g.add_link(w[0], w[1], 200.0, lanes)).collect();
        for w in links.windows(2) {
            let (a, b) = (g.link(w[0]).lanes.clone(), g.link(w[1]).lanes.clone());
            for (x, y) in a.into_iter().zip(b) {
                g.connect(x, y);
            }
        }
        let micro = MicroSim::new(g.clone(), P, 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        let mut meso = MesoSim::new(g, FlowDensity::from_idm(&P), 1.0);
        for w in links.windows(2) {
            meso.set_turns(w[0], &[(w[1], 1.0)]);
        }
        meso.add_source(Source { link: links[0], headway, start: 0.0 });
        (Lens::new(micro, meso, 1), links)
    }

    fn only(n: usize, inside: &[usize]) -> Vec<bool> {
        (0..n).map(|l| inside.contains(&l)).collect()
    }

    fn conserved(lens: &Lens) {
        let gap = lens.entered() - lens.exited() - lens.in_city();
        assert!(gap.abs() < 1e-6, "entered {:.3}, exited {:.3}, in the city {:.3}", lens.entered(), lens.exited(), lens.in_city());
    }

    fn run(lens: &mut Lens, t: f64) {
        while lens.time() + 1e-9 < t {
            lens.step();
            conserved(lens);
        }
    }

    #[test]
    fn a_link_s_heavy_share_of_those_entering_micro_are_heavy() {
        let (mut lens, links) = road(6, 1, 4.0);
        let truck = IdmParams { v0: P.v0 * 2.0 / 3.0, length: 12.0, ..P };
        let mut shares = vec![0.0; 6];
        shares[1] = 0.25;
        lens.set_heavy(truck, &shares);
        lens.set_inside(&only(6, &[1, 2, 3, 4]));
        run(&mut lens, 1800.0);
        let log = lens.micro().log();
        assert!(log.inserted > 100, "{} entered", log.inserted);
        // Every vehicle drives the whole of link 2, so its metres split as the vehicles do.
        let share = log.heavy_link_metres[links[2].0] / log.link_metres[links[2].0];
        assert!((share - 0.25).abs() < 0.02, "{share:.3} of link 2's metres were heavy");
        assert!(log.heavy_link_metres.iter().zip(&log.link_metres).all(|(h, m)| *h >= 0.0 && h <= m));
        for v in lens.micro().vehicles() {
            assert_eq!(v.heavy(), v.driver().length == 12.0);
        }
    }

    #[test]
    fn a_route_drawn_short_of_the_cordon_is_carried_on_to_it() {
        // 40 links of 200 m inside, more than a route is drawn ahead and a lookahead, about
        // 1.2 km, beyond.
        let (mut lens, _) = road(42, 1, 4.0);
        lens.set_inside(&only(42, &(1..41).collect::<Vec<_>>()));
        let far = ROUTE_AHEAD * lens.micro().lookahead();
        assert!(40.0 * 200.0 > far + lens.micro().lookahead());
        while lens.time() < 900.0 {
            lens.step();
            conserved(&lens);
            // No vehicle knows its way more than its route is drawn ahead, and a link.
            for v in lens.micro().vehicles() {
                let Route::Path(path) = v.route() else { panic!("a lens vehicle follows a path") };
                let ahead: f64 = path[v.leg() + 1..].iter().map(|&l| lens.micro().graph().lane_length(l)).sum();
                assert!(ahead <= far + 200.0, "{ahead:.0} m ahead");
            }
        }
        // Yet each that left reached the far cordon, 8 km on, rather than the end of its path.
        let log = lens.micro().log();
        assert!(log.handed_off > 100 && log.exited == 0, "{} handed off, {} exited", log.handed_off, log.exited);
        assert!(log.legs.iter().all(|l| (l.metres - 8000.0).abs() < 1e-6));
    }

    #[test]
    fn a_turn_drawn_as_a_route_is_carried_on_is_taken() {
        // Twenty two-lane links of 200 m, then twenty of 40 m to a fork, then a one-lane branch
        // from each lane and a link beyond each. The fork lies past where a route from the
        // first link is drawn, so its turn is drawn as each route is carried on, and the lanes
        // ahead are chosen again to lead to it.
        let mut g = LaneGraph::new();
        let at: Vec<f64> = (0..=40).map(|i| if i <= 20 { i as f64 * 200.0 } else { 4000.0 + (i - 20) as f64 * 40.0 }).collect();
        let js: Vec<_> = at.iter().map(|&x| g.add_junction([x, 0.0])).collect();
        let road: Vec<LinkId> = js.windows(2).zip(at.windows(2)).map(|(j, x)| g.add_link(j[0], j[1], x[1] - x[0], 2)).collect();
        let ends: Vec<_> =
            (0..4).map(|i| g.add_junction([5000.0 + 200.0 * (i / 2) as f64, if i % 2 == 0 { -150.0 } else { 150.0 }])).collect();
        let (right, left) = (g.add_link(js[40], ends[0], 200.0, 1), g.add_link(js[40], ends[1], 200.0, 1));
        let (beyond_right, beyond_left) = (g.add_link(ends[0], ends[2], 200.0, 1), g.add_link(ends[1], ends[3], 200.0, 1));
        for w in road.windows(2) {
            for (x, y) in g.link(w[0]).lanes.clone().into_iter().zip(g.link(w[1]).lanes.clone()) {
                g.connect(x, y);
            }
        }
        let fork = g.link(road[39]).lanes.clone();
        g.connect(fork[0], g.link(right).lanes[0]);
        g.connect(fork[1], g.link(left).lanes[0]);
        g.connect(g.link(right).lanes[0], g.link(beyond_right).lanes[0]);
        g.connect(g.link(left).lanes[0], g.link(beyond_left).lanes[0]);
        let mut micro = MicroSim::new(g.clone(), P, 0.05, StopDecision { reaction: 1.0, deceleration: 3.07 });
        micro.set_lane_changes(crate::micro::Mobil { politeness: 0.5, b_safe: 4.0, threshold: 0.1, keep_right: None });
        micro.set_route_lane_changes();
        let mut meso = MesoSim::new(g, FlowDensity::from_idm(&P), 1.0);
        for w in road.windows(2) {
            meso.set_turns(w[0], &[(w[1], 1.0)]);
        }
        meso.set_turns(road[39], &[(right, 0.5), (left, 0.5)]);
        meso.set_turns(right, &[(beyond_right, 1.0)]);
        meso.set_turns(left, &[(beyond_left, 1.0)]);
        meso.add_source(Source { link: road[0], headway: 6.0, start: 0.0 });
        let mut lens = Lens::new(micro, meso, 1);
        assert!(20.0 * 200.0 > ROUTE_AHEAD * lens.micro().lookahead() + 200.0);
        let n = road.len() + 4;
        lens.set_inside(&(0..n).map(|l| l != road[0].0 && l != beyond_right.0 && l != beyond_left.0).collect::<Vec<_>>());
        run(&mut lens, 900.0);
        let log = lens.micro().log();
        assert!(log.handed_off > 80 && log.missed == 0, "{} handed off, {} missed", log.handed_off, log.missed);
        let on = |l: LinkId| log.link_metres[l.0];
        assert!(
            on(right) > 0.3 * (on(right) + on(left)) && on(left) > 0.3 * (on(right) + on(left)),
            "{:.0} m right, {:.0} m left",
            on(right),
            on(left)
        );
    }

    #[test]
    fn meso_sees_a_crossing_in_use_only_with_its_walker_holds_on() {
        let (mut lens, links) = road(2, 1, 2.0);
        lens.set_crossing_in_use(links[0], true, true);
        assert!(lens.micro().crossing_walked(links[0], true) && !lens.meso().crossing_walked(links[0], true));
        lens.set_meso_walker_holds(true);
        lens.set_crossing_in_use(links[1], false, true);
        assert!(lens.micro().crossing_walked(links[1], false) && lens.meso().crossing_walked(links[1], false));
        lens.set_meso_walker_holds(false);
        assert!(!lens.meso().crossing_walked(links[1], false) && lens.micro().crossing_walked(links[1], false));
    }

    #[test]
    fn traffic_crosses_the_lens_and_is_conserved() {
        let (mut lens, links) = road(3, 1, 4.0);
        lens.set_inside(&only(3, &[1]));
        run(&mut lens, 600.0);
        let micro = lens.micro().log();
        // About three are inside at a time.
        assert!(micro.inserted > 130 && micro.handed_off + 4 >= micro.inserted, "{micro:?}");
        assert!(micro.min_gap > 0.0 && micro.exited == 0);
        // What meso fed in left at the far end.
        assert!(lens.exited() > 130.0, "{:.1} exited", lens.exited());
        assert!(lens.meso().link_vehicles(links[1]) == 0.0);
    }

    #[test]
    fn a_lens_started_later_runs_as_one_started_at_zero() {
        let (mut from_zero, _) = road(3, 1, 4.0);
        let (mut later, _) = road(3, 1, 4.0);
        // Partway through a meso step, which meso has run already.
        later.start_at(12345);
        assert!((later.time() - 617.25).abs() < 1e-9 && later.meso().time() == 618.0);
        for lens in [&mut from_zero, &mut later] {
            lens.set_inside(&only(3, &[1]));
        }
        run(&mut from_zero, 600.0);
        run(&mut later, 617.25 + 600.0);
        let (a, b) = (from_zero.exited(), later.exited());
        assert!(a > 130.0 && (a - b).abs() <= 2.0, "{a:.1} left from zero, {b:.1} later");
    }

    #[test]
    fn light_traffic_takes_about_as_long_with_the_lens_as_without() {
        let time_in = |inside: &[usize]| {
            let (mut lens, _) = road(3, 1, 10.0);
            lens.set_inside(&only(3, inside));
            run(&mut lens, 900.0);
            lens.vehicle_seconds() / lens.entered()
        };
        let (meso, lensed) = (time_in(&[]), time_in(&[1]));
        // 600 m at v0 is 30 s.
        assert!((meso / 30.0 - 1.0).abs() < 0.1, "meso {meso:.1} s");
        // Each crossing of the cordon waits on the other tier's clock: a vehicle handed back
        // waits for the next meso step, and one meso sends in waits to be whole enough to
        // spawn. That costs up to about a meso step a crossing, and a trip through the lens
        // crosses twice; the slack is the engine's discretisation, not a model value.
        assert!(lensed >= meso && lensed - meso < 3.0, "meso {meso:.1} s, with the lens {lensed:.1} s");
    }

    #[test]
    fn a_queue_beyond_the_lens_spills_back_through_it() {
        let (mut lens, links) = road(4, 1, 2.0);
        // The third link's end is red throughout, so it fills, then the lens behind it.
        let lane = lens.meso.graph().link(links[2]).lanes[0];
        lens.meso.add_stop_line(StopLine { lane, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 0.0, amber: 0.0, hold: None });
        lens.set_inside(&only(4, &[1]));
        run(&mut lens, 900.0);
        // Nothing leaves; the lens is full and standing, and the queue reaches the first link.
        assert_eq!(lens.exited(), 0.0);
        let micro = lens.micro();
        let jam = 200.0 / (P.length + P.s0);
        assert!(micro.vehicles().len() as f64 > 0.8 * jam, "{} in the lens", micro.vehicles().len());
        assert!(micro.vehicles().iter().all(|v| v.v < 0.5));
        // None was handed into the full link beyond.
        assert!(lens.meso().handed_back() < 1.0, "{:.1} handed back", lens.meso().handed_back());
        assert!(micro.log().min_gap > 0.0, "min gap {}", micro.log().min_gap);
        assert!(lens.meso().densities(links[0]).last().unwrap() > &lens.meso().flow_density().critical());
    }

    #[test]
    fn moving_the_lens_keeps_every_vehicle() {
        let (mut lens, links) = road(4, 2, 2.5);
        run(&mut lens, 120.0);
        let mut picks = [vec![1, 2], vec![2, 3], vec![], vec![0, 1, 2, 3], vec![3]].into_iter().cycle();
        for _ in 0..12 {
            let before = lens.in_city();
            lens.set_inside(&only(4, &picks.next().unwrap()));
            assert!((lens.in_city() - before).abs() < 1e-6, "{before:.3} before, {:.3} after", lens.in_city());
            let t = lens.time() + 40.0;
            run(&mut lens, t);
        }
        assert!(lens.micro().log().min_gap > 0.0);
        assert!(lens.exited() > 100.0);
        assert!(links.iter().all(|&l| lens.is_inside(l) == lens.meso().is_held(l)));
    }

    #[test]
    fn a_vehicle_brought_in_just_after_its_line_turns_red_stops_at_it() {
        let (mut lens, links) = road(3, 2, 1.5);
        // Green for the first half of each minute, then red.
        for lane in lens.micro.graph().link(links[1]).lanes.clone() {
            let line = StopLine { lane, cycle: 60.0, offset: 0.0, green_start: 0.0, green_end: 30.0, amber: 0.0, hold: None };
            lens.micro.add_stop_line(line);
            lens.meso.add_stop_line(line);
        }
        // The lens comes in just after each red begins, when meso's last cell is still moving,
        // and leaves before the next green.
        for cycle in 0..20 {
            let t = 60.0 * cycle as f64;
            run(&mut lens, t + 30.0 + 0.25 * cycle as f64);
            lens.set_inside(&only(3, &[1]));
            run(&mut lens, t + 59.0);
            lens.set_inside(&only(3, &[]));
        }
        let log = lens.micro().log();
        assert!(log.inserted > 20, "{} brought in", log.inserted);
        assert!(!log.crossings.iter().any(|c| c.on_red), "someone crossed on red");
    }

    #[test]
    fn a_sink_takes_its_share_off_in_micro_as_in_meso() {
        let mut runs = Vec::new();
        for share in [None, Some(0.0), Some(0.5)] {
            let (mut lens, links) = road(6, 1, 4.0);
            if let Some(share) = share {
                lens.meso.add_sink(links[2]);
                lens.meso.set_sink(links[2], share);
            }
            lens.set_inside(&only(6, &[1, 2, 3, 4]));
            run(&mut lens, 1800.0);
            runs.push((lens.micro().log().exited, lens.micro().log().handed_off, lens.micro().log().inserted));
        }
        assert_eq!(runs[0], runs[1], "a sink none leave draws as no sink does");
        assert_eq!(runs[0].0, 0, "with no sink, every vehicle is handed back");
        let (left, on, _) = runs[2];
        let r = left as f64 / (left + on) as f64;
        assert!((r - 0.5).abs() < 0.08, "{left} left at the sink and {on} went on");
    }
}
