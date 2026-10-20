//! The starter city: a grid of two-way streets with a fixed-time signal at every junction,
//! built from `starter-city.toml`. Its values are level content, not model values.
//!
//! The city drives on the right, so the turn across oncoming traffic is the left. Every approach
//! to a junction has a left-turn lane outside its through lanes, and left turns go only on their
//! own arrow while oncoming traffic is held: protected-only phasing, so no driver judges a gap
//! in oncoming traffic. Right turns go from the kerb lane on the through green, and never on
//! red. Plan positions are drawn with y up.

use serde::Deserialize;
use sim_core::meso::{self, MesoSim};
use sim_core::micro::{MicroSim, StopLine};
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
    /// Seconds between vehicles on each lane of a gate, in the day's busiest hour; other hours
    /// scale by the game's demand profile.
    pub headway: f64,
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

/// Where one street meets the city's edge: the link vehicles enter on and the link they leave
/// by, and how many vehicles a second it sends in in the day's busiest hour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gate {
    pub entry: LinkId,
    pub exit: LinkId,
    pub rate: f64,
}

/// One direction of one street, from the city's edge to the opposite edge.
struct Street {
    links: Vec<LinkId>,
}

/// The city laid out, before any tier runs on it.
struct Plan {
    graph: LaneGraph,
    lines: Vec<StopLine>,
    gates: Vec<Gate>,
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
        if city.demand.headway <= 0.0 {
            return Err("demand: the headway must be positive".into());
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
    /// Each street meets the city's edge at a gate at either end, where vehicles enter on
    /// every through lane at the demand headway and leave by the other direction's lanes.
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

        // Streets come in pairs, one each way along a chain of junctions, so a street's
        // first link starts where its pair's last link ends.
        let rate = lanes as f64 / self.demand.headway;
        let gates =
            (0..streets.len()).map(|s| Gate { entry: streets[s].links[0], exit: *streets[s ^ 1].links.last().unwrap(), rate }).collect();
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
        Plan { graph: g, lines, gates, conflicts }
    }

    /// The city's streets in `build`'s micro simulation, with its lines and conflict points
    /// and no sources: vehicles come in from meso, through the lens.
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

    /// The city's gates, in the day's busiest hour.
    pub fn gates(&self) -> Vec<Gate> {
        self.plan().gates
    }

    /// The city in `build`'s meso simulation, on the same graph and lines, each gate feeding
    /// its entry link as a steady flow. Turning shares are left to whoever routes the city's
    /// trips. Conflict points belong to the micro tier and are not used.
    pub fn build_meso(&self, build: impl FnOnce(LaneGraph) -> MesoSim) -> MesoSim {
        let plan = self.plan();
        let mut sim = build(plan.graph);
        for line in plan.lines {
            sim.add_stop_line(line);
        }
        for gate in plan.gates {
            sim.add_source(meso::Source { link: gate.entry, headway: 1.0 / gate.rate, start: 0.0 });
        }
        sim
    }
}
