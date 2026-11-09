//! The starter city: a grid of two-way streets with a fixed-time signal at every junction,
//! built from `starter-city.toml`. Its values are level content, not model values.
//!
//! The city drives on the right, so the turn across oncoming traffic is the left. Every approach
//! to a junction has a left-turn lane outside its through lanes, and left turns go on their own
//! arrow while oncoming traffic is held. Where the level makes them permissive too, their green
//! runs on through their street's through green, and a driver turning then gives way to
//! oncoming traffic, by a gap acceptance the caller gives. Right turns go from the kerb lane on
//! the through green, and never on red. Plan positions are drawn with y up.

use serde::Deserialize;
use sim_core::meso::{self, MesoSim};
use sim_core::micro::{MicroSim, StopLine};
use sim_core::network::{JunctionId, LaneGraph, LaneId, LinkId};
use sim_core::trips::Intensity;
use sim_core::walkway::Walkway;
use sim_core::yielding::GapAcceptance;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarterCity {
    pub grid: Grid,
    pub signals: Signals,
    pub demand: Demand,
    /// The links closed to vehicles, which the game closes and the level does not: no trip
    /// starts or ends on one.
    #[serde(skip)]
    pub closed: Vec<LinkId>,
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
    /// Metres a lane takes across the plan. It sets how wide a street is to cross, and how far
    /// a street's traffic is from the buildings either side.
    pub lane_width: f64,
    /// Metres from a street's kerb to the buildings, on either side of every street.
    pub sidewalk: f64,
    /// Whether a turn may enter any through lane of the street it turns onto, not only the
    /// nearest, as a trial: off unless set, and the level does not set it. A gameplay default:
    /// traffic-design holds no rule for which lane a turn enters.
    #[serde(default)]
    pub any_lane_turns: bool,
}

impl Grid {
    /// Metres from the buildings beside a street to the middle of its through lanes each way,
    /// the nearer way's and then the farther's: across the sidewalk, then half or all but half
    /// of the street's through lanes each way and the one lane between them.
    pub fn facade_distances(&self) -> (f64, f64) {
        let (half, street) = (self.lanes as f64 * self.lane_width / 2.0, (2 * self.lanes + 1) as f64 * self.lane_width);
        (self.sidewalk + half, self.sidewalk + street - half)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signals {
    pub cycle: f64,
    pub left_arrow: f64,
    /// Whether a left turn may go on its street's through green too, giving way.
    pub permissive_left: bool,
    /// Whether a permissive left's line shows its arrow's amber and all-red before its
    /// permissive green, as a trial: off unless set, and the level does not set it.
    #[serde(default)]
    pub arrow_amber: bool,
    pub east_west_green: f64,
    pub amber: f64,
    pub all_red: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demand {
    /// The hour of the day the game starts, from midnight.
    pub starts_at: f64,
    /// What lies beyond the city's edge, whose trips come and go by its gates.
    #[serde(default, rename = "site")]
    pub sites: Vec<Site>,
    /// What stands on the blocks between the city's junctions, whose trips come and go at
    /// their kerbs.
    #[serde(default, rename = "block")]
    pub blocks: Vec<Block>,
    /// The most floor development may leave on any one block, as a trial: none unless set, and
    /// the level does not set it. Level content standing in for land-use regulation, whose
    /// limits no corpus gives a value for.
    #[serde(default)]
    pub permit: Option<Permit>,
    /// The city's workers against those it was founded with, one unless set, as rounds of
    /// development grow them from outside. Prices rise with them; the trips are the blocks'.
    #[serde(default = "one")]
    pub workers: f64,
}

fn one() -> f64 {
    1.0
}

/// The most floor a block may hold once development has grown it: dwellings for living and m²
/// of floor and leasable area together for work, the same on every block. Either may be left
/// unset, and development grows that floor without a limit. It never takes floor away from a
/// block that already holds more.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Permit {
    #[serde(default)]
    pub dwellings: Option<f64>,
    /// Gross floor area and gross leasable area together, m².
    #[serde(default)]
    pub floor_area: Option<f64>,
}

/// A land use the city's trips start and end at, and its size.
pub trait Land {
    /// The land use, by its ITE code.
    fn land_use(&self) -> &str;
    /// The size, in the intensity it is counted in.
    fn size(&self) -> (Intensity, f64);
}

/// A side of the city, where its streets meet the edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    North,
    East,
    South,
    West,
}

/// A site beyond the city's edge, reached by the gate where one street meets it: its land use,
/// its size, in one of dwellings, floor area or leasable area, and how far beyond the gate it
/// lies.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub side: Side,
    /// The street, from 1: counted from the south on the west and east sides, and from the west
    /// on the north and south.
    pub street: usize,
    /// The land use, by its ITE code.
    pub land_use: String,
    #[serde(default)]
    pub dwellings: Option<f64>,
    /// Gross floor area, m².
    #[serde(default)]
    pub floor_area: Option<f64>,
    /// Gross leasable area, m².
    #[serde(default)]
    pub leasable_area: Option<f64>,
    /// Metres along the road from the gate to the site, where its trips start and end. It lays
    /// out the map, as the streets do; nothing in the game loop reads it.
    pub distance: f64,
}

/// A size given as one of dwellings, floor area or leasable area, in the intensity it is counted
/// in.
fn one_size(dwellings: Option<f64>, floor_area: Option<f64>, leasable_area: Option<f64>) -> (Intensity, f64) {
    match (dwellings, floor_area, leasable_area) {
        (Some(x), None, None) => (Intensity::Dwellings, x),
        (None, Some(x), None) => (Intensity::FloorArea, x),
        (None, None, Some(x)) => (Intensity::LeasableArea, x),
        _ => unreachable!("parse checks a site or block has one size"),
    }
}

/// Why `sizes`, a site's or block's, are not one positive size; none if they are.
fn size_refusal(sizes: [Option<f64>; 3], what: &str, land_use: &str) -> Option<String> {
    if sizes.iter().flatten().count() != 1 {
        return Some(format!("demand: a {what} of land use {land_use} has one size, in dwellings, floor_area or leasable_area"));
    }
    sizes.iter().flatten().any(|&x| x <= 0.0).then(|| format!("demand: a {what} of land use {land_use} has a positive size"))
}

impl Site {
    /// The site's size, in the intensity it is counted in.
    pub fn size(&self) -> (Intensity, f64) {
        one_size(self.dwellings, self.floor_area, self.leasable_area)
    }
}

impl Land for Site {
    fn land_use(&self) -> &str {
        &self.land_use
    }

    fn size(&self) -> (Intensity, f64) {
        Site::size(self)
    }
}

/// A use on one of the blocks between the city's junctions: the block, its land use and its
/// size, in one of dwellings, floor area or leasable area. A block may hold several uses. Its
/// trips start and end at its kerbs, the four links that run past it with it on their right,
/// an equal share at each.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    /// The block, from 1: counted from the west, and from the south.
    pub column: usize,
    pub row: usize,
    /// The land use, by its ITE code.
    pub land_use: String,
    #[serde(default)]
    pub dwellings: Option<f64>,
    /// Gross floor area, m².
    #[serde(default)]
    pub floor_area: Option<f64>,
    /// Gross leasable area, m².
    #[serde(default)]
    pub leasable_area: Option<f64>,
}

impl Land for Block {
    fn land_use(&self) -> &str {
        &self.land_use
    }

    fn size(&self) -> (Intensity, f64) {
        one_size(self.dwellings, self.floor_area, self.leasable_area)
    }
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
    /// amber and all-red, and north–south through takes what the cycle has left. A permissive
    /// left's green runs from its arrow to the end of its street's through green, and the
    /// through phase's amber and all-red follow it.
    pub fn green(&self, phase: Phase) -> (f64, f64) {
        let (l, g, c) = (self.left_arrow, self.east_west_green, self.amber + self.all_red);
        let through = |p| self.green(p).1;
        match phase {
            Phase::EastWestLeft if self.permissive_left => (0.0, through(Phase::EastWest)),
            Phase::NorthSouthLeft if self.permissive_left => (l + g + 2.0 * c, through(Phase::NorthSouth)),
            Phase::EastWestLeft => (0.0, l),
            Phase::EastWest => (l + c, l + c + g),
            Phase::NorthSouthLeft => (l + g + 2.0 * c, 2.0 * l + g + 2.0 * c),
            Phase::NorthSouth => (2.0 * l + g + 3.0 * c, self.cycle - c),
        }
    }

    /// When `phase`'s line holds within its green, s: start and end. With the arrow-amber trial,
    /// a permissive left's line holds from its arrow's end through the amber and all-red that
    /// follow it, until its street's through green begins; otherwise no line holds.
    pub fn hold(&self, phase: Phase) -> Option<(f64, f64)> {
        let arrow = |p| {
            let start = self.green(p).0;
            (start + self.left_arrow, start + self.left_arrow + self.amber + self.all_red)
        };
        match phase {
            Phase::EastWestLeft | Phase::NorthSouthLeft if self.permissive_left && self.arrow_amber => Some(arrow(phase)),
            _ => None,
        }
    }
}

/// Where the city's trips start and end: a gate, or a block with anything on it. Trips start on
/// the links `on` and end on the links `off`, an equal share on each.
#[derive(Debug, Clone, PartialEq)]
pub struct End {
    pub on: Vec<LinkId>,
    pub off: Vec<LinkId>,
    pub place: Place,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Gate(Gate),
    /// A block, by its column and row, from 1.
    Block(usize, usize),
}

/// Where one street meets the city's edge: the link vehicles enter on and the link they leave
/// by, and the side and street, as a site names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub entry: LinkId,
    pub exit: LinkId,
    pub side: Side,
    pub street: usize,
}

/// A crossing over a street at a junction: the phase whose through green it runs beside, as
/// walkers cross parallel to that traffic, its length from kerb to kerb, m, and the two links of
/// the leg it lies over, the one into the junction, whose end it is over, and the one out of it,
/// whose start it is over. It lies across the leg out of the junction at `junction` the way the
/// unit vector `leg` points, and `median` is how far right of the junction, looking along `leg`,
/// the line between the lanes into the junction and the lanes out of it runs, m.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    pub phase: Phase,
    pub length: f64,
    pub into: LinkId,
    pub out: LinkId,
    pub junction: [f64; 2],
    pub leg: [f64; 2],
    pub median: f64,
}

impl Crossing {
    /// Whose lanes `x`, on the crossing or at a corner it joins, is beside: the link out of the
    /// junction's, as traffic keeps right, or the link into it's, its left-turn lane among them.
    pub fn half(&self, x: [f64; 2]) -> LinkId {
        let u = (x[0] - self.junction[0]) * self.leg[1] - (x[1] - self.junction[1]) * self.leg[0];
        if u > self.median {
            self.out
        } else {
            self.into
        }
    }
}

impl Grid {
    /// A street's width from kerb to kerb: its through lanes each way, and one lane between
    /// them that is a left-turn lane on each approach to a junction.
    pub fn street_width(&self) -> f64 {
        (2 * self.lanes + 1) as f64 * self.lane_width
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
    gates: Vec<Gate>,
    conflicts: Vec<(LaneId, LaneId)>,
    /// Each left-turn lane that gives way, and the oncoming lanes it gives way to.
    yields: Vec<(LaneId, Vec<LaneId>)>,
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
        if g.columns == 0 || g.rows == 0 || g.lanes == 0 || g.block <= 0.0 || g.edge <= 0.0 || g.lane_width <= 0.0 || g.sidewalk <= 0.0 {
            return Err("grid: every count and length must be positive".into());
        }
        if g.street_width() + 2.0 * g.sidewalk >= g.block.min(g.edge) {
            return Err("grid: streets and their sidewalks leave no room for a block between them".into());
        }
        for site in &city.demand.sites {
            let streets = match site.side {
                Side::West | Side::East => g.rows,
                Side::North | Side::South => g.columns,
            };
            if !(1..=streets).contains(&site.street) {
                return Err(format!("demand: the {:?} side has streets 1 to {streets}, not {}", site.side, site.street));
            }
            if let Some(e) = size_refusal([site.dwellings, site.floor_area, site.leasable_area], "site", &site.land_use) {
                return Err(e);
            }
            if !(site.distance >= 0.0 && site.distance.is_finite()) {
                return Err(format!("demand: a site of land use {} lies a distance of 0 m or more beyond its gate", site.land_use));
            }
        }
        for b in &city.demand.blocks {
            if !(1..g.columns).contains(&b.column) || !(1..g.rows).contains(&b.row) {
                return Err(format!(
                    "demand: the blocks run from column 1 to {} and row 1 to {}, not column {} and row {}",
                    g.columns - 1,
                    g.rows - 1,
                    b.column,
                    b.row
                ));
            }
            if let Some(e) = size_refusal([b.dwellings, b.floor_area, b.leasable_area], "block", &b.land_use) {
                return Err(e);
            }
        }
        if !(city.demand.workers > 0.0 && city.demand.workers.is_finite()) {
            return Err("demand: the city holds more than no workers against those it was founded with".into());
        }
        if let Some(p) = city.demand.permit {
            if [p.dwellings, p.floor_area].iter().flatten().any(|&x| !(x >= 0.0 && x.is_finite())) {
                return Err("demand: a permit lets a block hold 0 or more of its floor".into());
            }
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
    /// to the kerb lane of the street to the right; with the grid's any-lane-turns trial, either
    /// may enter any through lane of that street. Every lane into a junction has its phase's
    /// signal.
    ///
    /// Each street meets the city's edge at a gate at either end, where vehicles enter on its
    /// through lanes and leave by the other direction's lanes.
    ///
    /// Inside a junction, the paths from two approach lanes cross or merge unless they come
    /// from the same approach or go on the same phase, and each such pair is a conflict point.
    /// Opposing through lanes pass side by side, and so do opposing left turns. Where left
    /// turns are permissive, each left-turn lane gives way to the oncoming approach's through
    /// lanes, the kerb lane's right turns among them.
    fn plan(&self) -> Plan {
        let Grid { columns, rows, block, edge, lanes, .. } = self.grid;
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
                let (left, right) = (g.link(streets[ls].links[lk]).lanes.clone(), g.link(streets[rs].links[rk]).lanes.clone());
                g.connect(into[lanes], left[lanes - 1]);
                g.connect(into[0], right[0]);
                if self.grid.any_lane_turns {
                    for i in 0..lanes {
                        g.connect(into[lanes], left[i]);
                        g.connect(into[0], right[i]);
                    }
                }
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
                    lines.push(StopLine { lane, cycle, offset: 0.0, green_start, green_end, amber, hold: self.signals.hold(phase) });
                    into[g.link(link).to.0].push((lane, link, phase));
                }
            }
        }

        // Streets come in pairs, one each way along a chain of junctions, so a street's
        // first link starts where its pair's last link ends. Rows run from the south, west to
        // east and back, then columns from the west, south to north and back.
        let gates = (0..streets.len())
            .map(|s| {
                let (n, back) = (s / 2, s % 2 == 1);
                let (side, street) = match (n < rows, back) {
                    (true, false) => (Side::West, n + 1),
                    (true, true) => (Side::East, n + 1),
                    (false, false) => (Side::South, n - rows + 1),
                    (false, true) => (Side::North, n - rows + 1),
                };
                Gate { entry: streets[s].links[0], exit: *streets[s ^ 1].links.last().unwrap(), side, street }
            })
            .collect();
        let mut yields = Vec::new();
        if self.signals.permissive_left {
            for lanes in &into {
                for &(a, la, pa) in lanes.iter().filter(|l| matches!(l.2, Phase::EastWestLeft | Phase::NorthSouthLeft)) {
                    let oncoming = heading(&g, la).map(|x| -x);
                    let to = lanes.iter().filter(|l| heading(&g, l.1) == oncoming && l.2 != pa).map(|l| l.0).collect();
                    yields.push((a, to));
                }
            }
        }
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
        Plan { graph: g, lines, gates, conflicts, yields }
    }

    /// The city's streets in `build`'s micro simulation, with its lines and conflict points
    /// and no sources: vehicles come in from meso, through the lens. A permissive left turn
    /// gives way by `left_turn`.
    pub fn build_streets(&self, build: impl FnOnce(LaneGraph) -> MicroSim, left_turn: GapAcceptance) -> MicroSim {
        let plan = self.plan();
        let mut sim = build(plan.graph);
        for line in plan.lines {
            sim.add_stop_line(line);
        }
        for (a, b) in plan.conflicts {
            sim.add_conflict(a, b);
        }
        for (lane, to) in plan.yields {
            sim.set_yield(lane, &to, left_turn);
        }
        sim
    }

    /// The city's sidewalks and crossings, laid out on the plan, with the crossings in the order
    /// the walkway numbers them.
    ///
    /// A sidewalk runs along either side of every street, edge to edge, its waypoints on its
    /// middle line: at each end, where walkers come and go, and at each corner of a junction,
    /// shared by the two sidewalks that meet there. Every junction has a crossing over each of
    /// its four legs, joining two corners, in line with the sidewalks. The buildings of each
    /// block stand back from its kerbs by the sidewalk, and walls run along them and along the
    /// kerbs, leaving each kerb open where a crossing meets it.
    pub fn walkway(&self) -> (Walkway, Vec<Crossing>) {
        let Grid { columns, rows, block, edge, sidewalk: s, .. } = self.grid;
        let (width, height) = (2.0 * edge + (columns - 1) as f64 * block, 2.0 * edge + (rows - 1) as f64 * block);
        let xs: Vec<f64> = (0..columns).map(|c| edge + c as f64 * block).collect();
        let ys: Vec<f64> = (0..rows).map(|r| edge + r as f64 * block).collect();
        let h = self.grid.street_width() / 2.0;
        let o = h + s / 2.0;
        let g = self.plan().graph;
        let median = self.grid.lane_width / 2.0;
        // The crossing beside `phase` over the leg out of the junction at column `c` and row `r`
        // the way `d` points.
        let leg = |c: usize, r: usize, d: [i32; 2], phase: Phase| {
            let at = |j: JunctionId| g.junction(j).position == [xs[c], ys[r]];
            let find = |f: &dyn Fn(LinkId) -> bool| {
                (0..g.link_count()).map(LinkId).find(|&l| f(l)).expect("every junction inside the grid has four legs")
            };
            let into = find(&|l| at(g.link(l).to) && heading(&g, l) == [-d[0], -d[1]]);
            let out = find(&|l| at(g.link(l).from) && heading(&g, l) == d);
            Crossing { phase, length: 2.0 * h, into, out, junction: [xs[c], ys[r]], leg: [d[0] as f64, d[1] as f64], median }
        };
        let mut w = Walkway::new();
        let mut crossings = Vec::new();
        // Each junction's corners, by column, row and side: [south-west, south-east, north-west,
        // north-east].
        let corners: Vec<Vec<[usize; 4]>> = xs
            .iter()
            .map(|&x| ys.iter().map(|&y| [[-o, -o], [o, -o], [-o, o], [o, o]].map(|[dx, dy]| w.add_node([x + dx, y + dy]))).collect())
            .collect();
        // A sidewalk from one edge to the other, through the corners it passes, crossing the
        // street it meets at each junction on the crossing given with the corners.
        let mut lay = |w: &mut Walkway, from: [f64; 2], to: [f64; 2], corners: Vec<(usize, usize, Crossing)>| {
            let (a, b) = (w.add_node(from), w.add_node(to));
            w.add_end(a);
            w.add_end(b);
            let mut last = a;
            for (near, far, crossing) in corners {
                w.add_sidewalk(last, near);
                w.add_crossing(near, far, crossings.len());
                crossings.push(crossing);
                last = far;
            }
            w.add_sidewalk(last, b);
        };
        for (r, &y) in ys.iter().enumerate() {
            // South side, then north: west corner to east corner at each junction.
            for (sw, se) in [(0, 1), (2, 3)] {
                let dy = if sw == 0 { -o } else { o };
                let chain = (0..columns)
                    .map(|c| (corners[c][r][sw], corners[c][r][se], leg(c, r, [0, if sw == 0 { -1 } else { 1 }], Phase::EastWest)))
                    .collect();
                lay(&mut w, [0.0, y + dy], [width, y + dy], chain);
            }
        }
        for (c, &x) in xs.iter().enumerate() {
            // West side, then east: south corner to north corner at each junction.
            for (sw, nw) in [(0, 2), (1, 3)] {
                let dx = if sw == 0 { -o } else { o };
                let chain = (0..rows)
                    .map(|r| (corners[c][r][sw], corners[c][r][nw], leg(c, r, [if sw == 0 { -1 } else { 1 }, 0], Phase::NorthSouth)))
                    .collect();
                lay(&mut w, [x + dx, 0.0], [x + dx, height], chain);
            }
        }
        // Blocks between the streets, and the city's edge: each bound, and whether a street,
        // rather than the edge, lies beyond it.
        let spans = |at: &[f64], to: f64| -> Vec<(f64, f64, bool, bool)> {
            let mut b = vec![(0.0, at[0] - h, false, true)];
            b.extend(at.windows(2).map(|p| (p[0] + h, p[1] - h, true, true)));
            b.push((at[at.len() - 1] + h, to, true, false));
            b
        };
        for &(x0, x1, west, east) in &spans(&xs, width) {
            for &(y0, y1, south, north) in &spans(&ys, height) {
                let inset = |street: bool| if street { s } else { 0.0 };
                let (bx0, bx1, by0, by1) = (x0 + inset(west), x1 - inset(east), y0 + inset(south), y1 - inset(north));
                for (a, b) in [([bx0, by0], [bx1, by0]), ([bx1, by0], [bx1, by1]), ([bx1, by1], [bx0, by1]), ([bx0, by1], [bx0, by0])] {
                    w.add_wall(a, b);
                }
                // Kerbs, open for a sidewalk's width at each end that meets a junction.
                let (kx0, kx1, ky0, ky1) = (x0 + inset(west), x1 - inset(east), y0 + inset(south), y1 - inset(north));
                if south {
                    w.add_wall([kx0, y0], [kx1, y0]);
                }
                if north {
                    w.add_wall([kx0, y1], [kx1, y1]);
                }
                if west {
                    w.add_wall([x0, ky0], [x0, ky1]);
                }
                if east {
                    w.add_wall([x1, ky0], [x1, ky1]);
                }
            }
        }
        (w, crossings)
    }

    /// The city's gates.
    pub fn gates(&self) -> Vec<Gate> {
        self.plan().gates
    }

    /// The sites behind `gate`.
    pub fn sites_at(&self, gate: &Gate) -> impl Iterator<Item = &Site> {
        let (side, street) = (gate.side, gate.street);
        self.demand.sites.iter().filter(move |s| s.side == side && s.street == street)
    }

    /// The kerbs of the block at `column` and `row`, from 1: the four links that run past it
    /// with it on their right, as the city drives on the right, from the one along its south
    /// side anticlockwise. No two blocks share a kerb, and no gate's link is one.
    pub fn kerbs(&self, column: usize, row: usize) -> [LinkId; 4] {
        let Grid { columns, rows, block, edge, .. } = self.grid;
        assert!((1..columns).contains(&column) && (1..rows).contains(&row), "no block at column {column}, row {row}");
        let g = self.plan().graph;
        let centre = [edge + (column as f64 - 0.5) * block, edge + (row as f64 - 0.5) * block];
        // Half a block to the right of the middle of each link, which is the middle of the block
        // on its right if it runs between two of the block's corners.
        let kerb = |h: [i32; 2]| {
            (0..g.link_count())
                .map(LinkId)
                .find(|&l| {
                    let (a, b) = (g.junction(g.link(l).from).position, g.junction(g.link(l).to).position);
                    let right = [h[1] as f64, -h[0] as f64];
                    let at = [(a[0] + b[0]) / 2.0 + right[0] * block / 2.0, (a[1] + b[1]) / 2.0 + right[1] * block / 2.0];
                    heading(&g, l) == h && (at[0] - centre[0]).abs() < 1e-6 && (at[1] - centre[1]).abs() < 1e-6
                })
                .expect("a block between four junctions has four kerbs")
        };
        [kerb([-1, 0]), kerb([0, -1]), kerb([1, 0]), kerb([0, 1])]
    }

    /// Where the city's trips start and end: each gate, in the order of [`gates`](Self::gates),
    /// then each block with anything on it, by row and then column, each on its links that are
    /// not closed.
    pub fn ends(&self) -> Vec<End> {
        let mut ends: Vec<End> =
            self.gates().into_iter().map(|g| End { on: vec![g.entry], off: vec![g.exit], place: Place::Gate(g) }).collect();
        let mut blocks: Vec<(usize, usize)> = self.demand.blocks.iter().map(|b| (b.row, b.column)).collect();
        blocks.sort();
        blocks.dedup();
        for (row, column) in blocks {
            let kerbs = self.kerbs(column, row).to_vec();
            ends.push(End { on: kerbs.clone(), off: kerbs, place: Place::Block(column, row) });
        }
        for end in &mut ends {
            end.on.retain(|l| !self.closed.contains(l));
            end.off.retain(|l| !self.closed.contains(l));
        }
        ends
    }

    /// The land uses whose trips start and end at `end`: the sites behind a gate, or the uses on
    /// a block.
    pub fn land_at<'a>(&'a self, end: &End) -> Vec<&'a dyn Land> {
        match end.place {
            Place::Gate(g) => self.sites_at(&g).map(|s| s as &dyn Land).collect(),
            Place::Block(c, r) => self.demand.blocks.iter().filter(|b| b.column == c && b.row == r).map(|b| b as &dyn Land).collect(),
        }
    }

    /// The city in `build`'s meso simulation, on the same graph and lines, each of its ends
    /// feeding each link it starts trips on as a steady flow at an equal share of its rate in
    /// `rates`, vehicles a second, in the order of [`ends`](Self::ends), and each link a block's
    /// trips end on a sink. An end at rate 0 feeds nothing until its sources' rates are set.
    /// Turning shares are left to whoever routes the city's trips. Conflict points belong to
    /// the micro tier and are not used. A permissive left turn's movement gives way by
    /// `left_turn` to the movements out of the oncoming lanes its lane gives way to.
    pub fn build_meso(&self, build: impl FnOnce(LaneGraph) -> MesoSim, rates: &[f64], left_turn: GapAcceptance) -> MesoSim {
        let plan = self.plan();
        let movement = |g: &LaneGraph, lane: LaneId| -> Vec<(LinkId, LinkId)> {
            g.successors(lane).iter().map(|&n| (g.lane(lane).link, g.lane(n).link)).collect()
        };
        let yields = plan
            .yields
            .iter()
            .map(|(lane, to)| {
                let mut opposing = Vec::new();
                for m in to.iter().flat_map(|&o| movement(&plan.graph, o)) {
                    if !opposing.contains(&m) {
                        opposing.push(m);
                    }
                }
                (movement(&plan.graph, *lane)[0], opposing)
            })
            .collect::<Vec<_>>();
        let mut sim = build(plan.graph);
        for line in plan.lines {
            sim.add_stop_line(line);
        }
        for ((link, to), opposing) in yields {
            sim.set_yield(link, to, &opposing, left_turn);
        }
        for (end, &rate) in self.ends().iter().zip(rates) {
            for &link in &end.on {
                sim.add_source(meso::Source { link, headway: end.on.len() as f64 / rate, start: 0.0 });
            }
            if let Place::Block(..) = end.place {
                for &link in &end.off {
                    sim.add_sink(link);
                }
            }
        }
        sim
    }
}
