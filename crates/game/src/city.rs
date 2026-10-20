//! The starter city: a grid of two-way streets with a fixed-time signal at every junction,
//! built from `starter-city.toml`. Its values are level content, not model values.
//!
//! The city drives on the right, so the turn across oncoming traffic is the left. Every approach
//! to a junction has a left-turn lane outside its through lanes, and left turns go only on their
//! own arrow while oncoming traffic is held: protected-only phasing, so no driver judges a gap
//! in oncoming traffic. Right turns go from the kerb lane on the through green, and never on
//! red. Plan positions are drawn with y up.

use serde::Deserialize;
use sim_core::assign::Trips;
use sim_core::meso::{self, MesoSim};
use sim_core::micro::{MicroSim, Route, Source, StopLine};
use sim_core::network::{JunctionId, LaneGraph, LaneId, LinkId};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarterCity {
    pub grid: Grid,
    pub signals: Signals,
    pub demand: Demand,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grid {
    pub columns: usize,
    pub rows: usize,
    pub block: f64,
    pub edge: f64,
    /// Through lanes in each direction; an approach to a junction has a left-turn lane besides.
    pub lanes: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signals {
    pub cycle: f64,
    pub left_arrow: f64,
    pub east_west_green: f64,
    pub amber: f64,
    pub all_red: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demand {
    /// In the day's busiest hour; other hours scale by the game's demand profile.
    pub headway: f64,
    pub turn_headway: f64,
    /// The hour of the day the game starts, from midnight.
    pub starts_at: f64,
}

/// The four phases of every junction's plan, in the order they run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    EastWestLeft,
    EastWest,
    NorthSouthLeft,
    NorthSouth,
}

impl Signals {
    /// When `phase` is green in the cycle, s: start and end. Each phase is followed by its
    /// amber and all-red, and north–south through takes what the cycle has left.
    pub fn green(&self, phase: Phase) -> (f64, f64) {
        let (l, g, c) = (self.left_arrow, self.east_west_green, self.amber + self.all_red);
        match phase {
            Phase::EastWestLeft => (0.0, l),
            Phase::EastWest => (l + c, l + c + g),
            Phase::NorthSouthLeft => (l + g + 2.0 * c, 2.0 * l + g + 2.0 * c),
            Phase::NorthSouth => (2.0 * l + g + 3.0 * c, self.cycle - c),
        }
    }
}

/// One direction of one street, from the city's edge to the opposite edge.
struct Street {
    links: Vec<LinkId>,
}

/// The city laid out, before any tier runs on it.
struct Plan {
    graph: LaneGraph,
    lines: Vec<StopLine>,
    /// Each stream's path from the edge, its headway and its start.
    streams: Vec<(Vec<LaneId>, f64, f64)>,
    conflicts: Vec<(LaneId, LaneId)>,
}

/// The unit step a link takes across the plan, from its start to its end.
fn heading(g: &LaneGraph, link: LinkId) -> [i32; 2] {
    let (a, b) = (g.junction(g.link(link).from).position, g.junction(g.link(link).to).position);
    let sign = |d: f64| (d > 0.0) as i32 - (d < 0.0) as i32;
    [sign(b[0] - a[0]), sign(b[1] - a[1])]
}

impl StarterCity {
    pub fn parse(text: &str) -> Result<Self, String> {
        let city: StarterCity = toml::from_str(text).map_err(|e| e.to_string())?;
        let s = &city.signals;
        if s.amber < 0.0 || s.all_red < 0.0 {
            return Err("signals: amber and all-red are at least 0".into());
        }
        if s.left_arrow <= 0.0 || s.east_west_green <= 0.0 {
            return Err("signals: the left arrow and the east–west green must be positive".into());
        }
        if 2.0 * s.left_arrow + s.east_west_green + 4.0 * (s.amber + s.all_red) >= s.cycle {
            return Err(format!("signals: a {} s cycle leaves no north–south green", s.cycle));
        }
        let g = &city.grid;
        if g.columns == 0 || g.rows == 0 || g.lanes == 0 || g.block <= 0.0 || g.edge <= 0.0 {
            return Err("grid: every count and length must be positive".into());
        }
        if city.demand.headway <= 0.0 || city.demand.turn_headway <= 0.0 {
            return Err("demand: headways must be positive".into());
        }
        if !(0.0..24.0).contains(&city.demand.starts_at) {
            return Err("demand: the game starts at an hour from 0 to 24".into());
        }
        Ok(city)
    }

    /// The phase that serves `lane`, on an approach to a junction: its street's direction, and
    /// whether it is the left-turn lane.
    pub fn phase_of(&self, graph: &LaneGraph, lane: LaneId) -> Phase {
        let east_west = heading(graph, graph.lane(lane).link)[1] == 0;
        let left = graph.lane(lane).index == self.grid.lanes;
        match (east_west, left) {
            (true, true) => Phase::EastWestLeft,
            (true, false) => Phase::EastWest,
            (false, true) => Phase::NorthSouthLeft,
            (false, false) => Phase::NorthSouth,
        }
    }

    /// Lays the city out on a lane graph.
    ///
    /// Through lanes run straight on through every junction. On each link into a junction, a
    /// left-turn lane lies outside them, entered from the inner through lane at the junction
    /// before, or from the city's edge; it runs the whole block. A left turn goes from that lane
    /// to the inner through lane of the street to the left, and a right turn from the kerb lane
    /// to the kerb lane of the street to the right. Every lane into a junction has its phase's
    /// signal.
    ///
    /// Each through lane is fed at the city's edge at the demand headway, every vehicle going
    /// straight across. Each street direction also feeds, for each junction it crosses, one
    /// stream turning left there and one turning right, at the turn headway, the streams'
    /// starts spread over it; a turned vehicle goes straight on to the edge.
    ///
    /// Inside a junction, the paths from two approach lanes cross or merge unless they come
    /// from the same approach or go on the same phase, and each such pair is a conflict point.
    /// Opposing through lanes pass side by side, and so do opposing left turns.
    fn plan(&self) -> Plan {
        let Grid { columns, rows, block, edge, lanes } = self.grid;
        let mut g = LaneGraph::new();
        let width = 2.0 * edge + (columns - 1) as f64 * block;
        let height = 2.0 * edge + (rows - 1) as f64 * block;
        let inner: Vec<Vec<JunctionId>> =
            (0..rows).map(|r| (0..columns).map(|c| g.add_junction([edge + c as f64 * block, edge + r as f64 * block])).collect()).collect();
        let mut chains: Vec<Vec<JunctionId>> = Vec::new();
        for (r, row) in inner.iter().enumerate() {
            let y = edge + r as f64 * block;
            let mut chain = vec![g.add_junction([0.0, y])];
            chain.extend(row);
            chain.push(g.add_junction([width, y]));
            chains.push(chain);
        }
        for c in 0..columns {
            let x = edge + c as f64 * block;
            let mut chain = vec![g.add_junction([x, 0.0])];
            chain.extend(inner.iter().map(|row| row[c]));
            chain.push(g.add_junction([x, height]));
            chains.push(chain);
        }
        let mut signalled = vec![false; g.junction_count()];
        for j in inner.iter().flatten() {
            signalled[j.0] = true;
        }

        let mut streets = Vec::new();
        for chain in chains {
            for nodes in [chain.clone(), chain.into_iter().rev().collect::<Vec<_>>()] {
                let links: Vec<LinkId> = nodes
                    .windows(2)
                    .map(|w| {
                        let (a, b) = (g.junction(w[0]).position, g.junction(w[1]).position);
                        let n = if signalled[w[1].0] { lanes + 1 } else { lanes };
                        g.add_link(w[0], w[1], (b[0] - a[0]).abs() + (b[1] - a[1]).abs(), n)
                    })
                    .collect();
                streets.push(Street { links });
            }
        }
        // Who leaves each junction, by heading: the street and the link's place on it.
        let mut leaving = vec![Vec::new(); g.junction_count()];
        for (s, street) in streets.iter().enumerate() {
            for (k, &link) in street.links.iter().enumerate() {
                leaving[g.link(link).from.0].push((heading(&g, link), s, k));
            }
        }
        let leaves = |j: JunctionId, h: [i32; 2]| {
            let &(_, s, k) = leaving[j.0].iter().find(|l| l.0 == h).expect("every junction inside the grid has four legs");
            (s, k)
        };
        // The streets to the left and to the right out of the junction `link` ends at.
        let turns = |g: &LaneGraph, link: LinkId| {
            let [x, y] = heading(g, link);
            let j = g.link(link).to;
            (leaves(j, [-y, x]), leaves(j, [y, -x]))
        };
        for street in &streets {
            for w in street.links.windows(2) {
                let (into, out) = (g.link(w[0]).lanes.clone(), g.link(w[1]).lanes.clone());
                for i in 0..lanes {
                    g.connect(into[i], out[i]);
                }
                if let Some(&pocket) = out.get(lanes) {
                    g.connect(into[lanes - 1], pocket);
                }
            }
        }
        for street in &streets {
            for &link in &street.links[..street.links.len() - 1] {
                let ((ls, lk), (rs, rk)) = turns(&g, link);
                let into = g.link(link).lanes.clone();
                g.connect(into[lanes], g.link(streets[ls].links[lk]).lanes[lanes - 1]);
                g.connect(into[0], g.link(streets[rs].links[rk]).lanes[0]);
            }
        }

        let (cycle, amber) = (self.signals.cycle, self.signals.amber);
        let mut lines = Vec::new();
        // The lanes into each junction, with the link they are on and their phase.
        let mut into = vec![Vec::new(); g.junction_count()];
        for street in &streets {
            for &link in &street.links[..street.links.len() - 1] {
                for &lane in &g.link(link).lanes {
                    let phase = self.phase_of(&g, lane);
                    let (green_start, green_end) = self.signals.green(phase);
                    lines.push(StopLine { lane, cycle, offset: 0.0, green_start, green_end, amber });
                    into[g.link(link).to.0].push((lane, link, phase));
                }
            }
        }

        // The lanes of street `s` on lane `i`, from its `k`th link to the edge.
        let onward = |g: &LaneGraph, s: usize, k: usize, i: usize| -> Vec<LaneId> {
            streets[s].links[k..].iter().map(|&l| g.link(l).lanes[i]).collect()
        };
        let mut sources = Vec::new();
        let (through, turning) = (self.demand.headway, self.demand.turn_headway);
        for (s, street) in streets.iter().enumerate() {
            for i in 0..lanes {
                sources.push((onward(&g, s, 0, i), None));
            }
            for (k, &link) in street.links[..street.links.len() - 1].iter().enumerate() {
                let ((ls, lk), (rs, rk)) = turns(&g, link);
                let mut left: Vec<LaneId> = street.links[..k].iter().map(|&l| g.link(l).lanes[lanes - 1]).collect();
                left.push(g.link(link).lanes[lanes]);
                left.extend(onward(&g, ls, lk, lanes - 1));
                let mut right = onward(&g, s, 0, 0)[..=k].to_vec();
                right.extend(onward(&g, rs, rk, 0));
                sources.push((left, Some(turning)));
                sources.push((right, Some(turning)));
            }
        }

        // The turning streams start spread evenly over one turn headway, so they do not all
        // come at once.
        let count = sources.iter().filter(|s| s.1.is_some()).count() as f64;
        let mut n = 0.0;
        let streams = sources
            .into_iter()
            .map(|(path, turn)| match turn {
                Some(h) => {
                    n += 1.0;
                    (path, h, h * (n - 1.0) / count)
                }
                None => (path, through, 0.0),
            })
            .collect();
        let mut conflicts = Vec::new();
        for lanes in into {
            for (n, &(a, la, pa)) in lanes.iter().enumerate() {
                for &(b, lb, pb) in &lanes[n + 1..] {
                    if la != lb && pa != pb {
                        conflicts.push((a, b));
                    }
                }
            }
        }
        Plan { graph: g, lines, streams, conflicts }
    }

    /// The city in `build`'s micro simulation: its lines, each stream as a source of vehicles
    /// on its path, and its conflict points.
    pub fn build(&self, build: impl FnOnce(LaneGraph) -> MicroSim) -> MicroSim {
        let plan = self.plan();
        let mut sim = self.build_streets(build);
        for (path, headway, start) in plan.streams {
            sim.add_source(Source { lane: path[0], headway, start, route: Route::Path(path) });
        }
        sim
    }

    /// The city's streets in `build`'s micro simulation, with its lines and conflict points
    /// and no sources: for the lens, where vehicles come in from meso.
    pub fn build_streets(&self, build: impl FnOnce(LaneGraph) -> MicroSim) -> MicroSim {
        let plan = self.plan();
        let mut sim = build(plan.graph);
        for line in plan.lines {
            sim.add_stop_line(line);
        }
        for (a, b) in plan.conflicts {
            sim.add_conflict(a, b);
        }
        sim
    }

    /// The city's demand in its busiest hour as trips: each stream from the link it enters on
    /// to the link it leaves from, at one vehicle a headway.
    pub fn trips(&self) -> Vec<Trips> {
        let plan = self.plan();
        let link = |l: LaneId| plan.graph.lane(l).link;
        plan.streams
            .iter()
            .map(|(path, headway, _)| Trips { origin: link(path[0]), destination: link(*path.last().unwrap()), rate: 1.0 / headway })
            .collect()
    }

    /// The city in `build`'s meso simulation, on the same graph and lines. Each stream feeds
    /// its first link as a steady flow, and each link's turning shares are the streams' flows
    /// through it, so the meso city carries the micro city's demand. Conflict points belong to
    /// the micro tier and are not used.
    pub fn build_meso(&self, build: impl FnOnce(LaneGraph) -> MesoSim) -> MesoSim {
        let plan = self.plan();
        let links: Vec<Vec<LinkId>> = plan
            .streams
            .iter()
            .map(|(path, ..)| {
                let mut links: Vec<LinkId> = path.iter().map(|&l| plan.graph.lane(l).link).collect();
                links.dedup();
                links
            })
            .collect();
        let mut sim = build(plan.graph);
        for line in plan.lines {
            sim.add_stop_line(line);
        }
        let mut flows: Vec<Vec<(LinkId, f64)>> = vec![Vec::new(); sim.graph().link_count()];
        for (route, &(_, headway, start)) in links.iter().zip(&plan.streams) {
            sim.add_source(meso::Source { link: route[0], headway, start });
            for w in route.windows(2) {
                match flows[w[0].0].iter_mut().find(|f| f.0 == w[1]) {
                    Some(f) => f.1 += 1.0 / headway,
                    None => flows[w[0].0].push((w[1], 1.0 / headway)),
                }
            }
        }
        for (link, mut shares) in flows.into_iter().enumerate() {
            if shares.is_empty() {
                continue;
            }
            for m in sim.movements(LinkId(link)).to_vec() {
                if !shares.iter().any(|s| s.0 == m.to) {
                    shares.push((m.to, 0.0));
                }
            }
            sim.set_turns(LinkId(link), &shares);
        }
        sim
    }
}
