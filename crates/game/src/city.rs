//! The starter city: a grid of two-way streets with a fixed-time signal at every junction,
//! built from `starter-city.toml`. Its values are level content, not model values.
//!
//! The city drives on the right, so the turn across oncoming traffic is the left. Every approach
//! to a junction has a left-turn lane outside its through lanes, and left turns go on their own
//! arrow while oncoming traffic is held. Where the level makes them permissive too, their green
//! runs on through their street's through green, and a driver turning then gives way to
//! oncoming traffic, by a gap acceptance the caller gives. Right turns go from the kerb lane on
//! the through green, and never on red. Plan positions are drawn with y up.

use serde::{Deserialize, Serialize};
use sim_core::meso::{self, MesoSim};
use sim_core::micro::{MicroSim, StopLine};
use sim_core::network::{JunctionId, LaneGraph, LaneId, LinkId};
use sim_core::trips::Intensity;
use sim_core::walkway::Walkway;
use sim_core::yielding::GapAcceptance;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StarterCity {
    pub grid: Grid,
    pub signals: Signals,
    pub demand: Demand,
    /// The links closed to vehicles, which the game closes and the level does not: no trip
    /// starts or ends on one.
    #[serde(skip)]
    pub closed: Vec<LinkId>,
    /// The segments of the lattice built on and open, in the order built, which the game builds
    /// and the level does not, though a map the game saved holds them; see
    /// [`lattice`](Self::lattice).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub built: Vec<Segment>,
    /// The segments of the lattice being built on and not yet open: each takes a through lane,
    /// each way, from a street it will meet where no junction is laid yet.
    #[serde(skip)]
    pub works: Vec<Segment>,
    /// What the player has chosen to control a built street's junction with, by its point on
    /// the lattice; one not chosen takes [`default_control`](Self::default_control). A map the
    /// game saved holds them, each a `[[control]]` with its point `at` and its `control`.
    #[serde(default, rename = "control", with = "chosen", skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<([usize; 2], Control)>,
    /// How a block's trips to the other blocks fall off with the time between them, which the
    /// game sets ([`settled`](crate::settled)) and the level does not: none unless set, every
    /// destination then drawing by its attraction alone.
    #[serde(skip)]
    pub deterrence: Option<Deterrence>,
    /// The plan last laid, and what it was laid from, which `plan` reads. A copy of the
    /// city shares it, and either lays the plan again when its own state asks.
    #[serde(skip)]
    pub laid: Laid,
}

/// What the plan is laid from: the grid, the signals, and the streets built, being built and
/// controlled. Anything else on the city may change without the plan changing.
type LaidFrom = (Grid, Signals, Vec<Segment>, Vec<Segment>, Vec<([usize; 2], Control)>);

/// A plan shared by whoever asked for it.
type Shared = std::sync::Arc<Plan>;

/// The plan last laid, with what it was laid from, so that laying it again is a comparison.
#[derive(Clone, Default)]
pub struct Laid(std::sync::Arc<std::sync::Mutex<Option<(LaidFrom, Shared)>>>);

impl std::fmt::Debug for Laid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Laid(..)")
    }
}

/// How a block's trips to the other blocks fall off with the time between them: by `falloff`,
/// `times[i][j]` from the i-th of `cells` to the j-th, s, each cell a block by its column and
/// row. `flows` are the vehicles a second the settle left on each movement of the open streets,
/// by the link it is from and the link it turns into, at which the game's mode split reads its
/// car times; none if the trips were settled unsplit, or not by feedback.
#[derive(Debug, Clone, PartialEq)]
pub struct Deterrence {
    pub falloff: Falloff,
    pub cells: Vec<(usize, usize)>,
    pub times: Vec<Vec<f64>>,
    pub flows: Vec<(LinkId, Option<LinkId>, f64)>,
}

/// What a trip's time, s, weighs a destination by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Falloff {
    /// e^(−`nu` time), `nu` per second: ARSW's commuting decay.
    Exponential { nu: f64 },
    /// NCHRP 365's gamma friction factor time^`b` × e^(`c` time), `c` per second
    /// ([`gamma_friction`](sim_core::trips::gamma_friction)).
    Gamma { b: f64, c: f64 },
}

impl Falloff {
    /// The weight of a destination `t` away, s.
    pub fn weight(&self, t: f64) -> f64 {
        match *self {
            Falloff::Exponential { nu } => (-nu * t).exp(),
            Falloff::Gamma { b, c } => sim_core::trips::gamma_friction(t, b, c),
        }
    }
}

impl Deterrence {
    /// The time from block `a` to block `b`, by column and row, if both are among its cells.
    pub fn time(&self, a: (usize, usize), b: (usize, usize)) -> Option<f64> {
        let at = |c| self.cells.iter().position(|&x| x == c);
        Some(self.times[at(a)?][at(b)?])
    }
}

/// A stretch of the lattice between two neighbouring points on one of its lines, each point by
/// its column and row among the lattice's lines, the lesser first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Segment {
    pub a: [usize; 2],
    pub b: [usize; 2],
}

impl Segment {
    /// The segment between `p` and `q`, whichever comes first; none unless they neighbour on a
    /// line.
    pub fn new(p: [usize; 2], q: [usize; 2]) -> Option<Self> {
        let (a, b) = (p.min(q), p.max(q));
        (a[0] == b[0] && b[1] == a[1] + 1 || a[1] == b[1] && b[0] == a[0] + 1).then_some(Segment { a, b })
    }

    /// Whether the segment runs along a line of the founded streets.
    fn along_street(self) -> bool {
        if self.a[0] == self.b[0] {
            self.a[0] % 2 == 1
        } else {
            self.a[1] % 2 == 1
        }
    }
}

/// How a built street's junction is controlled: by the city's fixed-time signals, or with the
/// street that was there first keeping its way and the others giving way to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Control {
    Signals,
    GiveWay,
}

/// The controls chosen, as a map holds them: a `[[control]]` each, its point `at` and its
/// `control`.
mod chosen {
    use super::Control;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    struct Chosen {
        at: [usize; 2],
        control: Control,
    }

    pub fn serialize<S: Serializer>(controls: &[([usize; 2], Control)], s: S) -> Result<S::Ok, S::Error> {
        controls.iter().map(|&(at, control)| Chosen { at, control }).collect::<Vec<_>>().serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<([usize; 2], Control)>, D::Error> {
        Ok(Vec::<Chosen>::deserialize(d)?.into_iter().map(|c| (c.at, c.control)).collect())
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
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

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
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

#[derive(Debug, Clone, Deserialize, Serialize)]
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
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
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
#[derive(Debug, Clone, Deserialize, Serialize)]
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
#[derive(Debug, Clone, Deserialize, Serialize)]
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
    /// The part of the block the use stands on, which the game sets as a street cuts it and
    /// the level does not, though a map the game saved holds it for a block cut.
    #[serde(default, skip_serializing_if = "Part::is_whole")]
    pub part: Part,
}

/// Which of a block's parts a [`Block`]'s use stands on: the whole block, the half of one cut
/// by a street built across it, or the quarter of one cut both ways ([`StarterCity::cut`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Part {
    #[default]
    Whole,
    West,
    East,
    South,
    North,
    SouthWest,
    SouthEast,
    NorthWest,
    NorthEast,
}

impl Part {
    fn is_whole(&self) -> bool {
        *self == Part::Whole
    }

    /// Where the part lies on its block, as shares of the block's side from its south-west
    /// corner: west, south, east and north.
    pub fn span(self) -> [f64; 4] {
        match self {
            Part::Whole => [0.0, 0.0, 1.0, 1.0],
            Part::West => [0.0, 0.0, 0.5, 1.0],
            Part::East => [0.5, 0.0, 1.0, 1.0],
            Part::South => [0.0, 0.0, 1.0, 0.5],
            Part::North => [0.0, 0.5, 1.0, 1.0],
            Part::SouthWest => [0.0, 0.0, 0.5, 0.5],
            Part::SouthEast => [0.5, 0.0, 1.0, 0.5],
            Part::NorthWest => [0.0, 0.5, 0.5, 1.0],
            Part::NorthEast => [0.5, 0.5, 1.0, 1.0],
        }
    }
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
    /// A block, by its column and row, from 1, and the part of it the trips start and end on.
    Block(usize, usize, Part),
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

/// The city laid out, before any tier runs on it.
#[derive(Debug)]
struct Plan {
    /// The streets as geometry, whose faces the blocks stand on.
    net: plan::Network,
    graph: LaneGraph,
    lines: Vec<StopLine>,
    gates: Vec<Gate>,
    conflicts: Vec<(LaneId, LaneId)>,
    /// Each lane that gives way, and the lanes it gives way to: a left-turn lane to the oncoming
    /// lanes, and at a junction where streets give way, any lane to those that outrank it.
    yields: Vec<(LaneId, Vec<LaneId>)>,
}

/// The unit step a link takes across the plan, from its start to its end.
fn heading(g: &LaneGraph, link: LinkId) -> [i32; 2] {
    let (a, b) = (g.junction(g.link(link).from).position, g.junction(g.link(link).to).position);
    let sign = |d: f64| (d > 0.0) as i32 - (d < 0.0) as i32;
    [sign(b[0] - a[0]), sign(b[1] - a[1])]
}

/// The conflict points of a junction where streets give way, among `lanes`, each lane into it
/// with its link and street, and who gives way. The street that was there first keeps its way,
/// the streets of the junction's other axis give way, and a turn across oncoming traffic gives way
/// to it. Two lanes conflict where the paths out of them cross or merge, unless they come from the
/// same approach; each lane gives way to every lane it conflicts with whose movements outrank its
/// own, by rank: the major street's through and right turns, then its left turns and the minor
/// street's right turns, then the minor street's through, then its left turns.
fn give_way(
    g: &LaneGraph,
    lanes: &[(LaneId, LinkId, usize)],
    conflicts: &mut Vec<(LaneId, LaneId)>,
    yields: &mut Vec<(LaneId, Vec<LaneId>)>,
) {
    use std::f64::consts::TAU;
    let first = lanes.iter().min_by_key(|l| l.2).expect("a junction has lanes into it");
    let major = |link: LinkId| (heading(g, link)[1] == 0) == (heading(g, first.1)[1] == 0);
    let angle = |h: [i32; 2]| (h[1] as f64).atan2(h[0] as f64);
    // Each lane's movements, as where it enters and leaves a circle round the junction: driving on
    // the right, a vehicle enters just anticlockwise of the leg it comes from, and leaves just
    // clockwise of the leg it goes to.
    let movements = |lane: LaneId| {
        let h = heading(g, g.lane(lane).link);
        let mut out: Vec<LinkId> = g.successors(lane).iter().map(|&n| g.lane(n).link).collect();
        out.dedup();
        out.into_iter()
            .map(|o| {
                let k = heading(g, o);
                (angle([-h[0], -h[1]]) + 0.1, angle(k) - 0.1, o, k)
            })
            .collect::<Vec<_>>()
    };
    let rank = |lane: LaneId| {
        let [x, y] = heading(g, g.lane(lane).link);
        let main = major(g.lane(lane).link);
        movements(lane)
            .iter()
            .map(|m| match (main, m.3 == [x, y], m.3 == [-y, x]) {
                (true, _, false) => 1,
                (true, _, true) => 2,
                (false, false, false) => 2,
                (false, true, _) => 3,
                (false, false, true) => 4,
            })
            .max()
            .unwrap_or(1)
    };
    let inside = |a: f64, b: f64, x: f64| {
        let at = (x - a).rem_euclid(TAU);
        at > 0.0 && at < (b - a).rem_euclid(TAU)
    };
    let mut gives: Vec<Vec<LaneId>> = vec![Vec::new(); lanes.len()];
    for (n, &(a, la, _)) in lanes.iter().enumerate() {
        for (m, &(b, lb, _)) in lanes.iter().enumerate().skip(n + 1) {
            if la == lb {
                continue;
            }
            let meet =
                movements(a).iter().any(|p| movements(b).iter().any(|q| p.2 == q.2 || inside(p.0, p.1, q.0) != inside(p.0, p.1, q.1)));
            if !meet {
                continue;
            }
            conflicts.push((a, b));
            match rank(a).cmp(&rank(b)) {
                std::cmp::Ordering::Greater => gives[n].push(b),
                std::cmp::Ordering::Less => gives[m].push(a),
                std::cmp::Ordering::Equal => {}
            }
        }
    }
    for (&(lane, _, _), to) in lanes.iter().zip(gives) {
        if !to.is_empty() {
            yields.push((lane, to));
        }
    }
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
        let founded = StarterCity { built: Vec::new(), ..city.clone() };
        if let Some(e) = (!city.built.is_empty()).then(|| founded.build_refusal(&city.built)).flatten() {
            return Err(format!("built: {e}"));
        }
        for b in &city.demand.blocks {
            if !city.cut(b.column, b.row).unwrap_or(vec![Part::Whole]).contains(&b.part) {
                return Err(format!(
                    "demand: the streets built leave no {:?} part of the block at column {}, row {}",
                    b.part, b.column, b.row
                ));
            }
        }
        let (xs, ys) = city.lattice();
        for (n, &(p, _)) in city.controls.iter().enumerate() {
            if p[0] >= xs.len() || p[1] >= ys.len() || city.founded_junction(p) || city.controls[..n].iter().any(|c| c.0 == p) {
                return Err(format!("control: no control can be chosen at {p:?}"));
            }
        }
        Ok(city)
    }

    /// The map of the city as it stands, as [`parse`](Self::parse) reads it: its grid, signals
    /// and demand, the blocks' floor as development has grown it and their parts, the streets
    /// built in the order built and the controls chosen. Refused while a street is being built
    /// or closed, as the map holds neither and would lose them.
    pub fn map(&self) -> Result<String, String> {
        if !self.works.is_empty() {
            return Err("the map holds no streets being built, so a city with one is not saved".into());
        }
        if !self.closed.is_empty() {
            return Err("the map holds no closed streets, so a city with one is not saved".into());
        }
        let text = toml::to_string(self).map_err(|e| e.to_string())?;
        Ok(format!("# A city saved from the game, as it stood: its grid, signals and demand.\n\n{text}"))
    }

    /// The lines of the lattice streets may be built on, m from the city's south-west corner:
    /// across, the middle of the band at the west edge, each column's street with the middle of
    /// each block between two of them, and the middle of the band at the east edge; up, the same
    /// for the south edge, the rows and the north edge. So a line at an odd place is a founded
    /// street's, and one at an even place, but for the first and last, runs through blocks.
    pub fn lattice(&self) -> (Vec<f64>, Vec<f64>) {
        let Grid { columns, rows, block, edge, .. } = self.grid;
        let line = |n: usize| {
            let far = 2.0 * edge + (n - 1) as f64 * block;
            std::iter::once(edge / 2.0).chain((0..2 * n - 1).map(|c| edge + c as f64 * block / 2.0)).chain([far - edge / 2.0]).collect()
        };
        (line(columns), line(rows))
    }

    /// Where the lattice's point `p` lies on the plan, m.
    pub fn point(&self, p: [usize; 2]) -> [f64; 2] {
        let (xs, ys) = self.lattice();
        [xs[p[0]], ys[p[1]]]
    }

    /// Whether the lattice's point `p` lies on one of the streets the city was founded with.
    pub fn on_street(&self, p: [usize; 2]) -> bool {
        p[0] % 2 == 1 || p[1] % 2 == 1
    }

    /// Whether the lattice's point `p` is a junction of two of the streets the city was founded
    /// with.
    pub fn founded_junction(&self, p: [usize; 2]) -> bool {
        p[0] % 2 == 1 && p[1] % 2 == 1
    }

    /// The block, by its column and row from 1, that the lattice's segment `s` runs through, if
    /// it runs through one: half of it, from one of its sides to its middle.
    pub fn block_of(&self, s: Segment) -> Option<(usize, usize)> {
        let Grid { columns, rows, .. } = self.grid;
        let inside = |p: [usize; 2]| (1..2 * columns).contains(&p[0]) && (1..2 * rows).contains(&p[1]);
        let even = |k: usize| if s.a[k] % 2 == 0 { s.a[k] } else { s.b[k] };
        (inside(s.a) && inside(s.b) && !s.along_street()).then(|| (even(0) / 2, even(1) / 2))
    }

    /// How the block at `column` and `row` is cut by the streets built across it: none, the
    /// halves one street cuts it into, the first west or south of the street, or the quarters
    /// two cut it into, from the south-west a row at a time. The parts are the plan's faces
    /// whose centres lie within the block, each named by the side of the block's middle its
    /// centre is on.
    pub fn cut(&self, column: usize, row: usize) -> Option<Vec<Part>> {
        let Grid { block, edge, .. } = self.grid;
        let (x, y) = (edge + (column - 1) as f64 * block, edge + (row - 1) as f64 * block);
        let plan = self.plan();
        let centres: Vec<[f64; 2]> =
            plan.net.faces.iter().map(|f| f.centre()).filter(|c| x < c[0] && c[0] < x + block && y < c[1] && c[1] < y + block).collect();
        let mid = block / 2.0;
        let (west, south) = (|c: &[f64; 2]| c[0] < x + mid, |c: &[f64; 2]| c[1] < y + mid);
        let mut parts: Vec<Part> = match centres.len() {
            1 => return None,
            2 if centres.iter().any(west) && !centres.iter().all(west) => vec![Part::West, Part::East],
            2 => vec![Part::South, Part::North],
            4 => centres
                .iter()
                .map(|c| match (west(c), south(c)) {
                    (true, true) => Part::SouthWest,
                    (false, true) => Part::SouthEast,
                    (true, false) => Part::NorthWest,
                    (false, false) => Part::NorthEast,
                })
                .collect(),
            n => panic!("the block at column {column}, row {row} stands on {n} faces"),
        };
        parts.sort_unstable();
        Some(parts)
    }

    /// The ground `part` of the block at `column` and `row` stands on: the corners of the plan's
    /// face round it, clockwise, on the middle lines of the streets round it.
    pub fn footprint(&self, column: usize, row: usize, part: Part) -> Vec<[f64; 2]> {
        let plan = self.plan();
        plan.net.faces[self.face(&plan.net, column, row, part)].polygon.clone()
    }

    /// The face of `net` that the middle of `part` of the block at `column` and `row` lies in.
    fn face(&self, net: &plan::Network, column: usize, row: usize, part: Part) -> usize {
        let Grid { columns, rows, block, edge, .. } = self.grid;
        assert!((1..columns).contains(&column) && (1..rows).contains(&row), "no block at column {column}, row {row}");
        let [w, s, e, n] = part.span();
        let at = [edge + ((column - 1) as f64 + (w + e) / 2.0) * block, edge + ((row - 1) as f64 + (s + n) / 2.0) * block];
        net.face_at(at).unwrap_or_else(|| panic!("no face round {at:?}, the middle of {part:?} of the block at column {column}, row {row}"))
    }

    /// A block among `segments` that a street of them would cross only part way, from one of
    /// its sides to its middle and no further.
    fn part_way(&self, segments: &[Segment]) -> Option<(usize, usize)> {
        let across = |s: &Segment| self.block_of(*s).map(|b| (b, s.a[0] == s.b[0]));
        let cuts: Vec<((usize, usize), bool)> = segments.iter().filter_map(across).collect();
        cuts.iter().find(|c| cuts.iter().filter(|d| d == c).count() < 2).map(|c| c.0)
    }

    /// How a built street's junction at `p` is controlled unless the player chooses: by signals
    /// within the grid, where every junction has them, and by giving way in the band outside it.
    pub fn default_control(&self, p: [usize; 2]) -> Control {
        if (1..2 * self.grid.columns).contains(&p[0]) && (1..2 * self.grid.rows).contains(&p[1]) {
            Control::Signals
        } else {
            Control::GiveWay
        }
    }

    /// How a built street's junction at `p` is controlled: as the player chose, or by default.
    pub fn control(&self, p: [usize; 2]) -> Control {
        self.controls.iter().find(|c| c.0 == p).map_or_else(|| self.default_control(p), |c| c.1)
    }

    /// The segments of the lattice a street may be built along now: none on a street laid, built
    /// or being built.
    pub fn buildable(&self) -> Vec<Segment> {
        let (xs, ys) = self.lattice();
        let mut all = Vec::new();
        for i in 0..xs.len() {
            for j in 0..ys.len() {
                all.extend(Segment::new([i, j], [i + 1, j]).filter(|_| i + 1 < xs.len()));
                all.extend(Segment::new([i, j], [i, j + 1]).filter(|_| j + 1 < ys.len()));
            }
        }
        all.retain(|s| !s.along_street() && !self.built.contains(s) && !self.works.contains(s));
        all
    }

    /// The segments of the lattice along the middle of the band round the grid, which built
    /// together make a ring round it.
    pub fn ring(&self) -> Vec<Segment> {
        let (xs, ys) = self.lattice();
        let (x, y) = (xs.len() - 1, ys.len() - 1);
        let band = |s: &Segment| if s.a[1] == s.b[1] { [0, y].contains(&s.a[1]) } else { [0, x].contains(&s.a[0]) };
        self.buildable().into_iter().filter(band).collect()
    }

    /// Why building on `segments` is refused, if it is: one not buildable, or given twice, a
    /// street that would end at a point where it meets nothing, neither a street laid nor
    /// another built, or one that would cross a block only part way.
    pub fn build_refusal(&self, segments: &[Segment]) -> Option<String> {
        if segments.is_empty() {
            return Some("nothing to build".into());
        }
        let open = self.buildable();
        for (n, s) in segments.iter().enumerate() {
            if !open.contains(s) || segments[..n].contains(s) {
                return Some(format!("no street can be built from {:?} to {:?}", s.a, s.b));
            }
        }
        let all: Vec<Segment> = self.built.iter().chain(&self.works).chain(segments).copied().collect();
        if let Some(p) = self.loose_end(&all) {
            return Some(format!("the street would end at {p:?} with nothing to meet"));
        }
        self.part_way(&all).map(|(c, r)| format!("the street would cross the block at column {c}, row {r} only part way"))
    }

    /// Why demolishing `segments`, built or being built, is refused, if it is: one neither, a
    /// street left that would end at a point where it meets nothing, or one left crossing a
    /// block only part way.
    pub fn demolish_refusal(&self, segments: &[Segment]) -> Option<String> {
        if segments.is_empty() {
            return Some("nothing to demolish".into());
        }
        if let Some(s) = segments.iter().find(|s| !self.built.contains(s) && !self.works.contains(s)) {
            return Some(format!("no street is built from {:?} to {:?}", s.a, s.b));
        }
        let left: Vec<Segment> = self.built.iter().chain(&self.works).filter(|s| !segments.contains(s)).copied().collect();
        if let Some(p) = self.loose_end(&left) {
            return Some(format!("a street would be left ending at {p:?} with nothing to meet"));
        }
        self.part_way(&left).map(|(c, r)| format!("a street would be left crossing the block at column {c}, row {r} only part way"))
    }

    /// A point of `segments` where a street of them would end meeting nothing: one no founded
    /// street passes that only one of them reaches.
    fn loose_end(&self, segments: &[Segment]) -> Option<[usize; 2]> {
        let ends = segments.iter().flat_map(|s| [s.a, s.b]);
        ends.clone().find(|&p| !self.on_street(p) && ends.clone().filter(|&q| q == p).count() < 2)
    }

    /// The lane-metres of through lane `segments` would lay, both ways; a left-turn lane on an
    /// approach to a junction is not counted.
    pub fn lane_metres(&self, segments: &[Segment]) -> f64 {
        segments.iter().map(|&s| self.segment_length(s)).sum::<f64>() * (2 * self.grid.lanes) as f64
    }

    /// The length of the lattice's segment `s`, m.
    pub fn segment_length(&self, s: Segment) -> f64 {
        let (p, q) = (self.point(s.a), self.point(s.b));
        (q[0] - p[0]).abs() + (q[1] - p[1]).abs()
    }

    /// The built streets as runs over the lattice's points, each from end to end: a run goes on
    /// through a point no founded street passes where it alone is built, straight or round a
    /// bend, and ends anywhere else. Of its points only those a junction is needed at are kept,
    /// its ends and its bends.
    fn runs(&self) -> Vec<Vec<[usize; 2]>> {
        let built = &self.built;
        let touching = |p: [usize; 2]| built.iter().enumerate().filter(|(_, s)| s.a == p || s.b == p).map(|(i, _)| i).collect::<Vec<_>>();
        let mut used = vec![false; built.len()];
        let mut runs = Vec::new();
        for first in 0..built.len() {
            if used[first] {
                continue;
            }
            used[first] = true;
            let mut run = vec![built[first].a, built[first].b];
            for forward in [true, false] {
                let mut last = first;
                loop {
                    let p = if forward { run[run.len() - 1] } else { run[0] };
                    let at = touching(p);
                    let next = if !self.on_street(p) && at.len() == 2 { at.into_iter().find(|&s| s != last) } else { None };
                    let Some(n) = next.filter(|&n| !used[n]) else { break };
                    used[n] = true;
                    let q = if built[n].a == p { built[n].b } else { built[n].a };
                    if forward {
                        run.push(q);
                    } else {
                        run.insert(0, q);
                    }
                    last = n;
                }
            }
            let mut kept = vec![run[0]];
            kept.extend(run.windows(3).filter(|w| (w[0][0] == w[1][0]) != (w[1][0] == w[2][0])).map(|w| w[1]));
            kept.push(run[run.len() - 1]);
            runs.push(kept);
        }
        runs
    }

    /// The phase that serves `lane`, on an approach to a junction: its street's direction, and
    /// whether it is a left-turn lane, every turn out of which goes left.
    pub fn phase_of(&self, graph: &LaneGraph, lane: LaneId) -> Phase {
        let [x, y] = heading(graph, graph.lane(lane).link);
        let east_west = y == 0;
        let next = graph.successors(lane);
        let left = !next.is_empty() && next.iter().all(|&n| heading(graph, graph.lane(n).link) == [-y, x]);
        match (east_west, left) {
            (true, true) => Phase::EastWestLeft,
            (true, false) => Phase::EastWest,
            (false, true) => Phase::NorthSouthLeft,
            (false, false) => Phase::NorthSouth,
        }
    }

    /// The city laid out as geometry: its founded streets, a row or column each from edge to
    /// edge, then the built ones run by run, resolved to junctions, links and faces. The
    /// junctions inside the grid are declared row by row, then each row's two at the edge, then
    /// each column's, so their numbers are the ones the plan has always had.
    fn layout(&self) -> plan::Network {
        let Grid { columns, rows, block, edge, .. } = self.grid;
        let width = 2.0 * edge + (columns - 1) as f64 * block;
        let height = 2.0 * edge + (rows - 1) as f64 * block;
        let inner = |c: usize, r: usize| [edge + c as f64 * block, edge + r as f64 * block];
        let mut lay = plan::Layout::new();
        for r in 0..rows {
            for c in 0..columns {
                lay.declare(inner(c, r));
            }
        }
        let mut streets: Vec<Vec<[f64; 2]>> = Vec::new();
        for r in 0..rows {
            let y = edge + r as f64 * block;
            lay.declare([0.0, y]);
            lay.declare([width, y]);
            streets.push(std::iter::once([0.0, y]).chain((0..columns).map(|c| inner(c, r))).chain([[width, y]]).collect());
        }
        for c in 0..columns {
            let x = edge + c as f64 * block;
            lay.declare([x, 0.0]);
            lay.declare([x, height]);
            streets.push(std::iter::once([x, 0.0]).chain((0..rows).map(|r| inner(c, r))).chain([[x, height]]).collect());
        }
        for points in streets {
            lay.street(points, true);
        }
        for run in self.runs() {
            lay.street(run.iter().map(|&p| self.point(p)).collect(), false);
        }
        lay.resolve().expect("the lattice lays no street along another")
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
    ///
    /// The streets the game builds are laid as the founded ones are, after them, so a founded
    /// link keeps its id; where a built street meets a founded one, the founded link is cut in
    /// two, its first part keeping the id unless the cut is in the window at the city's edge,
    /// where the part at the edge keeps it and with it the gate. A built street's junction runs
    /// signals or gives way as [`control`](Self::control) says. Where works meet a street at no
    /// junction yet, each link of it they meet keeps one through lane fewer.
    ///
    /// The plan is laid once for each state of the grid, signals and streets built, being built
    /// and controlled, and shared until one of them changes.
    fn plan(&self) -> Shared {
        let from = (self.grid.clone(), self.signals.clone(), self.built.clone(), self.works.clone(), self.controls.clone());
        let mut laid = self.laid.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((was, plan)) = laid.as_ref().filter(|(was, _)| *was == from) {
            debug_assert!(*was == from);
            return plan.clone();
        }
        let plan = std::sync::Arc::new(self.lay());
        *laid = Some((from, plan.clone()));
        plan
    }

    fn lay(&self) -> Plan {
        let Grid { columns, rows, lanes, .. } = self.grid;
        let net = self.layout();
        let mut g = LaneGraph::new();
        for j in &net.junctions {
            g.add_junction(j.at);
        }
        // Who controls each junction: signals at every founded one inside the grid, the player's
        // choice or the default at a built street's, and nothing at a gate.
        let mut control = vec![None; g.junction_count()];
        for c in control.iter_mut().take(rows * columns) {
            *c = Some(Control::Signals);
        }
        for p in self.runs().into_iter().flatten() {
            let j = net.junction_at(self.point(p)).expect("every run's point is a junction");
            if j >= net.declared {
                control[j] = Some(self.control(p));
            }
        }
        // The points works meet a street at, where no junction is laid yet.
        let worked: Vec<[f64; 2]> =
            self.works.iter().flat_map(|s| [s.a, s.b]).map(|p| self.point(p)).filter(|&at| net.junction_at(at).is_none()).collect();

        // Every directed link, numbered as the layout numbers them, so a link laid at the founding
        // keeps its id, and each street's links forward then back: rows from the south, columns
        // from the west, then the built runs.
        let ends: Vec<(JunctionId, JunctionId)> = net.links.iter().map(|l| (JunctionId(l.from), JunctionId(l.to))).collect();
        let streets: Vec<Vec<usize>> = net.streets.iter().flat_map(|s| [s.forward.clone(), s.back.clone()]).collect();
        let founded = net.founded;
        let founded_streets = 2 * (rows + columns);

        // Where each link leaves its junction, by heading, and how many legs a junction has.
        let at: Vec<[f64; 2]> = (0..g.junction_count()).map(|j| g.junction(JunctionId(j)).position).collect();
        let step = |a: JunctionId, b: JunctionId| {
            let (a, b) = (at[a.0], at[b.0]);
            let sign = |d: f64| (d > 0.0) as i32 - (d < 0.0) as i32;
            [sign(b[0] - a[0]), sign(b[1] - a[1])]
        };
        let mut leaving = vec![Vec::new(); g.junction_count()];
        for (l, &(a, b)) in ends.iter().enumerate() {
            leaving[a.0].push((step(a, b), l));
        }
        let legs = |j: JunctionId| leaving[j.0].len();
        let out = |j: JunctionId, h: [i32; 2]| leaving[j.0].iter().find(|o| o.0 == h).map(|o| o.1);
        // A link into a junction where streets cross has a left-turn lane if there is a street to
        // its left and its own goes on; a link works meet loses a through lane.
        let pocket: Vec<bool> = ends
            .iter()
            .map(|&(a, b)| {
                let [x, y] = step(a, b);
                legs(b) >= 3 && out(b, [x, y]).is_some() && out(b, [-y, x]).is_some()
            })
            .collect();
        let through: Vec<usize> = (0..ends.len())
            .map(|l| {
                let lost = l < founded && worked.iter().any(|&w| net.along(l, w).is_some());
                if lost {
                    (lanes - 1).max(1)
                } else {
                    lanes
                }
            })
            .collect();
        for (l, &(a, b)) in ends.iter().enumerate() {
            g.add_link(a, b, net.links[l].length, through[l] + usize::from(pocket[l]));
        }
        let lanes_of = |g: &LaneGraph, l: usize| g.link(LinkId(l)).lanes.clone();

        // Through lanes run straight on, each into its own or the nearest, the inner one into the
        // next link's left-turn lane too.
        let straight = |g: &mut LaneGraph, a: usize, b: usize| {
            let (into, out) = (lanes_of(g, a), lanes_of(g, b));
            let (ti, to) = (through[a], through[b]);
            for i in 0..ti {
                g.connect(into[i], out[i.min(to - 1)]);
            }
            for &o in &out[ti.min(to)..to] {
                g.connect(into[ti - 1], o);
            }
            if pocket[b] {
                g.connect(into[ti - 1], out[to]);
            }
        };
        for street in &streets {
            for w in street.windows(2) {
                straight(&mut g, w[0], w[1]);
            }
        }
        for street in &streets {
            for (n, &link) in street.iter().enumerate() {
                let j = ends[link].1;
                if legs(j) < 3 {
                    continue;
                }
                let [x, y] = step(ends[link].0, j);
                let into = lanes_of(&g, link);
                let (left, right) = (out(j, [-y, x]), out(j, [y, -x]));
                let ahead = out(j, [x, y]);
                if n + 1 == street.len() {
                    if let Some(a) = ahead {
                        straight(&mut g, link, a);
                    }
                }
                let turner = if pocket[link] { into[through[link]] } else { into[through[link] - 1] };
                if let Some(l) = left {
                    let to = lanes_of(&g, l);
                    g.connect(turner, to[through[l] - 1]);
                }
                if let Some(r) = right {
                    g.connect(into[0], lanes_of(&g, r)[0]);
                }
                if self.grid.any_lane_turns {
                    for i in 0..lanes {
                        if let Some(l) = left {
                            g.connect(turner, lanes_of(&g, l)[i.min(through[l] - 1)]);
                        }
                        if let Some(r) = right {
                            g.connect(into[0], lanes_of(&g, r)[i.min(through[r] - 1)]);
                        }
                    }
                }
                // A lane left with nowhere to go, as at the foot of a T, turns where it can.
                for (i, &lane) in into.iter().enumerate() {
                    if g.successors(lane).is_empty() {
                        if let Some(t) = right.or(left).or(ahead) {
                            g.connect(lane, lanes_of(&g, t)[i.min(through[t] - 1)]);
                        }
                    }
                }
            }
        }

        let (cycle, amber) = (self.signals.cycle, self.signals.amber);
        let mut lines = Vec::new();
        // The lanes into each signalled junction, with the link they are on and their phase, and
        // into each junction where a lane gives way.
        let mut into = vec![Vec::new(); g.junction_count()];
        let mut giving = vec![Vec::new(); g.junction_count()];
        for (s, street) in streets.iter().enumerate() {
            for &link in street {
                let j = ends[link].1;
                if legs(j) < 3 {
                    continue;
                }
                for &lane in &g.link(LinkId(link)).lanes {
                    match control[j.0] {
                        Some(Control::Signals) => {
                            let phase = self.phase_of(&g, lane);
                            let (green_start, green_end) = self.signals.green(phase);
                            lines.push(StopLine {
                                lane,
                                cycle,
                                offset: 0.0,
                                green_start,
                                green_end,
                                amber,
                                hold: self.signals.hold(phase),
                            });
                            into[j.0].push((lane, LinkId(link), phase));
                        }
                        _ => giving[j.0].push((lane, LinkId(link), s)),
                    }
                }
            }
        }

        // Streets come in pairs, one each way along a chain of junctions, so a street's
        // first link starts where its pair's last link ends. Rows run from the south, west to
        // east and back, then columns from the west, south to north and back.
        let gates = (0..founded_streets)
            .map(|s| {
                let (n, back) = (s / 2, s % 2 == 1);
                let (side, street) = match (n < rows, back) {
                    (true, false) => (Side::West, n + 1),
                    (true, true) => (Side::East, n + 1),
                    (false, false) => (Side::South, n - rows + 1),
                    (false, true) => (Side::North, n - rows + 1),
                };
                Gate { entry: LinkId(streets[s][0]), exit: LinkId(*streets[s ^ 1].last().unwrap()), side, street }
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
        for lanes in giving.iter().filter(|l| !l.is_empty()) {
            give_way(&g, lanes, &mut conflicts, &mut yields);
        }
        Plan { net, graph: g, lines, gates, conflicts, yields }
    }

    /// The city's streets in `build`'s micro simulation, with its lines and conflict points
    /// and no sources: vehicles come in from meso, through the lens. A permissive left turn
    /// gives way by `left_turn`.
    pub fn build_streets(&self, build: impl FnOnce(LaneGraph) -> MicroSim, left_turn: GapAcceptance) -> MicroSim {
        let plan = self.plan();
        let mut sim = build(plan.graph.clone());
        for &line in &plan.lines {
            sim.add_stop_line(line);
        }
        for &(a, b) in &plan.conflicts {
            sim.add_conflict(a, b);
        }
        for (lane, to) in &plan.yields {
            sim.set_yield(*lane, to, left_turn);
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
        let plan = self.plan();
        let g = &plan.graph;
        let median = self.grid.lane_width / 2.0;
        // The crossing beside `phase` over the leg out of the junction at column `c` and row `r`
        // the way `d` points.
        let leg = |c: usize, r: usize, d: [i32; 2], phase: Phase| {
            let at = |j: JunctionId| g.junction(j).position == [xs[c], ys[r]];
            let find = |f: &dyn Fn(LinkId) -> bool| {
                (0..g.link_count()).map(LinkId).find(|&l| f(l)).expect("every junction inside the grid has four legs")
            };
            let into = find(&|l| at(g.link(l).to) && heading(g, l) == [-d[0], -d[1]]);
            let out = find(&|l| at(g.link(l).from) && heading(g, l) == d);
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
        self.plan().gates.clone()
    }

    /// The sites behind `gate`.
    pub fn sites_at(&self, gate: &Gate) -> impl Iterator<Item = &Site> {
        let (side, street) = (gate.side, gate.street);
        self.demand.sites.iter().filter(move |s| s.side == side && s.street == street)
    }

    /// The kerbs of the block at `column` and `row`, from 1: the links that run past it with
    /// it on their right, as the city drives on the right, from those along its south side
    /// anticlockwise, and where streets are built across it, each part's in the order of
    /// [`cut`](Self::cut); see [`kerbs_of`](Self::kerbs_of). No two blocks share a kerb, and no
    /// gate's link is one.
    pub fn kerbs(&self, column: usize, row: usize) -> Vec<LinkId> {
        match self.cut(column, row) {
            Some(parts) => parts.iter().flat_map(|&h| self.kerbs_of(column, row, h)).collect(),
            None => self.kerbs_of(column, row, Part::Whole),
        }
    }

    /// The kerbs of `part` of the block at `column` and `row`: the links round its face with it
    /// on their right, from those along its south side anticlockwise, each side's in the order
    /// they are driven. A side is a straight run of the face's kerbs.
    pub fn kerbs_of(&self, column: usize, row: usize, part: Part) -> Vec<LinkId> {
        let plan = self.plan();
        let net = &plan.net;
        let face = &net.faces[self.face(net, column, row, part)];
        let ends = |l: usize| (net.junctions[net.links[l].from].at, net.junctions[net.links[l].to].at);
        let direction = |l: usize| {
            let (a, b) = ends(l);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let n = dx.hypot(dy);
            [dx / n, dy / n]
        };
        let straight = |l: usize, m: usize| {
            let (u, v) = (direction(l), direction(m));
            (u[0] - v[0]).abs() < 1e-9 && (u[1] - v[1]).abs() < 1e-9
        };
        // The kerbs run round the face clockwise. Cut them into sides at each bend, starting
        // after one, then take the sides anticlockwise from the lowest.
        let (k, n) = (&face.kerbs, face.kerbs.len());
        let first = (0..n).find(|&i| !straight(k[(i + n - 1) % n], k[i])).unwrap_or(0);
        let mut sides: Vec<Vec<usize>> = Vec::new();
        for i in 0..n {
            let l = k[(first + i) % n];
            match sides.last_mut() {
                Some(side) if straight(*side.last().unwrap(), l) => side.push(l),
                _ => sides.push(vec![l]),
            }
        }
        sides.reverse();
        let height = |side: &[usize]| side.iter().map(|&l| ends(l).0[1] + ends(l).1[1]).sum::<f64>() / side.len() as f64;
        let lowest = (0..sides.len()).min_by(|&i, &j| height(&sides[i]).total_cmp(&height(&sides[j]))).expect("a face has a side");
        sides.rotate_left(lowest);
        sides.into_iter().flatten().map(LinkId).collect()
    }

    /// Opens `segments`, being built or not: each is built on, and a block a street now runs
    /// across is cut, into halves by one street and quarters by two, each street taking its
    /// strip of every use on the block, a share of what is left of it [`strip`](Self::strip),
    /// and the rest of each use split evenly between its parts.
    pub fn open(&mut self, segments: &[Segment]) {
        let was = self.parts();
        self.works.retain(|s| !segments.contains(s));
        let new: Vec<Segment> = segments.iter().filter(|s| !self.built.contains(s)).copied().collect();
        self.built.extend(new);
        self.repart(&was);
    }

    /// Takes `segments`, built or being built, down: a block fewer streets run across is cut
    /// into fewer parts, or whole again, each use the sum of its parts' split evenly between
    /// those it now has, the strip a street took not rebuilt.
    pub fn take_down(&mut self, segments: &[Segment]) {
        let was = self.parts();
        self.built.retain(|s| !segments.contains(s));
        self.works.retain(|s| !segments.contains(s));
        self.repart(&was);
    }

    /// Each block's parts, by column and row: [`Part::Whole`] if it is not cut.
    fn parts(&self) -> Vec<((usize, usize), Vec<Part>)> {
        let cells = (1..self.grid.rows).flat_map(|r| (1..self.grid.columns).map(move |c| (c, r)));
        cells.map(|(c, r)| ((c, r), self.cut(c, r).unwrap_or(vec![Part::Whole]))).collect()
    }

    /// Spreads each use on a block whose parts are no longer those in `was` over the parts it
    /// has now, evenly, less a strip for each street that now runs across it and did not.
    fn repart(&mut self, was: &[((usize, usize), Vec<Part>)]) {
        let keep = 1.0 - self.strip();
        for ((column, row), parts) in self.parts() {
            let before = &was.iter().find(|w| w.0 == (column, row)).expect("every block had parts").1;
            if *before == parts {
                continue;
            }
            // Halves are one street across, quarters two.
            let streets = |n: usize| n.trailing_zeros() as i32;
            let share = keep.powi((streets(parts.len()) - streets(before.len())).max(0)) / parts.len() as f64;
            let mut blocks: Vec<Block> = Vec::new();
            let mut on: Vec<Block> = Vec::new();
            for b in std::mem::take(&mut self.demand.blocks) {
                if (b.column, b.row) != (column, row) {
                    blocks.push(b);
                    continue;
                }
                let add = |x: Option<f64>, y: Option<f64>| x.or(y).map(|_| x.unwrap_or(0.0) + y.unwrap_or(0.0));
                match on.iter_mut().find(|w| w.land_use == b.land_use) {
                    Some(w) => {
                        w.dwellings = add(w.dwellings, b.dwellings);
                        w.floor_area = add(w.floor_area, b.floor_area);
                        w.leasable_area = add(w.leasable_area, b.leasable_area);
                    }
                    None => on.push(b),
                }
            }
            let at = blocks.iter().position(|b| (b.row, b.column) > (row, column)).unwrap_or(blocks.len());
            let spread = on.into_iter().flat_map(|b| {
                parts.iter().map(move |&part| Block {
                    dwellings: b.dwellings.map(|x| x * share),
                    floor_area: b.floor_area.map(|x| x * share),
                    leasable_area: b.leasable_area.map(|x| x * share),
                    part,
                    ..b.clone()
                })
            });
            blocks.splice(at..at, spread);
            self.demand.blocks = blocks;
        }
    }

    /// The share of a block's floor a street built across it takes: its width over the block's
    /// width between the kerbs of the streets round it.
    pub fn strip(&self) -> f64 {
        let w = self.grid.street_width();
        w / (self.grid.block - w)
    }

    /// Where the city's trips start and end: each gate, in the order of [`gates`](Self::gates),
    /// then each block with anything on it, by row and then column, each on its links that are
    /// not closed.
    pub fn ends(&self) -> Vec<End> {
        let mut ends: Vec<End> =
            self.gates().into_iter().map(|g| End { on: vec![g.entry], off: vec![g.exit], place: Place::Gate(g) }).collect();
        let mut blocks: Vec<(usize, usize, Part)> = self.demand.blocks.iter().map(|b| (b.row, b.column, b.part)).collect();
        blocks.sort();
        blocks.dedup();
        for (row, column, part) in blocks {
            let kerbs = self.kerbs_of(column, row, part);
            ends.push(End { on: kerbs.clone(), off: kerbs, place: Place::Block(column, row, part) });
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
            Place::Block(c, r, part) => {
                self.demand.blocks.iter().filter(|b| (b.column, b.row, b.part) == (c, r, part)).map(|b| b as &dyn Land).collect()
            }
        }
    }

    /// The city in `build`'s meso simulation, on the same graph and lines, each of its ends
    /// feeding each link it starts trips on as a steady flow at an equal share of its rate in
    /// `rates`, vehicles a second, in the order of [`ends`](Self::ends), and each link a block's
    /// trips end on a sink. An end at rate 0 feeds nothing until its sources' rates are set.
    /// Turning shares are left to whoever routes the city's trips. Conflict points belong to
    /// the micro tier and are not used. Each movement out of a lane that gives way gives way by
    /// `left_turn` to the movements out of the lanes it gives way to.
    pub fn build_meso(&self, build: impl FnOnce(LaneGraph) -> MesoSim, rates: &[f64], left_turn: GapAcceptance) -> MesoSim {
        let plan = self.plan();
        let movement = |g: &LaneGraph, lane: LaneId| -> Vec<(LinkId, LinkId)> {
            g.successors(lane).iter().map(|&n| (g.lane(lane).link, g.lane(n).link)).collect()
        };
        type Movement = (LinkId, LinkId);
        let mut yields: Vec<(Movement, Vec<Movement>)> = Vec::new();
        for (lane, to) in &plan.yields {
            for m in movement(&plan.graph, *lane) {
                let at = yields.iter().position(|y| y.0 == m).unwrap_or_else(|| {
                    yields.push((m, Vec::new()));
                    yields.len() - 1
                });
                for o in to.iter().flat_map(|&o| movement(&plan.graph, o)) {
                    if !yields[at].1.contains(&o) {
                        yields[at].1.push(o);
                    }
                }
            }
        }
        let mut sim = build(plan.graph.clone());
        for &line in &plan.lines {
            sim.add_stop_line(line);
        }
        for ((link, to), opposing) in yields {
            sim.set_yield(link, to, &opposing, left_turn);
        }
        for (end, &rate) in self.ends().iter().zip(rates) {
            // An end that sends nothing, a gate with no site beyond it, sends one vehicle never.
            let headway = if rate > 0.0 { end.on.len() as f64 / rate } else { f64::INFINITY };
            for &link in &end.on {
                sim.add_source(meso::Source { link, headway, start: 0.0 });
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

#[cfg(test)]
mod tests {
    use super::*;

    fn city() -> StarterCity {
        let root = pack::repo_root().unwrap();
        StarterCity::parse(&std::fs::read_to_string(root.join("starter-city.toml")).unwrap()).unwrap()
    }

    /// The segments round the grid, in the band between it and the city's edge.
    fn ring(c: &StarterCity) -> Vec<Segment> {
        c.ring()
    }

    /// The street along the band at the west edge between the grid's first two rows.
    fn between() -> Vec<Segment> {
        vec![Segment::new([0, 1], [0, 2]).unwrap(), Segment::new([0, 2], [0, 3]).unwrap()]
    }

    #[test]
    fn streets_can_be_built_round_the_grid_and_nowhere_on_a_street() {
        let c = city();
        let (xs, ys) = c.lattice();
        assert_eq!(xs, [100.0, 200.0, 260.0, 320.0, 380.0, 440.0, 500.0, 560.0, 660.0]);
        assert_eq!(ys, xs);
        let ring = ring(&c);
        assert_eq!(ring.len(), 32);
        assert!(ring.iter().all(|s| [s.a, s.b].iter().all(|p| [0, 8].contains(&p[0]) || [0, 8].contains(&p[1]))));
        assert!(!c.buildable().contains(&Segment::new([0, 1], [1, 1]).unwrap()), "the edge of a gate's street");
        assert_eq!(Segment::new([0, 1], [1, 2]), None);
        assert_eq!(c.build_refusal(&ring), None);
        assert_eq!(c.build_refusal(&ring[..1]).unwrap(), "the street would end at [0, 0] with nothing to meet");
        let between = between();
        assert_eq!(c.build_refusal(&between), None);
        assert_eq!(c.build_refusal(&between[..1]).unwrap(), "the street would end at [0, 2] with nothing to meet");
        assert!(c.build_refusal(&[between[0], between[0]]).is_some());
        assert!(c.build_refusal(&[Segment::new([1, 0], [1, 1]).unwrap()]).is_some());
        let spur = Segment::new([2, 0], [2, 1]).unwrap();
        assert!(c.buildable().contains(&spur) && c.block_of(spur).is_none(), "a street from the band to the grid between two");
    }

    #[test]
    fn a_street_is_demolished_only_where_none_left_would_end_at_nothing() {
        let mut c = city();
        c.built = ring(&c);
        assert_eq!(c.demolish_refusal(&c.built.clone()), None);
        let corner = c.built.iter().copied().find(|s| s.a == [0, 0]).unwrap();
        assert_eq!(c.demolish_refusal(&[corner]).unwrap(), "a street would be left ending at [0, 0] with nothing to meet");
        let between = between();
        assert_eq!(c.demolish_refusal(&between), None);
        assert!(c.demolish_refusal(&between[..1]).is_some());
        c.built.retain(|s| !between.contains(s));
        assert!(c.demolish_refusal(&between).is_some());
        assert_eq!(c.lane_metres(&between), 120.0 * 4.0);
    }

    #[test]
    fn a_ring_keeps_the_founded_links_and_gates_and_gives_way_to_them() {
        let mut c = city();
        let before = c.plan();
        c.built = ring(&c);
        let p = c.plan();
        let (g, f) = (&p.graph, &before.graph);
        // Each street the ring crosses is cut where it does, twice each way, and the ring runs
        // between them, one link each way, or two round a corner.
        assert_eq!((g.link_count(), g.junction_count()), (80 + 32 + 40, 32 + 20));
        assert_eq!(format!("{:?}", p.gates), format!("{:?}", before.gates));
        for l in (0..80).map(LinkId) {
            assert!(g.link(l).from == f.link(l).from || g.link(l).to == f.link(l).to, "link {l:?}");
            assert_eq!(heading(g, l), heading(f, l));
        }
        let exits: Vec<LinkId> = p.gates.iter().map(|g| g.exit).collect();
        for lane in (0..g.lane_count()).map(LaneId) {
            assert!(!g.successors(lane).is_empty() || exits.contains(&g.lane(lane).link), "{lane:?} leads nowhere");
        }
        // The band's junctions give way rather than run signals.
        assert_eq!(p.lines.len(), before.lines.len());
        let ring_links = |l: LaneId| g.lane(l).link.0 >= 112;
        for (lane, to) in &p.yields {
            if ring_links(*lane) {
                assert!(to.iter().any(|&o| !ring_links(o)), "{lane:?} on the ring gives way to nothing founded");
            }
        }
        assert!(p.yields.iter().filter(|y| ring_links(y.0)).count() >= 16 * 2 * c.grid.lanes);
    }

    #[test]
    fn a_built_junction_the_player_signals_has_lines_on_every_approach() {
        let mut c = city();
        c.built = ring(&c);
        assert_eq!((c.control([0, 1]), c.control([1, 1])), (Control::GiveWay, Control::Signals));
        let given = c.plan();
        c.controls.push(([0, 1], Control::Signals));
        let p = c.plan();
        let at = (0..p.graph.junction_count()).map(JunctionId).find(|&j| p.graph.junction(j).position == c.point([0, 1])).unwrap();
        let into: Vec<LaneId> = (0..p.graph.lane_count()).map(LaneId).filter(|&l| p.graph.link(p.graph.lane(l).link).to == at).collect();
        assert_eq!(p.lines.len(), given.lines.len() + into.len());
        assert!(p.yields.len() < given.yields.len());
    }

    #[test]
    fn a_street_across_a_block_cuts_it_in_two_and_takes_its_strip() {
        let mut c = city();
        // Up the middle of the south-west block, from the first row's street to the second's.
        let cut = vec![Segment::new([2, 1], [2, 2]).unwrap(), Segment::new([2, 2], [2, 3]).unwrap()];
        assert!(cut.iter().all(|s| c.buildable().contains(s) && c.block_of(*s) == Some((1, 1))));
        assert_eq!(c.build_refusal(&cut[..1]).unwrap(), "the street would end at [2, 2] with nothing to meet");
        assert_eq!(c.build_refusal(&cut), None);
        let across = [Segment::new([1, 2], [2, 2]).unwrap(), Segment::new([2, 2], [3, 2]).unwrap()];
        assert_eq!(
            c.build_refusal(&[cut.clone(), across[..1].to_vec()].concat()).unwrap(),
            "the street would cross the block at column 1, row 1 only part way"
        );
        assert_eq!(c.build_refusal(&[cut.clone(), across.to_vec()].concat()), None);
        assert_eq!(c.default_control([2, 1]), Control::Signals);
        let (before, ends) = (c.plan().graph.clone(), c.ends().len());
        let homes = |c: &StarterCity| {
            c.demand.blocks.iter().filter(|b| (b.column, b.row) == (1, 1)).map(|b| (b.part, b.dwellings.unwrap())).collect::<Vec<_>>()
        };
        assert_eq!(homes(&c), [(Part::Whole, 240.0)]);
        c.open(&cut);
        assert_eq!(c.cut(1, 1), Some(vec![Part::West, Part::East]));
        let strip = c.strip();
        assert!(strip > 0.0 && strip < 0.5);
        let half = 240.0 * (1.0 - strip) / 2.0;
        assert_eq!(homes(&c), [(Part::West, half), (Part::East, half)]);
        // The two streets it meets are cut, each way, and it runs between them, one link each way.
        let g = c.plan().graph.clone();
        assert_eq!((g.link_count(), g.junction_count()), (before.link_count() + 6, before.junction_count() + 2));
        assert_eq!(c.ends().len(), ends + 1);
        let (west, east) = (c.kerbs_of(1, 1, Part::West), c.kerbs_of(1, 1, Part::East));
        assert_eq!((west.len(), east.len()), (4, 4));
        assert!(west.iter().all(|l| !east.contains(l)));
        assert_eq!(c.kerbs(1, 1), [west, east].concat());
        assert!(c.ends().iter().any(|e| e.place == Place::Block(1, 1, Part::East) && e.on.len() == 4));
        // The block south of the second row's street keeps its kerbs, one of them now cut in two.
        assert_eq!(c.kerbs(1, 2).len(), 5);
        // Taken down, the block is whole again, without the strip.
        c.take_down(&cut);
        assert_eq!(homes(&c), [(Part::Whole, 2.0 * half)]);
        assert_eq!((c.cut(1, 1), c.ends().len(), c.plan().graph.link_count()), (None, ends, before.link_count()));
    }

    #[test]
    fn a_second_street_across_a_block_cuts_it_in_quarters_and_taken_down_leaves_halves() {
        let mut c = city();
        let up = [Segment::new([2, 1], [2, 2]).unwrap(), Segment::new([2, 2], [2, 3]).unwrap()];
        let across = [Segment::new([1, 2], [2, 2]).unwrap(), Segment::new([2, 2], [3, 2]).unwrap()];
        let homes = |c: &StarterCity| {
            c.demand.blocks.iter().filter(|b| (b.column, b.row) == (1, 1)).map(|b| (b.part, b.dwellings.unwrap())).collect::<Vec<_>>()
        };
        let (ends, keep) = (c.ends().len(), 1.0 - c.strip());
        c.open(&up);
        c.open(&across);
        let quarters = [Part::SouthWest, Part::SouthEast, Part::NorthWest, Part::NorthEast];
        assert_eq!(c.cut(1, 1), Some(quarters.to_vec()));
        let quarter = 240.0 * keep * keep / 4.0;
        let got = homes(&c);
        assert_eq!(got.iter().map(|h| h.0).collect::<Vec<_>>(), quarters);
        assert!(got.iter().all(|h| (h.1 - quarter).abs() < 1e-9), "{got:?}");
        assert_eq!(c.ends().len(), ends + 3);
        let kerbs: Vec<Vec<LinkId>> = quarters.iter().map(|&q| c.kerbs_of(1, 1, q)).collect();
        assert!(kerbs.iter().all(|k| k.len() == 4));
        assert_eq!(c.kerbs(1, 1), kerbs.concat());
        // Both at once cut the same.
        let mut both = city();
        both.open(&[up, across].concat());
        assert_eq!(homes(&both), got);
        // A street left part way across is refused; taking one street down leaves halves.
        assert_eq!(c.demolish_refusal(&across[..1]).unwrap(), "a street would be left crossing the block at column 1, row 1 only part way");
        c.take_down(&across);
        assert_eq!(c.cut(1, 1), Some(vec![Part::West, Part::East]));
        assert!(homes(&c).iter().all(|h| (h.1 - 2.0 * quarter).abs() < 1e-9));
        assert_eq!(c.ends().len(), ends + 1);
    }

    #[test]
    fn works_take_a_through_lane_each_way_from_the_street_they_meet() {
        let mut c = city();
        let f = c.plan().graph.clone();
        c.works = between();
        let g = c.plan().graph.clone();
        let met: Vec<LinkId> = (0..80).map(LinkId).filter(|&l| g.link(l).lanes.len() != f.link(l).lanes.len()).collect();
        assert_eq!(met.len(), 4, "{met:?}");
        for l in met {
            assert_eq!(g.link(l).lanes.len() + 1, f.link(l).lanes.len());
            assert_eq!(g.junction(g.link(l).from).position[0].min(g.junction(g.link(l).to).position[0]), 0.0);
        }
        assert_eq!(g.link_count(), 80);
    }

    /// Everything the city lays out, as text: the lane graph, lines, gates, conflicts and yields
    /// of its plan, its walkway and crossings, and every block's kerbs.
    fn laid_out(c: &StarterCity) -> String {
        use std::fmt::Write;
        let p = c.plan();
        let g = &p.graph;
        let mut s = String::new();
        for j in 0..g.junction_count() {
            writeln!(s, "junction {:?}", g.junction(JunctionId(j)).position).unwrap();
        }
        for l in 0..g.link_count() {
            let k = g.link(LinkId(l));
            writeln!(s, "link {} {} {} {}", k.from.0, k.to.0, k.length, k.lanes.len()).unwrap();
        }
        for n in 0..g.lane_count() {
            writeln!(s, "lane {:?}", g.successors(LaneId(n)).iter().map(|x| x.0).collect::<Vec<_>>()).unwrap();
        }
        for l in &p.lines {
            writeln!(s, "line {} {} {} {} {} {} {:?}", l.lane.0, l.cycle, l.offset, l.green_start, l.green_end, l.amber, l.hold).unwrap();
        }
        for gate in &p.gates {
            writeln!(s, "gate {gate:?}").unwrap();
        }
        writeln!(s, "conflicts {:?}", p.conflicts).unwrap();
        writeln!(s, "yields {:?}", p.yields).unwrap();
        let (w, crossings) = c.walkway();
        for n in 0..w.node_count() {
            writeln!(s, "node {:?} {:?}", w.node(n), w.ways(n)).unwrap();
        }
        writeln!(s, "walls {:?}", w.walls()).unwrap();
        writeln!(s, "ends {:?}", w.ends()).unwrap();
        for x in &crossings {
            writeln!(s, "crossing {x:?}").unwrap();
        }
        for r in 1..c.grid.rows {
            for col in 1..c.grid.columns {
                writeln!(s, "kerbs {col} {r} {:?} {:?}", c.cut(col, r), c.kerbs(col, r)).unwrap();
            }
        }
        s
    }

    /// FNV-1a over `text`.
    fn digest(text: &str) -> u64 {
        text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
    }

    /// The grid maps lay out as they did before the geometry layer: each case's digest was
    /// recorded at the commit that introduced this test, from the plan as `plan()` then laid it.
    /// A case that fails writes what it laid out to `target/laid-out-<case>.txt`, for the diff.
    #[test]
    fn the_grid_maps_lay_out_as_they_did() {
        let root = pack::repo_root().unwrap();
        let larger = || StarterCity::parse(&std::fs::read_to_string(root.join("larger-city.toml")).unwrap()).unwrap();
        let up = [Segment::new([2, 1], [2, 2]).unwrap(), Segment::new([2, 2], [2, 3]).unwrap()];
        let across = [Segment::new([1, 2], [2, 2]).unwrap(), Segment::new([2, 2], [3, 2]).unwrap()];
        let cases: Vec<(&str, StarterCity, u64)> = vec![
            ("starter", city(), 0x8f1b7e4b18aba1cd),
            (
                "starter-ring",
                {
                    let mut c = city();
                    c.open(&ring(&c));
                    c
                },
                0xfdce548a74c84709,
            ),
            (
                "starter-halves",
                {
                    let mut c = city();
                    c.open(&up);
                    c
                },
                0xdb3be399b30a5f23,
            ),
            (
                "starter-quarters",
                {
                    let mut c = city();
                    c.open(&up);
                    c.open(&across);
                    c
                },
                0x4297fe74fb0ef921,
            ),
            (
                "starter-works",
                {
                    let mut c = city();
                    c.works = between();
                    c
                },
                0x2bf709c73848383e,
            ),
            (
                "starter-signalled-band",
                {
                    let mut c = city();
                    c.open(&between());
                    c.controls.push(([0, 2], Control::Signals));
                    c
                },
                0xdcca878dae435900,
            ),
            ("larger", larger(), 0xef245dda6c7ef7d4),
            (
                "larger-ring",
                {
                    let mut c = larger();
                    c.open(&ring(&c));
                    c
                },
                0xd5c8f9b129a82c39,
            ),
        ];
        let mut wrong = Vec::new();
        for (name, c, want) in cases {
            let text = laid_out(&c);
            let got = digest(&text);
            if got != want {
                let _ = std::fs::write(root.join(format!("target/laid-out-{name}.txt")), &text);
                wrong.push(format!("{name}: {got:#x}, recorded {want:#x}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn the_layout_s_faces_are_the_blocks_and_their_parts() {
        let mut c = city();
        let Grid { columns, rows, block, edge, .. } = c.grid;
        // The face round the middle of a block's part, by its kerbs, sorted; and the kerbs the
        // city gives the part, sorted the same.
        let face = |c: &StarterCity, column: usize, row: usize, part: Part| -> Vec<usize> {
            let [w, s, e, n] = part.span();
            let at = [edge + ((column - 1) as f64 + (w + e) / 2.0) * block, edge + ((row - 1) as f64 + (s + n) / 2.0) * block];
            let net = c.layout();
            let inside = |f: &&plan::Face| {
                (0..2).all(|k| {
                    let (lo, hi) = f.polygon.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[k]), hi.max(p[k])));
                    lo < at[k] && at[k] < hi
                })
            };
            let found: Vec<&plan::Face> = net.faces.iter().filter(inside).collect();
            assert_eq!(found.len(), 1, "faces round {at:?}: {found:?}");
            let mut kerbs = found[0].kerbs.clone();
            kerbs.sort_unstable();
            kerbs
        };
        let kerbs = |c: &StarterCity, column: usize, row: usize, part: Part| -> Vec<usize> {
            let mut kerbs: Vec<usize> = c.kerbs_of(column, row, part).into_iter().map(|l| l.0).collect();
            kerbs.sort_unstable();
            kerbs
        };
        let net = c.layout();
        assert_eq!(net.faces.len(), (columns - 1) * (rows - 1));
        assert!(
            net.faces.iter().all(|f| (f.area - block * block).abs() < 1e-6),
            "{:?}",
            net.faces.iter().map(|f| f.area).collect::<Vec<_>>()
        );
        for column in 1..columns {
            for row in 1..rows {
                assert_eq!(face(&c, column, row, Part::Whole), kerbs(&c, column, row, Part::Whole), "block {column}, {row}");
            }
        }
        // Cut into quarters, each quarter is a face with the kerbs the city gives it; and into
        // halves.
        let up = [Segment::new([2, 1], [2, 2]).unwrap(), Segment::new([2, 2], [2, 3]).unwrap()];
        let across = [Segment::new([1, 2], [2, 2]).unwrap(), Segment::new([2, 2], [3, 2]).unwrap()];
        c.open(&[up, across].concat());
        assert_eq!(c.layout().faces.len(), (columns - 1) * (rows - 1) + 3);
        for part in [Part::SouthWest, Part::SouthEast, Part::NorthWest, Part::NorthEast] {
            assert_eq!(face(&c, 1, 1, part), kerbs(&c, 1, 1, part), "{part:?}");
        }
        c.take_down(&across);
        assert_eq!(c.layout().faces.len(), (columns - 1) * (rows - 1) + 1);
        for part in [Part::West, Part::East] {
            assert_eq!(face(&c, 1, 1, part), kerbs(&c, 1, 1, part), "{part:?}");
        }
    }
}
