//! The starter city: a grid of two-way streets with a fixed-time signal at every junction,
//! built from `starter-city.toml`. Its values are level content, not model values.
//!
//! The city drives on the right, so the turn across oncoming traffic is the left. Every approach
//! to a junction has a left-turn lane outside its through lanes, and left turns go on their own
//! arrow while oncoming traffic is held. Where the level makes them permissive too, their green
//! runs on through their street's through green, and a driver turning then gives way to
//! oncoming traffic, by a gap acceptance the caller gives. Right turns go from the kerb lane on
//! the through green, and never on red. Plan positions are drawn with y up.

use binding::KerbSplit;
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
    /// The grid the city was founded on; or, where it was founded on a free [`map`](Self::map),
    /// that map's lanes, lane width and sidewalk alone, with no columns, rows, block or edge,
    /// which [`parse`](Self::parse) fills in and [`map`](Self::map) leaves out.
    #[serde(default, skip_serializing_if = "Grid::is_unfounded")]
    pub grid: Grid,
    /// The free map the city was founded on, where it was not founded on a grid: its streets by
    /// name and points, and the blocks between them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<Map>,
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
    /// The streets built by points on the plan, open, in the order built, which the game builds
    /// and the level does not, though a map the game saved holds them, each a `[[street]]` with
    /// its `points`; see [`Street`].
    #[serde(default, rename = "street", skip_serializing_if = "Vec::is_empty")]
    pub streets: Vec<Street>,
    /// The streets built by points and not yet open: like [`works`](Self::works), each takes a
    /// through lane, each way, from a street it will meet where no junction is laid yet.
    #[serde(skip)]
    pub street_works: Vec<Street>,
    /// What the player has chosen to control a built street's junction with, by its point on
    /// the plan, m, where the point is none of the lattice's; one not chosen takes
    /// [`default_control_at`](Self::default_control_at). A map the game saved holds them, each
    /// a `[[junction]]` with its point `at` and its `control`.
    #[serde(default, rename = "junction", with = "chosen", skip_serializing_if = "Vec::is_empty")]
    pub junctions: Vec<([f64; 2], Control)>,
    /// How a block's trips to the other blocks fall off with the time between them, which the
    /// game sets ([`settled`](crate::settled)) and the level does not: none unless set, every
    /// destination then drawing by its attraction alone.
    #[serde(skip)]
    pub deterrence: Option<Deterrence>,
    /// How a block's trips divide among its kerbs ([`End::share`]), which the game sets from
    /// the gameplay default kerb-split, frontage, and the level does not: equal unless set.
    #[serde(skip)]
    pub kerb_split: KerbSplit,
    /// The plan last laid, and what it was laid from, which `plan` reads. A copy of the
    /// city shares it, and either lays the plan again when its own state asks.
    #[serde(skip)]
    pub laid: Laid,
}

/// What the plan is laid from: the grid or the map, the signals, and the streets built, being
/// built and controlled, on the lattice and by points. Anything else on the city may change
/// without the plan changing.
type LaidFrom = (
    Grid,
    Option<Map>,
    Signals,
    Vec<Segment>,
    Vec<Segment>,
    Vec<([usize; 2], Control)>,
    Vec<Street>,
    Vec<Street>,
    Vec<([f64; 2], Control)>,
);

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

/// A street built by points on the plan, m from the city's south-west corner, y up, rather than
/// along the lattice: it runs from its first point to its last through each between, and makes
/// a junction wherever it meets another street. Each stretch between two of its points runs
/// across or up.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Street {
    pub points: Vec<[f64; 2]>,
    /// The radius, m, of the bend at each point between the first and the last, in order. A point
    /// where the street turns is a [`Bend`], taken at its radius or, where none is given, at the
    /// gameplay default. Empty, and every bend takes the default.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bends: Vec<f64>,
}

/// A bend: a point between a street's first and last where the plan makes a junction of two legs
/// that turn, with no control, or a cul-de-sac's head, where a street ends within a block and
/// turns back on itself. Each piece either side of it is capped at the speed the pack's
/// fastest-path relation gives for its radius; no arc is laid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bend {
    /// The radius the street gives it, m, if it does; else it is taken at the gameplay default,
    /// a bend's or a cul-de-sac's head's.
    pub radius: Option<f64>,
    /// How far the street turns at it, radians; straight on would be 0, and a head turns π.
    pub deflection: f64,
    /// Whether it is a cul-de-sac's head: a junction of one leg, not on the city's edge, where
    /// the street's lanes in run on into its lanes out.
    pub head: bool,
}

/// Intersections per area, the share of them that are four-way, and the size of the blocks the
/// streets enclose: over the city, and around each of its blocks within a buffer of the block's
/// centre clipped to the city's extent, so a block at the edge is read over the ground the city
/// has. A junction counts where `legs` or more legs meet, so a bend, a gate and a dead end do not;
/// it is four-way where four or more meet. A block is a face of the plan, the ground between the
/// middle lines of the streets round it, so a street cut across a block makes two; within a
/// buffer, the faces whose centres lie in it. The measures are land-use-activity's design
/// dimension's three as the engine reads them; they are reported and adjust nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignDensity {
    /// The intersections across the city.
    pub intersections: usize,
    /// The city's area, m².
    pub area: f64,
    /// Intersections per m² over the city.
    pub density: f64,
    /// The intersections across the city where four or more legs meet.
    pub four_way: usize,
    /// The share of the city's intersections that are four-way, or none where it has none.
    pub four_way_share: Option<f64>,
    /// The size of the faces the city's streets enclose, or none where they enclose none.
    pub block_size: Option<BlockSize>,
    /// Each block's, in the order of [`StarterCity::cells`].
    pub blocks: Vec<BlockDesignDensity>,
}

/// The size of the blocks the streets enclose, as the mean over the faces counted: a face's
/// area is the ground between the middle lines of the streets round it, and its perimeter runs
/// round its outline, a cul-de-sac's slit left out. Average block size is the first of the three
/// measures land-use-activity's design node quotes; the corpus holds no elasticity to it, so the
/// measure stands beside nothing and adjusts nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockSize {
    /// The faces counted.
    pub faces: usize,
    /// Their mean area, m².
    pub mean_area: f64,
    /// Their mean perimeter, m.
    pub mean_perimeter: f64,
}

impl BlockSize {
    /// The mean over `faces`, or none where there are none.
    fn over<'a>(faces: impl Iterator<Item = &'a plan::Face>) -> Option<Self> {
        let (mut n, mut area, mut perimeter) = (0, 0.0, 0.0);
        for face in faces {
            let outline = face.outline();
            n += 1;
            area += face.area;
            perimeter += outline.iter().zip(outline.iter().cycle().skip(1)).map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1])).sum::<f64>();
        }
        (n > 0).then(|| BlockSize { faces: n, mean_area: area / n as f64, mean_perimeter: perimeter / n as f64 })
    }
}

/// One block's design measures: the intersections within the buffer of its centre, over the
/// buffer's area within the city, the share of them that are four-way, and the size of the faces
/// whose centres lie within the buffer.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockDesignDensity {
    pub column: usize,
    pub row: usize,
    /// The block's centre, m on the plan.
    pub centre: [f64; 2],
    /// The intersections within the buffer of the centre.
    pub intersections: usize,
    /// The buffer's area within the city, m².
    pub area: f64,
    /// Intersections per m².
    pub density: f64,
    /// The intersections within the buffer where four or more legs meet.
    pub four_way: usize,
    /// The share of the intersections within the buffer that are four-way, or none where there
    /// are none.
    pub four_way_share: Option<f64>,
    /// The size of the faces whose centres lie within the buffer, or none where none does.
    pub block_size: Option<BlockSize>,
}

/// Why `bends` are no radii for a street through `points`, if they are not: one for each point
/// between the first and the last, each more than 0 m, and the arcs at both ends of a stretch
/// fitting along it, an arc of radius r turning θ running r·tan(θ/2) from its corner along each
/// straight.
fn bends_refusal(points: &[[f64; 2]], bends: &[f64]) -> Option<String> {
    if bends.is_empty() {
        return None;
    }
    if bends.len() + 2 != points.len() {
        return Some(format!("a street through {} points has {} bends, not {}", points.len(), points.len().saturating_sub(2), bends.len()));
    }
    if let Some(r) = bends.iter().find(|r| !(**r > 0.0 && r.is_finite())) {
        return Some(format!("a bend's radius is more than 0 m, not {r}"));
    }
    let tangent: Vec<f64> = (1..points.len() - 1)
        .map(|i| {
            let (p, q, r) = (points[i - 1], points[i], points[i + 1]);
            let turn = wrap((r[1] - q[1]).atan2(r[0] - q[0]) - (q[1] - p[1]).atan2(q[0] - p[0])).abs();
            bends[i - 1] * (turn / 2.0).tan()
        })
        .collect();
    for (k, w) in points.windows(2).enumerate() {
        let length = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let needed = k.checked_sub(1).map_or(0.0, |i| tangent[i]) + tangent.get(k).copied().unwrap_or(0.0);
        if needed > length + plan::RESOLUTION {
            return Some(format!(
                "the bends either side of the stretch from {:?} to {:?} need {needed:.0} m of it, and it runs {length:.0} m",
                w[0], w[1]
            ));
        }
    }
    None
}

impl Street {
    /// The street's length, m, point to point.
    pub fn length(&self) -> f64 {
        self.points.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum()
    }

    /// Whether the street passes `p`: at one of its points or along a stretch between two,
    /// within the plan's resolution.
    pub fn passes(&self, p: [f64; 2]) -> bool {
        self.points.windows(2).any(|w| on_stretch(w[0], w[1], p))
    }
}

/// What a street built by points is held to: the least distance, m, between a junction it makes
/// and the next along any street it meets, and the least angle, degrees, at which it may meet
/// another street or bend. Both are gameplay defaults; 0 holds it to neither.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreetLimits {
    pub least_spacing: f64,
    pub least_angle: f64,
}

impl StreetLimits {
    /// Held to nothing, as a map's own streets are.
    pub const NONE: Self = Self { least_spacing: 0.0, least_angle: 0.0 };
}

/// Whether `a` and `b` are one point, within the plan's resolution.
fn near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < plan::RESOLUTION && (a[1] - b[1]).abs() < plan::RESOLUTION
}

/// Whether `p` lies on the stretch from `a` to `b`, its ends included, within the plan's
/// resolution.
fn on_stretch(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> bool {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let n = dx.hypot(dy);
    if n == 0.0 {
        return near(a, p);
    }
    let off = ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / n;
    let d = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / n;
    off < plan::RESOLUTION && d > -plan::RESOLUTION && d < n + plan::RESOLUTION
}

/// Twice the signed area of the triangle `o`, `a`, `b`: positive when `b` is left of `o` to `a`.
fn turn(o: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

/// `polygon`, a face's corners clockwise, drawn in by `d` on every side: each side moved in, to
/// its right as the polygon runs clockwise, and each corner where two moved sides meet. A point
/// along a straight side, where a street meets it, moves in with the side. Where a corner is too
/// sharp for its moved sides to meet, None.
fn inset_polygon(polygon: &[[f64; 2]], d: f64) -> Option<Vec<[f64; 2]>> {
    inset_polygon_by(polygon, &vec![d; polygon.len()])
}

/// The area, m², of the disc of radius `r` about `c` that lies within the rectangle from the
/// origin to `size`: the chord within the rectangle, integrated across the disc in 4096 slices.
fn disc_in_rectangle(c: [f64; 2], r: f64, size: [f64; 2]) -> f64 {
    let (lo, hi) = ((c[0] - r).max(0.0), (c[0] + r).min(size[0]));
    if hi <= lo {
        return 0.0;
    }
    let n = 4096;
    let dx = (hi - lo) / n as f64;
    (0..n)
        .map(|i| {
            let x = lo + (i as f64 + 0.5) * dx;
            let half = (r * r - (x - c[0]).powi(2)).max(0.0).sqrt();
            ((c[1] + half).min(size[1]) - (c[1] - half).max(0.0)).max(0.0) * dx
        })
        .sum()
}

/// The proper corners of `polygon`: its vertices less those a straight side runs through,
/// where a street meets the side.
fn corners_of(polygon: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let n = polygon.len();
    (0..n)
        .filter(|&i| {
            let (a, b, c) = (polygon[(i + n - 1) % n], polygon[i], polygon[(i + 1) % n]);
            let scale = (b[0] - a[0]).hypot(b[1] - a[1]) * (c[0] - b[0]).hypot(c[1] - b[1]);
            scale > 0.0 && turn(a, b, c).abs() > 1e-9 * scale
        })
        .map(|i| polygon[i])
        .collect()
}

/// Whether `p` lies on the edge of a city of `size`, within the plan's resolution.
fn at_edge(p: [f64; 2], size: [f64; 2]) -> bool {
    let tol = plan::RESOLUTION;
    p[0] < tol || p[0] > size[0] - tol || p[1] < tol || p[1] > size[1] - tol
}

/// Whether `p` lies within `polygon`.
fn within(polygon: &[[f64; 2]], p: [f64; 2]) -> bool {
    let mut inside = false;
    for (a, b) in polygon.iter().zip(polygon.iter().cycle().skip(1)) {
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            inside = !inside;
        }
    }
    inside
}

/// Whether junction `j` of `net`, the streets of a city of `size`, is a street's end stranded
/// outside the blocks: one leg, not on the city's edge, where it would be a gate, and its link a
/// kerb of no face, so the street ends in a band beside the edge. A street's end within a block
/// is its cul-de-sac's head.
fn stranded_at(net: &plan::Network, j: usize, size: [f64; 2]) -> bool {
    let junction = &net.junctions[j];
    let [leg] = junction.legs.as_slice() else { return false };
    !at_edge(junction.at, size) && !net.faces.iter().any(|f| f.kerbs.contains(&leg.out))
}

/// The point where a street of `net` ends stranded outside the blocks, if one does
/// ([`stranded_at`]).
fn stranded(net: &plan::Network, size: [f64; 2]) -> Option<[f64; 2]> {
    (0..net.junctions.len()).find(|&j| stranded_at(net, j, size)).map(|j| net.junctions[j].at)
}

/// Whether a cul-de-sac's head at junction `j` of `net` has room to turn in: it lies within its
/// block's outline drawn in by `d`, a street's width and two sidewalks, so the kerb round the
/// head and the building line round that are clear of the block's other streets and theirs.
fn head_room(net: &plan::Network, j: usize, d: f64) -> bool {
    let junction = &net.junctions[j];
    let Some(face) = net.faces.iter().find(|f| f.kerbs.contains(&junction.legs[0].out)) else { return false };
    let outline = face.outline();
    inset_area(&outline, d) > 0.0 && inset_polygon(&corners_of(&outline), d).is_some_and(|room| within(&room, junction.at))
}

/// A point inside `face`: its centroid where that lies inside it, or else a point a metre in
/// from the middle of one of its sides.
fn inside(face: &plan::Face) -> [f64; 2] {
    let c = face.centre();
    if face.contains(c) {
        return c;
    }
    let n = face.polygon.len();
    for i in 0..n {
        let (a, b) = (face.polygon[i], face.polygon[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy);
        // The polygon runs clockwise, so its right normal points in.
        let p = [(a[0] + b[0]) / 2.0 + dy / len, (a[1] + b[1]) / 2.0 - dx / len];
        if face.contains(p) {
            return p;
        }
    }
    c
}

/// The bands between a free map's streets and its edge, which `size` gives: the regions the
/// plan's faces leave out, each a polygon traced clockwise, from a gate along the streets with
/// the band on the right to the gate it comes to, then back along the edge through the map's
/// corners between; with, for each side from a vertex to the next, whether it runs along the
/// edge. Each gate starts the band on the right of its street, so each band is traced once.
fn bands(net: &plan::Network, size: [f64; 2]) -> Vec<(Vec<[f64; 2]>, Vec<bool>)> {
    let [width, height] = size;
    let tol = plan::RESOLUTION;
    let round = 2.0 * (width + height);
    // How far round the edge a point on it lies, clockwise from the south-west corner.
    let along = |p: [f64; 2]| -> f64 {
        if p[0] < tol {
            p[1]
        } else if p[1] > height - tol {
            height + p[0]
        } else if p[0] > width - tol {
            height + width + (height - p[1])
        } else {
            2.0 * height + width + (width - p[0])
        }
    };
    let corners = [([0.0, height], height), ([width, height], height + width), ([width, 0.0], 2.0 * height + width), ([0.0, 0.0], 0.0)];
    let mut bands = Vec::new();
    for gate in net.junctions.iter().filter(|j| j.legs.len() == 1 && at_edge(j.at, size)) {
        let mut polygon = vec![gate.at];
        let mut edge = vec![false];
        let mut link = gate.legs[0].out;
        let end = loop {
            let j = net.links[link].to;
            let junction = &net.junctions[j];
            if junction.legs.len() == 1 && at_edge(junction.at, size) {
                break junction;
            }
            polygon.push(junction.at);
            edge.push(false);
            // Arrived by leg `a`, leave by the next anticlockwise: the rightmost turn.
            let a = junction.legs.iter().position(|leg| leg.into == link).expect("a link arrives at a junction by one of its legs");
            link = junction.legs[(a + 1) % junction.legs.len()].out;
        };
        polygon.push(end.at);
        edge.push(true);
        let (from, to) = (along(end.at), along(gate.at));
        let gap = (to - from).rem_euclid(round);
        let mut between: Vec<(f64, [f64; 2])> = corners
            .iter()
            .filter_map(|&(c, at)| {
                let offset = (at - from).rem_euclid(round);
                (offset > 0.0 && offset < gap).then_some((offset, c))
            })
            .collect();
        between.sort_by(|x, y| x.0.total_cmp(&y.0));
        for (_, c) in between {
            polygon.push(c);
            edge.push(true);
        }
        bands.push((polygon, edge));
    }
    bands
}

/// [`inset_polygon`] with each side drawn in by its own distance, `by[i]` the side from corner
/// `i` to the next: on a free map the ground at the city's edge is drawn in from its streets
/// and not from the edge.
fn inset_polygon_by(polygon: &[[f64; 2]], by: &[f64]) -> Option<Vec<[f64; 2]>> {
    let n = polygon.len();
    // Each side's unit direction and its right normal, the way in.
    let side = |i: usize| {
        let (a, b) = (polygon[i], polygon[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy);
        ([dx / len, dy / len], [dy / len, -dx / len])
    };
    let mut inset = Vec::with_capacity(n);
    for (i, &at) in polygon.iter().enumerate() {
        let ((u, p), (v, q)) = (side((i + n - 1) % n), side(i));
        let (dp, d) = (by[(i + n - 1) % n], by[i]);
        let det = p[0] * q[1] - p[1] * q[0];
        if det.abs() < 1e-9 {
            if u[0] * v[0] + u[1] * v[1] > 0.0 && dp == d {
                inset.push([at[0] + d * p[0], at[1] + d * p[1]]);
                continue;
            }
            return None;
        }
        if dp == d {
            inset.push([at[0] + d * (q[1] - p[1]) / det, at[1] + d * (p[0] - q[0]) / det]);
        } else {
            inset.push([at[0] + (dp * q[1] - d * p[1]) / det, at[1] + (d * p[0] - dp * q[0]) / det]);
        }
    }
    Some(inset)
}

/// [`inset_polygon_by`] for a polygon that may fold back on itself at a cul-de-sac's head: each
/// point drawn in, with the vertex it is drawn in from, and at a head, where the sides either side
/// of a vertex run back along one another, two points instead, each side's drawn in and carried
/// `by` past the head, so the inset runs round the head as a square cap. None where a corner is
/// too sharp, or two sides run on or back along one another drawn in by different distances.
fn inset_with_caps(polygon: &[[f64; 2]], by: &[f64]) -> Option<Vec<(usize, [f64; 2])>> {
    let n = polygon.len();
    let side = |i: usize| {
        let (a, b) = (polygon[i], polygon[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy);
        ([dx / len, dy / len], [dy / len, -dx / len])
    };
    let mut inset = Vec::with_capacity(n + 2);
    for (i, &at) in polygon.iter().enumerate() {
        let ((u, p), (v, q)) = (side((i + n - 1) % n), side(i));
        let (dp, d) = (by[(i + n - 1) % n], by[i]);
        let det = p[0] * q[1] - p[1] * q[0];
        if det.abs() < 1e-9 {
            if dp != d {
                return None;
            }
            if u[0] * v[0] + u[1] * v[1] > 0.0 {
                inset.push((i, [at[0] + d * p[0], at[1] + d * p[1]]));
            } else {
                inset.push((i, [at[0] + d * (p[0] + u[0]), at[1] + d * (p[1] + u[1])]));
                inset.push((i, [at[0] + d * (q[0] + u[0]), at[1] + d * (q[1] + u[1])]));
            }
        } else if dp == d {
            inset.push((i, [at[0] + d * (q[1] - p[1]) / det, at[1] + d * (p[0] - q[0]) / det]));
        } else {
            inset.push((i, [at[0] + (dp * q[1] - d * p[1]) / det, at[1] + (d * p[0] - dp * q[0]) / det]));
        }
    }
    Some(inset)
}

/// The area, m², left of `polygon`, a face's corners clockwise, drawn in by `d` on every side:
/// the ground between the kerbs of the streets round it, where `d` is half a street's width.
/// 0 where nothing is left, the face too narrow somewhere for its sides to be drawn in.
fn inset_area(polygon: &[[f64; 2]], d: f64) -> f64 {
    inset_area_by(polygon, &vec![d; polygon.len()])
}

/// [`inset_area`] with each side drawn in by its own distance, as [`inset_polygon_by`] draws it.
fn inset_area_by(polygon: &[[f64; 2]], by: &[f64]) -> f64 {
    let n = polygon.len();
    // The corners alone: a point along a straight side, where a street meets it, is not one.
    let proper: Vec<usize> = (0..n)
        .filter(|&i| {
            let (a, b, c) = (polygon[(i + n - 1) % n], polygon[i], polygon[(i + 1) % n]);
            let scale = (b[0] - a[0]).hypot(b[1] - a[1]) * (c[0] - b[0]).hypot(c[1] - b[1]);
            scale > 0.0 && turn(a, b, c).abs() > 1e-9 * scale
        })
        .collect();
    let corners: Vec<[f64; 2]> = proper.iter().map(|&i| polygon[i]).collect();
    let by: Vec<f64> = proper.iter().map(|&i| by[i]).collect();
    let n = corners.len();
    if n < 3 {
        return 0.0;
    }
    let Some(inset) = inset_polygon_by(&corners, &by) else { return 0.0 };
    // A side drawn in that runs the other way has crossed the one facing it: nothing is left.
    for i in 0..n {
        let (a, b) = (inset[i], inset[(i + 1) % n]);
        let (p, q) = (corners[i], corners[(i + 1) % n]);
        if (b[0] - a[0]) * (q[0] - p[0]) + (b[1] - a[1]) * (q[1] - p[1]) <= 0.0 {
            return 0.0;
        }
    }
    let twice: f64 = (0..n).map(|i| inset[i][0] * inset[(i + 1) % n][1] - inset[(i + 1) % n][0] * inset[i][1]).sum();
    // Clockwise, the signed area is negative.
    (-twice / 2.0).max(0.0)
}

/// How a built street's junction is controlled: by the city's fixed-time signals, or with the
/// street that was there first keeping its way and the others giving way to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Control {
    Signals,
    GiveWay,
}

/// The controls chosen, as a map holds them: a `[[control]]` or `[[junction]]` each, its point
/// `at`, on the lattice or the plan, and its `control`.
mod chosen {
    use super::Control;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    struct Chosen<P> {
        at: P,
        control: Control,
    }

    pub fn serialize<P: Serialize + Copy, S: Serializer>(controls: &[(P, Control)], s: S) -> Result<S::Ok, S::Error> {
        controls.iter().map(|&(at, control)| Chosen { at, control }).collect::<Vec<_>>().serialize(s)
    }

    pub fn deserialize<'de, P: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Vec<(P, Control)>, D::Error> {
        Ok(Vec::<Chosen<P>>::deserialize(d)?.into_iter().map(|c| (c.at, c.control)).collect())
    }
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize, Serialize)]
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
    /// Whether the city was founded on no grid, the grid holding only what a free map shares
    /// with it: no columns, and so no rows, block or edge.
    pub fn is_unfounded(&self) -> bool {
        self.columns == 0
    }

    /// Metres from the buildings beside a street to the middle of its through lanes each way,
    /// the nearer way's and then the farther's: across the sidewalk, then half or all but half
    /// of the street's through lanes each way and the one lane between them.
    pub fn facade_distances(&self) -> (f64, f64) {
        let (half, street) = (self.lanes as f64 * self.lane_width / 2.0, (2 * self.lanes + 1) as f64 * self.lane_width);
        (self.sidewalk + half, self.sidewalk + street - half)
    }
}

/// A map that is not a grid: the city's extent, m, with its south-west corner at the origin,
/// its streets' lanes, lane width and sidewalk, as a [`Grid`] has them, and the streets it was
/// founded with, each by name and by its points on the plan. A street runs from the edge, or
/// from another street, to the edge or another street, and the blocks are the faces between
/// them, named by a point inside each. A map holds it as `[map]` with a `[[map.street]]` each.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Map {
    /// The city's width and height, m.
    pub size: [f64; 2],
    /// Through lanes in each direction; an approach to a junction has a left-turn lane besides.
    pub lanes: usize,
    /// Metres a lane takes across the plan.
    pub lane_width: f64,
    /// Metres from a street's kerb to the buildings, on either side of every street.
    pub sidewalk: f64,
    /// The any-lane-turns trial, as [`Grid::any_lane_turns`] holds it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_lane_turns: bool,
    /// The streets the city was founded with, in the order laid: the first street at a junction
    /// is its first axis, and keeps its way where the junction gives way.
    #[serde(rename = "street")]
    pub streets: Vec<Founded>,
}

impl Map {
    /// The map's founded streets laid out alone, before anything is built: the junctions they
    /// make, and the faces between them, which are the city's blocks.
    fn layout(&self) -> Result<plan::Network, String> {
        let mut lay = plan::Layout::new();
        for street in &self.streets {
            lay.street(street.points.clone(), true);
        }
        lay.resolve()
    }

    /// Why the map founds no city, if it does not: its streets must lie within it, each from the
    /// edge or another street to the edge or another street, never along the edge or through a
    /// corner, joined to one another and reaching the edge at two gates or more, and must close
    /// off at least one block, every block and every band beside the edge having room for
    /// buildings between the sidewalks.
    fn refusal(&self) -> Result<(), String> {
        let [width, height] = self.size;
        if !(width > 0.0 && height > 0.0 && width.is_finite() && height.is_finite()) {
            return Err("map: the size must be positive".into());
        }
        if self.lanes == 0 || !(self.lane_width.is_finite() && self.lane_width > 0.0 && self.sidewalk.is_finite() && self.sidewalk > 0.0) {
            return Err("map: every count and length must be positive".into());
        }
        if self.streets.is_empty() {
            return Err("map: a city is founded with at least one street".into());
        }
        let tol = plan::RESOLUTION;
        let on_edge = |p: [f64; 2]| at_edge(p, self.size);
        let at_corner = |p: [f64; 2]| (p[0] < tol || p[0] > width - tol) && (p[1] < tol || p[1] > height - tol);
        for (i, street) in self.streets.iter().enumerate() {
            let name = &street.name;
            if name.trim().is_empty() {
                return Err("map: every street has a name".into());
            }
            if self.streets[..i].iter().any(|s| s.name == *name) {
                return Err(format!("map: two streets are named {name:?}"));
            }
            if street.points.len() < 2 {
                return Err(format!("map: the street {name:?} runs between two points or more"));
            }
            if let Some(e) = bends_refusal(&street.points, &street.bends) {
                return Err(format!("map: the street {name:?}: {e}"));
            }
            for &p in &street.points {
                if !p.iter().all(|v| v.is_finite()) || p[0] < -tol || p[0] > width + tol || p[1] < -tol || p[1] > height + tol {
                    return Err(format!("map: the street {name:?} leaves the map at {p:?}"));
                }
            }
            for &p in &street.points[1..street.points.len() - 1] {
                if on_edge(p) {
                    return Err(format!("map: the street {name:?} touches the edge at {p:?} between its ends"));
                }
            }
            for &p in [street.points[0], street.points[street.points.len() - 1]].iter() {
                if at_corner(p) {
                    return Err(format!("map: the street {name:?} ends at the map's corner {p:?}"));
                }
            }
            for w in street.points.windows(2) {
                let same = |f: &dyn Fn([f64; 2]) -> bool| f(w[0]) && f(w[1]);
                if same(&|p| p[0] < tol) || same(&|p| p[0] > width - tol) || same(&|p| p[1] < tol) || same(&|p| p[1] > height - tol) {
                    return Err(format!("map: the street {name:?} runs along the edge from {:?} to {:?}", w[0], w[1]));
                }
            }
        }
        let net = self.layout().map_err(|e| format!("map: {e}"))?;
        for j in &net.junctions {
            if on_edge(j.at) && j.legs.len() != 1 {
                return Err(format!("map: streets meet on the edge at {:?}", j.at));
            }
        }
        if let Some(at) = stranded(&net, self.size) {
            return Err(format!("map: a street ends at {at:?} on no other street and not within a block"));
        }
        let gates: Vec<usize> =
            (0..net.junctions.len()).filter(|&j| net.junctions[j].legs.len() == 1 && on_edge(net.junctions[j].at)).collect();
        if gates.len() < 2 {
            return Err("map: the streets reach the edge at fewer than two gates".into());
        }
        let mut reached = vec![false; net.junctions.len()];
        let mut stack = vec![gates[0]];
        reached[gates[0]] = true;
        while let Some(j) = stack.pop() {
            for leg in &net.junctions[j].legs {
                let k = net.links[leg.out].to;
                if !reached[k] {
                    reached[k] = true;
                    stack.push(k);
                }
            }
        }
        if let Some(j) = reached.iter().position(|&r| !r) {
            return Err(format!("map: the streets at {:?} are not joined to the rest", net.junctions[j].at));
        }
        if net.faces.is_empty() {
            return Err("map: the streets close off no block".into());
        }
        let grid = Grid { lanes: self.lanes, lane_width: self.lane_width, sidewalk: self.sidewalk, ..Grid::default() };
        let d = grid.street_width() / 2.0 + self.sidewalk;
        for face in &net.faces {
            if inset_area(&face.outline(), d) <= 0.0 {
                return Err(format!("map: the block at {:?} leaves no room for buildings between its streets' sidewalks", face.centre()));
            }
        }
        for (j, junction) in net.junctions.iter().enumerate() {
            if junction.legs.len() == 1 && !on_edge(junction.at) && !head_room(&net, j, 2.0 * d) {
                return Err(format!(
                    "map: the street's end at {:?} is too near the streets round its block for its turning head",
                    junction.at
                ));
            }
        }
        for (polygon, edge) in bands(&net, self.size) {
            if polygon[1..].iter().any(|&p| near(p, polygon[0])) {
                return Err(format!("map: the street from the gate at {:?} leads back to it", polygon[0]));
            }
            let by: Vec<f64> = edge.iter().map(|&e| if e { 0.0 } else { d }).collect();
            if inset_area_by(&polygon, &by) <= 0.0 {
                return Err(format!("map: the ground between the edge and the street at {:?} leaves no room for buildings", polygon[0]));
            }
        }
        Ok(())
    }
}

/// A street a free map was founded with: its name, which a site names its gate by, and its
/// points on the plan, m from the city's south-west corner, y up, as a [`Street`] has them.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Founded {
    pub name: String,
    pub points: Vec<[f64; 2]>,
    /// The radius, m, of the bend at each point between the first and the last, as a
    /// [`Street`] has them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bends: Vec<f64>,
}

/// A street a site names: by number on a grid, and by name on a free map.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum StreetName {
    Number(usize),
    Name(String),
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
    /// The side of the city the gate is on. Every site on a grid names one; on a free map a
    /// site names one only where its street meets the edge at both ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<Side>,
    /// The street: on a grid by number from 1, counted from the south on the west and east sides
    /// and from the west on the north and south; on a free map by name.
    pub street: StreetName,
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
    /// The block, from 1: counted from the west, and from the south. On a free map the level
    /// leaves them out and names the block by `at`, and [`StarterCity::parse`] numbers it, a
    /// block of the map's being its column, from 1 in the plan's order, at row 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub column: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub row: usize,
    /// A point inside the block, m on the plan, which names it on a free map; none on a grid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<[f64; 2]>,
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

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// Which of a block's parts a [`Block`]'s use stands on: the whole block, the half of one cut
/// by a street built across its middle, the quarter of one cut both ways, or, where the streets
/// built by points leave another shape, that shape by its centre ([`StarterCity::cut`]).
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
    /// A part none of the names above fits, by its centre on the plan, mm from the city's
    /// south-west corner.
    At([i64; 2]),
}

impl Part {
    /// The parts with a name, each a rectangle of its block: the whole, its halves and its
    /// quarters.
    pub const NAMED: [Part; 9] =
        [Part::Whole, Part::West, Part::East, Part::South, Part::North, Part::SouthWest, Part::SouthEast, Part::NorthWest, Part::NorthEast];

    fn is_whole(&self) -> bool {
        *self == Part::Whole
    }

    /// Where a named part lies on its block, as shares of the block's side from its south-west
    /// corner: west, south, east and north. None for a part named by its centre.
    pub fn span(self) -> Option<[f64; 4]> {
        Some(match self {
            Part::Whole => [0.0, 0.0, 1.0, 1.0],
            Part::West => [0.0, 0.0, 0.5, 1.0],
            Part::East => [0.5, 0.0, 1.0, 1.0],
            Part::South => [0.0, 0.0, 1.0, 0.5],
            Part::North => [0.0, 0.5, 1.0, 1.0],
            Part::SouthWest => [0.0, 0.0, 0.5, 0.5],
            Part::SouthEast => [0.5, 0.0, 1.0, 0.5],
            Part::NorthWest => [0.0, 0.5, 0.5, 1.0],
            Part::NorthEast => [0.5, 0.5, 1.0, 1.0],
            Part::At(_) => return None,
        })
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
/// the links `on` and end on the links `off`, the share of them on each in `share`.
#[derive(Debug, Clone, PartialEq)]
pub struct End {
    pub on: Vec<LinkId>,
    pub off: Vec<LinkId>,
    /// The share of the end's trips that start on each link of `on` and end on each of `off`,
    /// in their order, summing to one: a gate's one link takes them all, and a block's kerbs
    /// divide them by [`StarterCity::kerb_split`], an equal share each or each its length's
    /// share of their sum.
    pub share: Vec<f64>,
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
    /// On a free map, the faces of the founded streets alone, which are its blocks, in the
    /// plan's order; none on a grid, whose blocks are its cells.
    blocks: Vec<plan::Face>,
    graph: LaneGraph,
    lines: Vec<StopLine>,
    gates: Vec<Gate>,
    conflicts: Vec<(LaneId, LaneId)>,
    /// Each lane that gives way, and the lanes it gives way to: a left-turn lane to the oncoming
    /// lanes, and at a junction where streets give way, any lane to those that outrank it.
    yields: Vec<(LaneId, Vec<LaneId>)>,
    /// Each junction's first axis: the bearing of the street that was there first, whose legs
    /// and those within 45° of its line are the junction's east–west, and the rest its
    /// north–south.
    axis: Vec<f64>,
    /// Whether each junction runs signals.
    signalled: Vec<bool>,
    /// Each junction that is a bend, as one.
    bends: Vec<Option<Bend>>,
}

/// A turn out of a junction, by the angle between the way in and the leg out: within 45° of
/// straight on it goes through, further anticlockwise it turns left, further clockwise right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Turn {
    Through,
    Left,
    Right,
}

/// Within this, radians, of straight on, a leg out is gone through to, and a leg lies on an
/// axis within this of its line: the lattice's streets meet at a right angle, and a street is
/// refused that would meet another at less than the least angle.
const THROUGH: f64 = std::f64::consts::FRAC_PI_4;
/// Slack, radians, in comparing angles, so that a leg at the bound falls on the side a drawing
/// puts it whatever the rounding.
const ANGLE_TOL: f64 = 1e-9;

/// `a`, radians, wrapped into (−π, π].
fn wrap(a: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    let a = a.rem_euclid(TAU);
    if a > PI {
        a - TAU
    } else {
        a
    }
}

/// The turn from the bearing `from`, the way in, to the bearing `to`, the leg out.
fn turn_of(from: f64, to: f64) -> Turn {
    let d = wrap(to - from);
    if d.abs() < THROUGH - ANGLE_TOL {
        Turn::Through
    } else if d > 0.0 {
        Turn::Left
    } else {
        Turn::Right
    }
}

/// Whether a leg at `bearing` lies on the axis whose line runs at `axis`, either way along it:
/// less than 45° from the line. A leg at 45° exactly is off it, as a turn of 45° is a turn, so
/// a street that meets another at the least angle between streets is never on its axis.
fn on_axis(bearing: f64, axis: f64) -> bool {
    let d = wrap(bearing - axis).abs();
    !(THROUGH - ANGLE_TOL..=std::f64::consts::PI - THROUGH + ANGLE_TOL).contains(&d)
}

/// The bearing of `link`, radians anticlockwise from east, from its start to its end.
fn bearing(g: &LaneGraph, link: LinkId) -> f64 {
    let (a, b) = (g.junction(g.link(link).from).position, g.junction(g.link(link).to).position);
    (b[1] - a[1]).atan2(b[0] - a[0])
}

/// The phase that serves `lane` into a junction whose first axis is `axis`: its street's axis,
/// and whether it is a left-turn lane, every turn out of which goes left.
fn phase_at(axis: f64, g: &LaneGraph, lane: LaneId) -> Phase {
    let h = bearing(g, g.lane(lane).link);
    let next = g.successors(lane);
    let left = !next.is_empty() && next.iter().all(|&n| turn_of(h, bearing(g, g.lane(n).link)) == Turn::Left);
    match (on_axis(h, axis), left) {
        (true, true) => Phase::EastWestLeft,
        (true, false) => Phase::EastWest,
        (false, true) => Phase::NorthSouthLeft,
        (false, false) => Phase::NorthSouth,
    }
}

/// Why signals at `junction`, whose first axis is `axis`, are refused, if they are, as the clause
/// after "a junction at …": its legs cannot be grouped on two axes, the first street's and the
/// one across it, with two legs to an axis at most and those two opposite each other, less than
/// 45° from straight through.
fn two_axes_refusal(junction: &plan::Junction, axis: f64) -> Option<String> {
    let n = junction.legs.len();
    if n > 4 {
        return Some(format!("with {n} legs cannot be signalled on two axes"));
    }
    for first in [true, false] {
        let group: Vec<f64> = junction.legs.iter().map(|l| l.bearing).filter(|&b| on_axis(b, axis) == first).collect();
        let opposite = group.len() < 2 || (group.len() == 2 && turn_of(group[0] + std::f64::consts::PI, group[1]) == Turn::Through);
        if !opposite {
            let at: Vec<String> = group.iter().map(|b| format!("{:.0}°", b.to_degrees())).collect();
            return Some(format!("whose legs at {} do not pair up across it cannot be signalled on two axes", at.join(", ")));
        }
    }
    None
}

/// The conflict points of a junction where streets give way, among `lanes`, each lane into it
/// with its link and street, and who gives way. The street that was there first keeps its way,
/// with every leg on its axis (`axis`, its bearing), the streets of the junction's other axis give
/// way, and a turn across oncoming traffic gives way to it. Two lanes conflict where the paths out
/// of them cross or merge, unless they come from the same approach; each lane gives way to every
/// lane it conflicts with whose movements outrank its own, by rank: the major street's through
/// and right turns, then its left turns and the minor street's right turns, then the minor
/// street's through, then its left turns.
fn give_way(
    g: &LaneGraph,
    lanes: &[(LaneId, LinkId)],
    axis: f64,
    conflicts: &mut Vec<(LaneId, LaneId)>,
    yields: &mut Vec<(LaneId, Vec<LaneId>)>,
) {
    use std::f64::consts::{PI, TAU};
    let major = |link: LinkId| on_axis(bearing(g, link), axis);
    // Each lane's movements, as where it enters and leaves a circle round the junction: driving on
    // the right, a vehicle enters just anticlockwise of the leg it comes from, and leaves just
    // clockwise of the leg it goes to.
    let movements = |lane: LaneId| {
        let h = bearing(g, g.lane(lane).link);
        let mut out: Vec<LinkId> = g.successors(lane).iter().map(|&n| g.lane(n).link).collect();
        out.dedup();
        out.into_iter()
            .map(|o| {
                let k = bearing(g, o);
                (h + PI + 0.1, k - 0.1, o, turn_of(h, k))
            })
            .collect::<Vec<_>>()
    };
    let rank = |lane: LaneId| {
        let main = major(g.lane(lane).link);
        movements(lane)
            .iter()
            .map(|m| match (main, m.3) {
                (true, Turn::Through | Turn::Right) => 1,
                (true, Turn::Left) => 2,
                (false, Turn::Right) => 2,
                (false, Turn::Through) => 3,
                (false, Turn::Left) => 4,
            })
            .max()
            .unwrap_or(1)
    };
    let inside = |a: f64, b: f64, x: f64| {
        let at = (x - a).rem_euclid(TAU);
        at > 0.0 && at < (b - a).rem_euclid(TAU)
    };
    let mut gives: Vec<Vec<LaneId>> = vec![Vec::new(); lanes.len()];
    for (n, &(a, la)) in lanes.iter().enumerate() {
        for (m, &(b, lb)) in lanes.iter().enumerate().skip(n + 1) {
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
    for (&(lane, _), to) in lanes.iter().zip(gives) {
        if !to.is_empty() {
            yields.push((lane, to));
        }
    }
}

impl StarterCity {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut city: StarterCity = toml::from_str(text).map_err(|e| e.to_string())?;
        if let Some(map) = &city.map {
            if !city.grid.is_unfounded() {
                return Err("a city is founded on a grid or on a map, not both".into());
            }
            map.refusal()?;
            city.grid = Grid {
                columns: 0,
                rows: 0,
                block: 0.0,
                edge: 0.0,
                lanes: map.lanes,
                lane_width: map.lane_width,
                sidewalk: map.sidewalk,
                any_lane_turns: map.any_lane_turns,
            };
            if !city.built.is_empty() || !city.controls.is_empty() {
                return Err("built: a city founded on a map has no lattice to build on".into());
            }
        }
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
        if city.map.is_none() {
            if g.columns == 0 || g.rows == 0 || g.lanes == 0 || g.block <= 0.0 || g.edge <= 0.0 || g.lane_width <= 0.0 || g.sidewalk <= 0.0
            {
                return Err("grid: every count and length must be positive".into());
            }
            if g.street_width() + 2.0 * g.sidewalk >= g.block.min(g.edge) {
                return Err("grid: streets and their sidewalks leave no room for a block between them".into());
            }
        }
        for site in &city.demand.sites {
            match (&city.map, &site.street, site.side) {
                (None, StreetName::Number(street), Some(side)) => {
                    let streets = match side {
                        Side::West | Side::East => g.rows,
                        Side::North | Side::South => g.columns,
                    };
                    if !(1..=streets).contains(street) {
                        return Err(format!("demand: the {side:?} side has streets 1 to {streets}, not {street}"));
                    }
                }
                (None, StreetName::Number(_), None) => {
                    return Err(format!("demand: a site of land use {} on a grid names the side its gate is on", site.land_use));
                }
                (None, StreetName::Name(name), _) => {
                    return Err(format!("demand: a site on a grid names its street by number, not {name:?}"));
                }
                (Some(map), StreetName::Name(name), _) => {
                    if !map.streets.iter().any(|s| s.name == *name) {
                        return Err(format!("demand: the map has no street named {name:?}"));
                    }
                }
                (Some(_), StreetName::Number(n), _) => {
                    return Err(format!("demand: a site on a map names its street by name, not {n}"));
                }
            }
            if let Some(e) = size_refusal([site.dwellings, site.floor_area, site.leasable_area], "site", &site.land_use) {
                return Err(e);
            }
            if !(site.distance >= 0.0 && site.distance.is_finite()) {
                return Err(format!("demand: a site of land use {} lies a distance of 0 m or more beyond its gate", site.land_use));
            }
        }
        for b in &city.demand.blocks {
            if city.map.is_some() {
                if b.column != 0 || b.row != 0 || b.at.is_none() {
                    return Err("demand: a block on a map is named by a point `at` inside it, not a column and row".into());
                }
            } else if b.at.is_some() {
                return Err("demand: a block on a grid is named by its column and row, not a point".into());
            } else if !(1..g.columns).contains(&b.column) || !(1..g.rows).contains(&b.row) {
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
        let founded = StarterCity { built: Vec::new(), streets: Vec::new(), ..city.clone() };
        if let Some(e) = (!city.built.is_empty()).then(|| founded.build_refusal(&city.built)).flatten() {
            return Err(format!("built: {e}"));
        }
        // Each street by points is read against the lattice's streets and those before it; a
        // map is held to no least spacing, which is the game's rule as it builds.
        let mut so_far = StarterCity { streets: Vec::new(), ..city.clone() };
        for street in &city.streets {
            if let Some(e) = so_far.street_refusal(street, StreetLimits::NONE) {
                return Err(format!("street: {e}"));
            }
            so_far.streets.push(street.clone());
        }
        for (n, &(at, _)) in city.junctions.iter().enumerate() {
            if !at.iter().all(|v| v.is_finite()) || city.lattice_point(at).is_some() || city.junctions[..n].iter().any(|j| near(j.0, at)) {
                return Err(format!("junction: no control can be chosen at {at:?}"));
            }
        }
        if city.map.is_some() {
            // A founded junction runs signals unless the level chooses give-way for it, and
            // signals must group its legs on two axes.
            let plan = city.plan();
            for (j, junction) in plan.net.junctions.iter().enumerate().take(plan.net.declared) {
                if junction.legs.len() >= 3 && plan.signalled[j] {
                    if let Some(e) = two_axes_refusal(junction, plan.axis[j]) {
                        return Err(format!("map: the junction at {:?} {e}; a [[junction]] there may choose give-way", junction.at));
                    }
                }
            }
            for gate in &plan.gates {
                for site in city.demand.sites.iter().filter(|s| city.street_number(&s.street) == Some(gate.street)) {
                    let name = &city.map.as_ref().expect("a free map").streets[gate.street - 1].name;
                    let gates = plan.gates.iter().filter(|g| g.street == gate.street).count();
                    match site.side {
                        None if gates > 1 => {
                            return Err(format!("demand: the street {name:?} meets the edge at both ends, so a site on it names the side"));
                        }
                        Some(side) if !plan.gates.iter().any(|g| g.street == gate.street && g.side == side) => {
                            return Err(format!("demand: the street {name:?} does not meet the {side:?} side"));
                        }
                        _ => {}
                    }
                }
            }
            for site in &city.demand.sites {
                let street = city.street_number(&site.street).expect("the site's street is checked");
                if !plan.gates.iter().any(|g| g.street == street) {
                    return Err(format!("demand: the street {:?} does not meet the edge, so no site lies beyond it", site.street));
                }
            }
            for b in &mut city.demand.blocks {
                let at = b.at.expect("a block on a map has a point");
                let Some(n) = plan.blocks.iter().position(|f| f.contains(at)) else {
                    return Err(format!("demand: no block lies at {at:?}"));
                };
                b.column = n + 1;
            }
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
        if !self.works.is_empty() || !self.street_works.is_empty() {
            return Err("the map holds no streets being built, so a city with one is not saved".into());
        }
        if !self.closed.is_empty() {
            return Err("the map holds no closed streets, so a city with one is not saved".into());
        }
        let mut saved = self.clone();
        if let Some(map) = &mut saved.map {
            map.any_lane_turns = saved.grid.any_lane_turns;
            let plan = self.plan();
            for b in &mut saved.demand.blocks {
                b.at = Some(inside(&plan.blocks[b.column - 1]));
                (b.column, b.row) = (0, 0);
            }
        }
        let text = toml::to_string(&saved).map_err(|e| e.to_string())?;
        Ok(format!("# A city saved from the game, as it stood: its grid, signals and demand.\n\n{text}"))
    }

    /// Whether the city was founded on a free map rather than a grid.
    pub fn free(&self) -> bool {
        self.map.is_some()
    }

    /// The city's extent, m: its width and height, with its south-west corner at the origin.
    pub fn size(&self) -> [f64; 2] {
        match &self.map {
            Some(map) => map.size,
            None => {
                let Grid { columns, rows, block, edge, .. } = self.grid;
                [2.0 * edge + (columns - 1) as f64 * block, 2.0 * edge + (rows - 1) as f64 * block]
            }
        }
    }

    /// The city's blocks, each by its column and row: on a grid from the south-west a row at a
    /// time; on a free map each block between the founded streets, in the plan's order, from
    /// column 1 of row 0.
    pub fn cells(&self) -> Vec<(usize, usize)> {
        match &self.map {
            Some(_) => (1..=self.plan().blocks.len()).map(|n| (n, 0)).collect(),
            None => (1..self.grid.rows).flat_map(|r| (1..self.grid.columns).map(move |c| (c, r))).collect(),
        }
    }

    /// The distance between the centres of the blocks `a` and `b`, m: on a grid along the
    /// streets, a junction's spacing a block; on a free map as the crow flies between the
    /// centres of the founded faces.
    pub fn block_distance(&self, a: (usize, usize), b: (usize, usize)) -> f64 {
        match &self.map {
            Some(_) => {
                let plan = self.plan();
                let (p, q) = (plan.blocks[a.0 - 1].centre(), plan.blocks[b.0 - 1].centre());
                (p[0] - q[0]).hypot(p[1] - q[1])
            }
            None => (a.0.abs_diff(b.0) + a.1.abs_diff(b.1)) as f64 * self.grid.block,
        }
    }

    /// The number of the founded street a site names, as a [`Gate`] carries it: the number
    /// itself on a grid, and on a free map the street's place among the map's, from 1; none
    /// where the map has no street of that name.
    pub fn street_number(&self, street: &StreetName) -> Option<usize> {
        match (street, &self.map) {
            (StreetName::Number(n), _) => Some(*n),
            (StreetName::Name(name), Some(map)) => map.streets.iter().position(|s| s.name == *name).map(|i| i + 1),
            (StreetName::Name(_), None) => None,
        }
    }

    /// The stretches of the founded streets, m on the plan, each from one of its points to the
    /// next: a grid's rows and columns from edge to edge, and a map's streets by their points.
    pub fn founded_stretches(&self) -> Vec<([f64; 2], [f64; 2])> {
        match &self.map {
            Some(map) => map.streets.iter().flat_map(|s| s.points.windows(2).map(|w| (w[0], w[1]))).collect(),
            None => {
                let (xs, ys) = self.lattice();
                let [width, height] = self.size();
                let founded =
                    |line: &[f64]| line.iter().copied().enumerate().filter(|(i, _)| i % 2 == 1).map(|(_, v)| v).collect::<Vec<f64>>();
                let mut stretches: Vec<([f64; 2], [f64; 2])> = founded(&ys).into_iter().map(|y| ([0.0, y], [width, y])).collect();
                stretches.extend(founded(&xs).into_iter().map(|x| ([x, 0.0], [x, height])));
                stretches
            }
        }
    }

    /// The ground each part of the block at `column` and `row` has for buildings: the corners
    /// of its face drawn in by half a street and a sidewalk, clockwise, in the order of
    /// [`cut`](Self::cut); a part too narrow for any is left out.
    pub fn block_ground(&self, column: usize, row: usize) -> Vec<Vec<[f64; 2]>> {
        let plan = self.plan();
        let d = self.grid.street_width() / 2.0 + self.grid.sidewalk;
        let mut named = self.named(&plan, column, row);
        named.sort_by_key(|n| n.1);
        named
            .into_iter()
            .filter_map(|(f, _)| {
                let outline = plan.net.faces[f].outline();
                (inset_area(&outline, d) > 0.0).then(|| inset_polygon(&corners_of(&outline), d)).flatten()
            })
            .collect()
    }

    /// The lines of the lattice streets may be built on, m from the city's south-west corner:
    /// across, the middle of the band at the west edge, each column's street with the middle of
    /// each block between two of them, and the middle of the band at the east edge; up, the same
    /// for the south edge, the rows and the north edge. So a line at an odd place is a founded
    /// street's, and one at an even place, but for the first and last, runs through blocks.
    pub fn lattice(&self) -> (Vec<f64>, Vec<f64>) {
        let Grid { columns, rows, block, edge, .. } = self.grid;
        if self.grid.is_unfounded() {
            return (Vec::new(), Vec::new());
        }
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

    /// How the block at `column` and `row` is cut by the streets built across it: none, or its
    /// parts in [`Part`]'s order — the halves one street across its middle cuts it into, the
    /// west or south first, the quarters two cut it into, from the south-west a row at a time,
    /// and the parts the streets built by points leave, by their centres. The parts are the
    /// plan's faces whose centres lie within the block, each named by the half or quarter of
    /// the block it fills, or else by its centre.
    pub fn cut(&self, column: usize, row: usize) -> Option<Vec<Part>> {
        let plan = self.plan();
        let named = self.named(&plan, column, row);
        match named.len() {
            0 => panic!("the block at column {column}, row {row} stands on no face"),
            1 => None,
            _ => {
                let mut parts: Vec<Part> = named.into_iter().map(|(_, part)| part).collect();
                parts.sort_unstable();
                Some(parts)
            }
        }
    }

    /// The ground `part` of the block at `column` and `row` stands on: the corners of the plan's
    /// face round it, clockwise, on the middle lines of the streets round it.
    pub fn footprint(&self, column: usize, row: usize, part: Part) -> Vec<[f64; 2]> {
        let plan = self.plan();
        plan.net.faces[self.face(&plan, column, row, part)].polygon.clone()
    }

    /// The faces of `plan` whose centres lie within the block at `column` and `row`, each with
    /// its name: the named part whose rectangle it fills, within the plan's resolution, or else
    /// its centre; on a free map, the whole where the block is one face, or else each by its
    /// centre.
    fn named(&self, plan: &Plan, column: usize, row: usize) -> Vec<(usize, Part)> {
        let net = &plan.net;
        let by_centre = |f: &plan::Face| Part::At(f.centre().map(|v| (v / plan::RESOLUTION).round() as i64));
        if self.map.is_some() {
            assert!(row == 0 && (1..=plan.blocks.len()).contains(&column), "no block at column {column}, row {row}");
            let block = &plan.blocks[column - 1];
            let within: Vec<(usize, &plan::Face)> = net.faces.iter().enumerate().filter(|(_, f)| block.contains(f.centre())).collect();
            return match within.len() {
                1 => vec![(within[0].0, Part::Whole)],
                _ => within.into_iter().map(|(i, f)| (i, by_centre(f))).collect(),
            };
        }
        let Grid { columns, rows, block, edge, .. } = self.grid;
        assert!((1..columns).contains(&column) && (1..rows).contains(&row), "no block at column {column}, row {row}");
        let (x, y) = (edge + (column - 1) as f64 * block, edge + (row - 1) as f64 * block);
        let tol = plan::RESOLUTION;
        let name = |f: &plan::Face| {
            let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
            for p in &f.polygon {
                for k in 0..2 {
                    (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]));
                }
            }
            let (w, h) = (hi[0] - lo[0], hi[1] - lo[1]);
            if (f.area - w * h).abs() < tol * (w + h) {
                for part in Part::NAMED {
                    let [pw, ps, pe, pn] = part.span().expect("a named part has a span");
                    let want = [x + pw * block, y + ps * block, x + pe * block, y + pn * block];
                    if [lo[0], lo[1], hi[0], hi[1]].iter().zip(want).all(|(got, want)| (got - want).abs() < tol) {
                        return part;
                    }
                }
            }
            by_centre(f)
        };
        let within = |f: &plan::Face| {
            let c = f.centre();
            x < c[0] && c[0] < x + block && y < c[1] && c[1] < y + block
        };
        net.faces.iter().enumerate().filter(|(_, f)| within(f)).map(|(i, f)| (i, name(f))).collect()
    }

    /// The face of `plan` that is `part` of the block at `column` and `row`.
    fn face(&self, plan: &Plan, column: usize, row: usize, part: Part) -> usize {
        self.named(plan, column, row)
            .into_iter()
            .find(|n| n.1 == part)
            .map(|n| n.0)
            .unwrap_or_else(|| panic!("the block at column {column}, row {row} has no {part:?} part"))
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

    /// The lattice's point at `at` on the plan, m, if one is there.
    pub fn lattice_point(&self, at: [f64; 2]) -> Option<[usize; 2]> {
        let (xs, ys) = self.lattice();
        let find = |line: &[f64], v: f64| line.iter().position(|&l| (l - v).abs() < plan::RESOLUTION);
        Some([find(&xs, at[0])?, find(&ys, at[1])?])
    }

    /// Whether `at` on the plan lies within the grid, on or inside the founded streets round it.
    fn within_grid(&self, at: [f64; 2]) -> bool {
        let tol = plan::RESOLUTION;
        if self.map.is_some() {
            let [width, height] = self.size();
            return -tol <= at[0] && at[0] <= width + tol && -tol <= at[1] && at[1] <= height + tol;
        }
        let Grid { columns, rows, block, edge, .. } = self.grid;
        let (east, north) = (edge + (columns - 1) as f64 * block, edge + (rows - 1) as f64 * block);
        edge - tol <= at[0] && at[0] <= east + tol && edge - tol <= at[1] && at[1] <= north + tol
    }

    /// How a built street's junction at `at` on the plan, m, is controlled unless the player
    /// chooses: by signals within the grid, where every junction has them, and by giving way in
    /// the band outside it; [`default_control`](Self::default_control) at a point of the lattice.
    pub fn default_control_at(&self, at: [f64; 2]) -> Control {
        if self.within_grid(at) {
            Control::Signals
        } else {
            Control::GiveWay
        }
    }

    /// How a built street's junction at `at` on the plan, m, is controlled: as the player chose,
    /// at the lattice's point there ([`control`](Self::control)) or at the point itself, or by
    /// default.
    pub fn control_at(&self, at: [f64; 2]) -> Control {
        match self.lattice_point(at) {
            Some(p) => self.control(p),
            None => self.junctions.iter().find(|j| near(j.0, at)).map_or_else(|| self.default_control_at(at), |j| j.1),
        }
    }

    /// The junctions the built streets make, m on the plan, where three or more legs meet: those
    /// a control may be chosen at.
    pub fn built_junctions(&self) -> Vec<[f64; 2]> {
        let plan = self.plan();
        plan.net.junctions[plan.net.declared..].iter().filter(|j| j.legs.len() >= 3).map(|j| j.at).collect()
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
        if xs.is_empty() {
            return Vec::new();
        }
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
        if let Some((c, r)) = self.part_way(&all) {
            return Some(format!("the street would cross the block at column {c}, row {r} only part way"));
        }
        let by_points: Vec<Street> = self.streets.iter().chain(&self.street_works).cloned().collect();
        (!by_points.is_empty() && self.layout_of(&all, &by_points).is_err())
            .then(|| "the street would lie along one built by points".to_string())
    }

    /// Why demolishing `segments`, built or being built, is refused, if it is: one neither, a
    /// street left that would end at a point where it meets nothing, one left crossing a block
    /// only part way, or a street by points left joined to no founded street or stranded outside
    /// the blocks.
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
        if let Some((c, r)) = self.part_way(&left) {
            return Some(format!("a street would be left crossing the block at column {c}, row {r} only part way"));
        }
        let by_points: Vec<Street> = self.streets.iter().chain(&self.street_works).cloned().collect();
        if by_points.is_empty() {
            return None;
        }
        let net = self.layout_of(&left, &by_points).expect("the streets left lay none along another");
        self.left_refusal(&net)
    }

    /// Why building `street` by points is refused, if it is: fewer than two points, one not
    /// within the city, a street that would lie along another, end stranded outside the blocks,
    /// meet no other street, make a junction nearer another than the least spacing, meet another
    /// street or bend at less than the least angle, make a junction that signals cannot group on
    /// two axes where signals would control it, leave a block's part no room between the
    /// streets round it, or end within a block too near the streets round it to turn at its
    /// head. A street may end within a block: its end is a cul-de-sac's head.
    pub fn street_refusal(&self, street: &Street, limits: StreetLimits) -> Option<String> {
        let points = &street.points;
        if points.len() < 2 {
            return Some("a street runs between at least two points".into());
        }
        if let Some(e) = bends_refusal(points, &street.bends) {
            return Some(e);
        }
        let [width, height] = self.size();
        let tol = plan::RESOLUTION;
        for &p in points {
            if !(p[0] > tol && p[0] < width - tol && p[1] > tol && p[1] < height - tol) {
                return Some(format!("the street would reach {p:?}, which is not within the city"));
            }
        }
        let with: Vec<Street> = self.streets.iter().chain(&self.street_works).cloned().chain([street.clone()]).collect();
        let built: Vec<Segment> = self.built.iter().chain(&self.works).copied().collect();
        let Ok(net) = self.layout_of(&built, &with) else {
            return Some("the street would lie along another".into());
        };
        let on: Vec<usize> = (0..net.junctions.len()).filter(|&j| street.passes(net.junctions[j].at)).collect();
        if let Some(&j) = on.iter().find(|&&j| stranded_at(&net, j, [width, height])) {
            return Some(format!("the street would end at {:?} outside the blocks", net.junctions[j].at));
        }
        if !reaches_founded(&net, on[0]) {
            return Some("the street would meet no other street".into());
        }
        for l in &net.links {
            if (on.contains(&l.from) || on.contains(&l.to)) && l.length < limits.least_spacing - tol {
                return Some(format!(
                    "the street would make junctions {:.0} m apart, nearer than the least {:.0} m between them",
                    l.length, limits.least_spacing
                ));
            }
        }
        for &j in &on {
            let junction = &net.junctions[j];
            let n = junction.legs.len();
            for (i, leg) in junction.legs.iter().enumerate() {
                let gap = (junction.legs[(i + 1) % n].bearing - leg.bearing).rem_euclid(std::f64::consts::TAU);
                if n >= 2 && gap < limits.least_angle.to_radians() - ANGLE_TOL {
                    return Some(format!(
                        "the street would meet another at {:?} at {:.0}°, shallower than the least {:.0}° between streets",
                        junction.at,
                        gap.to_degrees(),
                        limits.least_angle
                    ));
                }
            }
            if n >= 3 && self.signalled(&net, j) {
                if let Some(e) = two_axes_refusal(junction, axis_of(&net, j)) {
                    return Some(format!("the street would make a junction at {:?} {e}", junction.at));
                }
            }
        }
        let half = self.grid.street_width() / 2.0;
        let touched = |f: &plan::Face| f.kerbs.iter().any(|&k| on.contains(&net.links[k].from) || on.contains(&net.links[k].to));
        if net.faces.iter().any(|f| touched(f) && inset_area(&f.outline(), half) <= 0.0) {
            return Some("the street would leave a block's part no room between the streets round it".into());
        }
        // A street's end within a block is a cul-de-sac, whose head needs a street's width and two
        // sidewalks between it and the block's other streets to turn in.
        if let Some(&j) = on.iter().find(|&&j| net.junctions[j].legs.len() == 1 && !head_room(&net, j, 2.0 * (half + self.grid.sidewalk))) {
            return Some(format!(
                "the street would end at {:?}, too near the streets round its block for its turning head",
                net.junctions[j].at
            ));
        }
        None
    }

    /// Whether junction `j` of `net`, the city laid out, runs signals.
    fn signalled(&self, net: &plan::Network, j: usize) -> bool {
        self.control_of(net, j) == Some(Control::Signals)
    }

    /// Who controls junction `j` of `net`, the city laid out: signals at every founded junction
    /// inside the grid, and nothing at the lattice's points on the edge; on a free map, at a
    /// founded junction, the level's choice or signals; at a built street's junction the
    /// player's choice or the default ([`control_at`](Self::control_at)); and nothing at a gate.
    fn control_of(&self, net: &plan::Network, j: usize) -> Option<Control> {
        let junction = &net.junctions[j];
        if junction.legs.len() < 2 {
            return None;
        }
        if self.map.is_none() {
            let Grid { columns, rows, .. } = self.grid;
            if j < rows * columns {
                return Some(Control::Signals);
            }
            if j < net.declared {
                return None;
            }
        }
        Some(self.control_at(junction.at))
    }

    /// Why signals at the junction at `at` on the plan, m, are refused, if one is there and they
    /// are: its legs cannot be grouped on two axes.
    pub fn signals_refusal_at(&self, at: [f64; 2]) -> Option<String> {
        let plan = self.plan();
        let j = plan.net.junction_at(at)?;
        two_axes_refusal(&plan.net.junctions[j], plan.axis[j]).map(|e| format!("the junction at {at:?} {e}"))
    }

    /// The legs of the junction at `at`, if a junction is there: each leg's bearing, radians
    /// anticlockwise from east, in order round it.
    pub fn legs_at(&self, at: [f64; 2]) -> Option<Vec<f64>> {
        let plan = self.plan();
        let j = plan.net.junction_at(at)?;
        Some(plan.net.junctions[j].legs.iter().map(|l| l.bearing).collect())
    }

    /// Each lane into the junction at `at` that gives way, with the lanes it gives way to, in
    /// the lane graph the city is laid as.
    pub fn yields_at(&self, at: [f64; 2]) -> Vec<(LaneId, Vec<LaneId>)> {
        let plan = self.plan();
        let g = &plan.graph;
        plan.yields.iter().filter(|(lane, _)| near(g.junction(g.link(g.lane(*lane).link).to).position, at)).cloned().collect()
    }

    /// Why demolishing `street`, built by points or being built, is refused, if it is: it is
    /// neither, or a street would be left joined to no founded street or stranded outside the
    /// blocks.
    pub fn demolish_street_refusal(&self, street: &Street) -> Option<String> {
        if !self.streets.contains(street) && !self.street_works.contains(street) {
            return Some("no street is built along those points".into());
        }
        let left: Vec<Street> = self.streets.iter().chain(&self.street_works).filter(|s| *s != street).cloned().collect();
        let built: Vec<Segment> = self.built.iter().chain(&self.works).copied().collect();
        let net = self.layout_of(&built, &left).expect("the streets left lay none along another");
        self.left_refusal(&net)
    }

    /// Why the streets `net` would leave standing after a demolition are refused, if they are: one
    /// would be joined to no founded street, or end stranded outside the blocks.
    fn left_refusal(&self, net: &plan::Network) -> Option<String> {
        if let Some(j) = (0..net.junctions.len()).find(|&j| !reaches_founded(net, j)) {
            return Some(format!("a street would be left at {:?} joined to no founded street", net.junctions[j].at));
        }
        stranded(net, self.size()).map(|at| format!("a street would be left ending at {at:?} outside the blocks"))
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

    /// The lane-metres of through lane `street`, built by points, would lay, both ways.
    pub fn street_lane_metres(&self, street: &Street) -> f64 {
        street.length() * (2 * self.grid.lanes) as f64
    }

    /// The length of the lattice's segment `s`, m.
    pub fn segment_length(&self, s: Segment) -> f64 {
        let (p, q) = (self.point(s.a), self.point(s.b));
        (q[0] - p[0]).abs() + (q[1] - p[1]).abs()
    }

    /// The streets built along `built` of the lattice as runs over its points, each from end to
    /// end: a run goes on through a point no founded street passes where it alone is built,
    /// straight or round a bend, and ends anywhere else. Of its points only those a junction is
    /// needed at are kept, its ends and its bends.
    fn runs_of(&self, built: &[Segment]) -> Vec<Vec<[usize; 2]>> {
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

    /// The phase that serves `lane`, on an approach to a junction: its street's axis at the
    /// junction, east–west being the axis of the street that was there first, and whether it is a
    /// left-turn lane, every turn out of which goes left.
    pub fn phase_of(&self, graph: &LaneGraph, lane: LaneId) -> Phase {
        let plan = self.plan();
        phase_at(plan.axis[graph.link(graph.lane(lane).link).to.0], graph, lane)
    }

    /// The city laid out as geometry: its founded streets, a row or column each from edge to
    /// edge, then the built ones run by run, then those built by points, resolved to junctions,
    /// links and faces. The junctions inside the grid are declared row by row, then each row's
    /// two at the edge, then each column's, so their numbers are the ones the plan has always
    /// had.
    fn layout(&self) -> plan::Network {
        self.layout_of(&self.built, &self.streets).expect("the streets built lay none along another")
    }

    /// The city laid out with `built` of the lattice and `streets` by points, as
    /// [`layout`](Self::layout) lays it; or which street would lie along another, which no plan
    /// may hold.
    fn layout_of(&self, built: &[Segment], streets: &[Street]) -> Result<plan::Network, String> {
        let mut lay = plan::Layout::new();
        if let Some(map) = &self.map {
            // The founded junctions are declared in the order the founded streets alone make
            // them, so their numbers hold whatever is built.
            for j in &map.layout()?.junctions {
                lay.declare(j.at);
            }
            for street in &map.streets {
                lay.street(street.points.clone(), true);
            }
            for street in streets {
                lay.street(street.points.clone(), false);
            }
            return lay.resolve();
        }
        let Grid { columns, rows, block, edge, .. } = self.grid;
        let width = 2.0 * edge + (columns - 1) as f64 * block;
        let height = 2.0 * edge + (rows - 1) as f64 * block;
        let inner = |c: usize, r: usize| [edge + c as f64 * block, edge + r as f64 * block];
        for r in 0..rows {
            for c in 0..columns {
                lay.declare(inner(c, r));
            }
        }
        let mut founded: Vec<Vec<[f64; 2]>> = Vec::new();
        for r in 0..rows {
            let y = edge + r as f64 * block;
            lay.declare([0.0, y]);
            lay.declare([width, y]);
            founded.push(std::iter::once([0.0, y]).chain((0..columns).map(|c| inner(c, r))).chain([[width, y]]).collect());
        }
        for c in 0..columns {
            let x = edge + c as f64 * block;
            lay.declare([x, 0.0]);
            lay.declare([x, height]);
            founded.push(std::iter::once([x, 0.0]).chain((0..rows).map(|r| inner(c, r))).chain([[x, height]]).collect());
        }
        for points in founded {
            lay.street(points, true);
        }
        for run in self.runs_of(built) {
            lay.street(run.iter().map(|&p| self.point(p)).collect(), false);
        }
        for street in streets {
            lay.street(street.points.clone(), false);
        }
        lay.resolve()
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
        let from = (
            self.grid.clone(),
            self.map.clone(),
            self.signals.clone(),
            self.built.clone(),
            self.works.clone(),
            self.controls.clone(),
            self.streets.clone(),
            self.street_works.clone(),
            self.junctions.clone(),
        );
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
        use std::f64::consts::PI;
        let lanes = self.grid.lanes;
        let net = self.layout();
        let blocks = self.map.as_ref().map_or_else(Vec::new, |m| m.layout().expect("the map's streets lay none along another").faces);
        let mut g = LaneGraph::new();
        for j in &net.junctions {
            g.add_junction(j.at);
        }
        // Who controls each junction ([`control_of`](Self::control_of)).
        let control: Vec<Option<Control>> = (0..g.junction_count()).map(|j| self.control_of(&net, j)).collect();
        // Each junction's first axis, the street laid earliest among those that meet there.
        let axis: Vec<f64> = (0..net.junctions.len()).map(|j| axis_of(&net, j)).collect();
        let bends: Vec<Option<Bend>> = (0..net.junctions.len()).map(|j| self.bend_at(&net, j)).collect();
        // The points works meet a street at, where no junction is laid yet: the lattice works'
        // ends, and every junction the works by points would make.
        let mut worked: Vec<[f64; 2]> =
            self.works.iter().flat_map(|s| [s.a, s.b]).map(|p| self.point(p)).filter(|&at| net.junction_at(at).is_none()).collect();
        if !self.street_works.is_empty() {
            let with: Vec<Street> = self.streets.iter().chain(&self.street_works).cloned().collect();
            if let Ok(w) = self.layout_of(&self.built, &with) {
                worked.extend(w.junctions.iter().map(|j| j.at).filter(|&at| net.junction_at(at).is_none()));
            }
        }

        // Every directed link, numbered as the layout numbers them, so a link laid at the founding
        // keeps its id, and each street's links forward then back: rows from the south, columns
        // from the west, then the built runs.
        let ends: Vec<(JunctionId, JunctionId)> = net.links.iter().map(|l| (JunctionId(l.from), JunctionId(l.to))).collect();
        let streets: Vec<Vec<usize>> = net.streets.iter().flat_map(|s| [s.forward.clone(), s.back.clone()]).collect();
        let founded = net.founded;

        // How many legs a junction has, and the ways out of the junction each link goes into: the
        // legs it may go through to, turn left on to and turn right on to, by the angle between
        // its bearing and theirs, those nearest straight on first, and never the leg it came by.
        let legs = |j: JunctionId| net.junctions[j.0].legs.len();
        let bear = |l: usize| {
            let (a, b) = (net.junctions[ends[l].0 .0].at, net.junctions[ends[l].1 .0].at);
            (b[1] - a[1]).atan2(b[0] - a[0])
        };
        let ways: Vec<[Vec<usize>; 3]> = (0..ends.len())
            .map(|l| {
                let h = bear(l);
                let mut by_turn = [Vec::new(), Vec::new(), Vec::new()];
                for leg in &net.junctions[ends[l].1 .0].legs {
                    if leg.into == l {
                        continue;
                    }
                    let d = wrap(leg.bearing - h);
                    let turn = turn_of(h, leg.bearing);
                    by_turn[turn as usize].push((d.abs(), leg.out));
                }
                by_turn.map(|mut legs| {
                    legs.sort_by(|p, q| p.0.total_cmp(&q.0));
                    legs.into_iter().map(|l| l.1).collect::<Vec<usize>>()
                })
            })
            .collect();
        // A link into a junction where streets cross has a left-turn lane if there is a street to
        // its left and its own goes on; a link works meet loses a through lane.
        let pocket: Vec<bool> = (0..ends.len()).map(|l| legs(ends[l].1) >= 3 && !ways[l][0].is_empty() && !ways[l][1].is_empty()).collect();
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
        // A street runs on along itself: through every bend, and through a junction where its
        // next link goes on within the through angle.
        for street in &streets {
            for w in street.windows(2) {
                if legs(ends[w[0]].1) < 3 || ways[w[0]][0].contains(&w[1]) {
                    straight(&mut g, w[0], w[1]);
                }
            }
        }
        // At a cul-de-sac's head a street turns back on itself: its lanes in run on into its lanes
        // out, as through a bend, and a vehicle sweeps round the head in one.
        let size = self.size();
        for junction in net.junctions.iter().filter(|j| !at_edge(j.at, size)) {
            if let [leg] = junction.legs.as_slice() {
                straight(&mut g, leg.into, leg.out);
            }
        }
        // Where two streets meet end to end, each runs on into the other.
        for (j, junction) in net.junctions.iter().enumerate() {
            if junction.legs.len() != 2 {
                continue;
            }
            for (l, &(_, b)) in ends.iter().enumerate() {
                if b.0 != j || !g.successors(lanes_of(&g, l)[0]).is_empty() {
                    continue;
                }
                if let Some(on) = junction.legs.iter().find(|leg| leg.into != l) {
                    straight(&mut g, l, on.out);
                }
            }
        }
        for street in &streets {
            for (n, &link) in street.iter().enumerate() {
                let j = ends[link].1;
                if legs(j) < 3 {
                    continue;
                }
                let into = lanes_of(&g, link);
                let [ahead, lefts, rights] = &ways[link];
                let next = street.get(n + 1).copied();
                for &a in ahead {
                    if Some(a) != next {
                        straight(&mut g, link, a);
                    }
                }
                let turner = if pocket[link] { into[through[link]] } else { into[through[link] - 1] };
                for &l in lefts {
                    let to = lanes_of(&g, l);
                    g.connect(turner, to[through[l] - 1]);
                }
                for &r in rights {
                    g.connect(into[0], lanes_of(&g, r)[0]);
                }
                if self.grid.any_lane_turns {
                    for i in 0..lanes {
                        for &l in lefts {
                            g.connect(turner, lanes_of(&g, l)[i.min(through[l] - 1)]);
                        }
                        for &r in rights {
                            g.connect(into[0], lanes_of(&g, r)[i.min(through[r] - 1)]);
                        }
                    }
                }
                // A lane left with nowhere to go, as at the foot of a T, turns where it can.
                for (i, &lane) in into.iter().enumerate() {
                    if g.successors(lane).is_empty() {
                        if let Some(&t) = rights.first().or(lefts.first()).or(ahead.first()) {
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
        for street in &streets {
            for &link in street {
                let j = ends[link].1;
                if legs(j) < 3 {
                    continue;
                }
                for &lane in &g.link(LinkId(link)).lanes {
                    match control[j.0] {
                        Some(Control::Signals) => {
                            let phase = phase_at(axis[j.0], &g, lane);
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
                        _ => giving[j.0].push((lane, LinkId(link))),
                    }
                }
            }
        }

        let gates = self.gates_of(&net, &streets);
        let mut yields = Vec::new();
        if self.signals.permissive_left {
            for lanes in &into {
                for &(a, la, pa) in lanes.iter().filter(|l| matches!(l.2, Phase::EastWestLeft | Phase::NorthSouthLeft)) {
                    // The oncoming approach: the one whose leg out the lane would go through to.
                    let h = bearing(&g, la);
                    let to =
                        lanes.iter().filter(|l| turn_of(h, bearing(&g, l.1) + PI) == Turn::Through && l.2 != pa).map(|l| l.0).collect();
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
        for (j, lanes) in giving.iter().enumerate().filter(|l| !l.1.is_empty()) {
            give_way(&g, lanes, axis[j], &mut conflicts, &mut yields);
        }
        let signalled = control.iter().map(|c| *c == Some(Control::Signals)).collect();
        Plan { net, blocks, graph: g, lines, gates, conflicts, yields, axis, signalled, bends }
    }

    /// The gates of `net`, the city laid out, where its founded streets end on the city's edge,
    /// `streets` being each street's links forward then back. Streets come in pairs, one each
    /// way along a chain of junctions, so a street's first link starts where its pair's last
    /// link ends. Each founded street's gate at its start, then at its end, if it has them: a
    /// grid's rows from the south, west to east and back, then its columns from the west, south
    /// to north and back; a map's streets in its order, each numbered by its place from 1.
    fn gates_of(&self, net: &plan::Network, streets: &[Vec<usize>]) -> Vec<Gate> {
        let (count, number): (usize, Box<dyn Fn(usize) -> usize>) = match &self.map {
            Some(map) => (map.streets.len(), Box::new(|n| n + 1)),
            None => {
                let rows = self.grid.rows;
                (rows + self.grid.columns, Box::new(move |n| if n < rows { n + 1 } else { n - rows + 1 }))
            }
        };
        let [width, height] = self.size();
        let side_at = |p: [f64; 2]| {
            let tol = plan::RESOLUTION;
            if p[0] < tol {
                Some(Side::West)
            } else if p[0] > width - tol {
                Some(Side::East)
            } else if p[1] < tol {
                Some(Side::South)
            } else if p[1] > height - tol {
                Some(Side::North)
            } else {
                None
            }
        };
        let mut gates = Vec::new();
        for n in 0..count {
            let (forward, back) = (&streets[2 * n], &streets[2 * n + 1]);
            let (first, last) = (net.junctions[net.links[forward[0]].from].at, net.junctions[net.links[*forward.last().unwrap()].to].at);
            if let Some(side) = side_at(first) {
                gates.push(Gate { entry: LinkId(forward[0]), exit: LinkId(*back.last().unwrap()), side, street: number(n) });
            }
            if let Some(side) = side_at(last) {
                gates.push(Gate { entry: LinkId(back[0]), exit: LinkId(*forward.last().unwrap()), side, street: number(n) });
            }
        }
        gates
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
    /// A sidewalk runs along either side of every street, its waypoints on its middle line: at
    /// each end, where walkers come and go, where the street ends at the city's edge, and at each
    /// corner of a junction, the point half a sidewalk out from both kerbs that meet there,
    /// shared by the two sidewalks that meet there; where a street passes a junction with no
    /// turn, its corner is beside it. Every leg of a junction where three or more meet is crossed
    /// square to it, kerb to kerb, from the further of its two corners along it, so a street
    /// meeting another askew is crossed where its kerbs have drawn apart from the other's; the
    /// corner nearer in reaches the crossing by a walk along the kerb. A sidewalk crosses every
    /// leg it passes between the leg it arrives by and the one it leaves by, and a T's through
    /// legs are crossed too. At a signalled junction a crossing opens with the signals; where
    /// streets give way the sidewalk runs on over the mouth of the leg, as the engine has no
    /// model yet of a walker waiting for a gap. The buildings of each block stand back from its
    /// kerbs by the sidewalk, and walls run along them and along the kerbs, leaving each kerb open
    /// where a crossing meets it. In the band round the grid, walls stand as the founding laid
    /// them.
    pub fn walkway(&self) -> (Walkway, Vec<Crossing>) {
        let Grid { columns, rows, block, edge, sidewalk: s, .. } = self.grid;
        let [width, height] = self.size();
        let xs: Vec<f64> = (0..columns).map(|c| edge + c as f64 * block).collect();
        let ys: Vec<f64> = (0..rows).map(|r| edge + r as f64 * block).collect();
        let h = self.grid.street_width() / 2.0;
        let o = h + s / 2.0;
        let plan = self.plan();
        let net = &plan.net;
        let median = self.grid.lane_width / 2.0;
        let unit = |l: usize| {
            let (a, b) = (net.junctions[net.links[l].from].at, net.junctions[net.links[l].to].at);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy);
            [dx / len, dy / len]
        };
        let key = |p: [f64; 2]| ((p[0] / plan::RESOLUTION).round() as i64, (p[1] / plan::RESOLUTION).round() as i64);
        // Junction `j`'s corner in the gap anticlockwise after its leg `i`: the point `o` left of
        // that leg and `o` right of the next, or `o` left of the leg where the next runs straight
        // on from it, and whether it does.
        let corner = |j: usize, i: usize| -> ([f64; 2], bool) {
            let legs = &net.junctions[j].legs;
            let at = net.junctions[j].at;
            let (u, v) = (unit(legs[i].out), unit(legs[(i + 1) % legs.len()].out));
            let (p, q) = ([-u[1], u[0]], [-v[1], v[0]]);
            let det = p[0] * q[1] - p[1] * q[0];
            if det.abs() < 1e-9 {
                ([at[0] + o * p[0], at[1] + o * p[1]], true)
            } else {
                ([at[0] + o * (q[1] + p[1]) / det, at[1] - o * (p[0] + q[0]) / det], false)
            }
        };
        // How far out along each leg of a junction where three or more meet its crossing lies:
        // as far as the further of the corners either side of it.
        let reach: Vec<Vec<f64>> = (0..net.junctions.len()).map(|j| mouths(net, j, &|i| corner(j, i).0)).collect();
        let mut w = Walkway::new();
        let mut crossings = Vec::new();
        // Each junction's waypoints: its corners, and the feet of its crossings, either side of
        // each leg where the crossing meets the sidewalk. Junctions are taken west to east and
        // south to north, and each one's waypoints south to north and west to east; the corner a
        // crossing's foot lands on is one waypoint.
        let mut order: Vec<usize> = (0..net.junctions.len()).filter(|&j| net.junctions[j].legs.len() >= 2).collect();
        order.sort_by_key(|&j| key(net.junctions[j].at));
        // Per junction and leg: the foot right of the leg, looking out, and the foot left of it.
        let mut feet: Vec<Vec<[usize; 2]>> = vec![Vec::new(); net.junctions.len()];
        for &j in &order {
            let legs = &net.junctions[j].legs;
            let (n, at) = (legs.len(), net.junctions[j].at);
            // The points wanted, by role: corner `i`, then each leg's right and left foot. Where
            // three or more legs meet, the sidewalk beside a leg that runs straight on needs no
            // corner: the crossings' feet either side of it are its waypoints.
            let skipped = |i: usize| n >= 3 && corner(j, i).1;
            let mut want: Vec<[f64; 2]> = (0..n).map(|i| corner(j, i).0).collect();
            if n >= 3 {
                for (i, leg) in legs.iter().enumerate() {
                    let (u, r) = (unit(leg.out), reach[j][i]);
                    let p = [-u[1], u[0]];
                    want.push([at[0] + r * u[0] - o * p[0], at[1] + r * u[1] - o * p[1]]);
                    want.push([at[0] + r * u[0] + o * p[0], at[1] + r * u[1] + o * p[1]]);
                }
            }
            let mut distinct: Vec<([f64; 2], (i64, i64))> = Vec::new();
            for (k, &p) in want.iter().enumerate() {
                let wanted = k >= n || !skipped(k);
                if wanted && !distinct.iter().any(|d| d.1 == key(p)) {
                    distinct.push((p, key(p)));
                }
            }
            distinct.sort_by_key(|d| (d.1 .1, d.1 .0));
            let nodes: Vec<usize> = distinct.iter().map(|d| w.add_node(d.0)).collect();
            let node = |p: [f64; 2]| nodes[distinct.iter().position(|d| d.1 == key(p)).unwrap()];
            let corners: Vec<Option<usize>> = (0..n).map(|i| (!skipped(i)).then(|| node(want[i]))).collect();
            feet[j] = if n >= 3 {
                (0..n).map(|i| [node(want[n + 2 * i]), node(want[n + 2 * i + 1])]).collect()
            } else {
                // At a bend, or a street's end on another's, the corners are the feet.
                (0..n).map(|i| [corners[(i + n - 1) % n].unwrap(), corners[i].unwrap()]).collect()
            };
            // The walk along the kerb through each gap, from the left foot of one leg by the
            // corner to the right foot of the next, where they are apart.
            for (i, &corner) in corners.iter().enumerate() {
                let (from, to) = (feet[j][i][1], feet[j][(i + 1) % n][0]);
                let mut last = from;
                for next in corner.into_iter().chain(std::iter::once(to)) {
                    if next != last {
                        w.add_sidewalk(last, next);
                        last = next;
                    }
                }
            }
        }
        // The way over leg `i` of junction `j`, if none is yet, from its right foot to its left:
        // a crossing, beside the traffic of the other axis and from kerb to kerb, where the
        // junction is signalled, and the sidewalk running on where it is not.
        let mut crossed: Vec<Vec<bool>> = net.junctions.iter().map(|j| vec![false; j.legs.len()]).collect();
        let mut cross = |w: &mut Walkway, crossings: &mut Vec<Crossing>, j: usize, i: usize| -> [usize; 2] {
            let [near, far] = feet[j][i];
            if !crossed[j][i] {
                crossed[j][i] = true;
                if !plan.signalled[j] {
                    w.add_sidewalk(near, far);
                    return [near, far];
                }
                let leg = &net.junctions[j].legs[i];
                let u = unit(leg.out);
                let phase = if on_axis(leg.bearing, plan.axis[j]) { Phase::NorthSouth } else { Phase::EastWest };
                w.add_crossing(near, far, crossings.len());
                crossings.push(Crossing {
                    phase,
                    length: 2.0 * h,
                    into: LinkId(leg.into),
                    out: LinkId(leg.out),
                    junction: net.junctions[j].at,
                    leg: u,
                    median,
                });
            }
            [near, far]
        };
        // Each street's two sidewalks, the one starting further south, or west, first.
        for laid in &net.streets {
            let links = &laid.forward;
            let (first, last) = (net.links[links[0]].from, net.links[*links.last().unwrap()].to);
            let leg_at =
                |j: usize, f: &dyn Fn(&plan::Leg) -> bool| net.junctions[j].legs.iter().position(f).expect("a street's link is a leg");
            let out_at = |j: usize, l: usize| leg_at(j, &|leg| leg.out == l);
            let in_at = |j: usize, l: usize| leg_at(j, &|leg| leg.into == l);
            // Where a side starts and ends: `o` beside a gate, or at a foot of the leg.
            let beside = |j: usize, l: usize, right: bool| {
                let (at, u) = (net.junctions[j].at, unit(l));
                let side = if right { [u[1], -u[0]] } else { [-u[1], u[0]] };
                [at[0] + o * side[0], at[1] + o * side[1]]
            };
            // A street's end at a gate or a cul-de-sac's head is open: its sidewalks start or end
            // beside it, and at a gate they are the walkway's ends.
            let (open_start, open_end) = (net.junctions[first].legs.len() < 2, net.junctions[last].legs.len() < 2);
            let gate_start = open_start && at_edge(net.junctions[first].at, [width, height]);
            let gate_end = open_end && at_edge(net.junctions[last].at, [width, height]);
            // Walking out along the first link, the right side starts at its leg's right foot;
            // walking in along the last, it ends at that leg's left foot.
            let start = |right: bool| {
                if open_start {
                    beside(first, links[0], right)
                } else {
                    w.node(feet[first][out_at(first, links[0])][usize::from(!right)])
                }
            };
            let mut sides = [true, false];
            sides.sort_by_key(|&right| {
                let (x, y) = key(start(right));
                (y, x)
            });
            let mut laid = Vec::new();
            for right in sides {
                let a = if open_start {
                    w.add_node(beside(first, links[0], right))
                } else {
                    feet[first][out_at(first, links[0])][usize::from(!right)]
                };
                let b = if open_end {
                    w.add_node(beside(last, *links.last().unwrap(), right))
                } else {
                    feet[last][in_at(last, *links.last().unwrap())][usize::from(right)]
                };
                laid.push((right, a, b));
                if gate_start {
                    w.add_end(a);
                }
                if gate_end {
                    w.add_end(b);
                }
                let mut at = a;
                for m in 1..links.len() {
                    let j = net.links[links[m]].from;
                    let n = net.junctions[j].legs.len();
                    let (arrive, leave) = (in_at(j, links[m - 1]), out_at(j, links[m]));
                    // The right side arrives at the left foot of the leg it came by, crosses the
                    // legs anticlockwise to the one it leaves by and leaves from its right foot;
                    // the left side arrives at the right foot and crosses clockwise. The kerb
                    // walks between are laid already.
                    if right {
                        w.add_sidewalk(at, feet[j][arrive][1]);
                        let mut i = (arrive + 1) % n;
                        while i != leave {
                            cross(&mut w, &mut crossings, j, i);
                            i = (i + 1) % n;
                        }
                        at = feet[j][leave][0];
                    } else {
                        w.add_sidewalk(at, feet[j][arrive][0]);
                        let mut i = (arrive + n - 1) % n;
                        while i != leave {
                            cross(&mut w, &mut crossings, j, i);
                            i = (i + n - 1) % n;
                        }
                        at = feet[j][leave][1];
                    }
                }
                w.add_sidewalk(at, b);
            }
            // At a cul-de-sac's head the two sidewalks run on round it, `o` beyond the head
            // between its kerb and the building line, and meet: a walker turns back there.
            for (head, j, l, forward) in
                [(open_start && !gate_start, first, links[0], false), (open_end && !gate_end, last, *links.last().unwrap(), true)]
            {
                if !head {
                    continue;
                }
                let (at, u) = (net.junctions[j].at, unit(l));
                let out = if forward { [u[0], u[1]] } else { [-u[0], -u[1]] };
                let beyond = [at[0] + o * out[0], at[1] + o * out[1]];
                let round: Vec<(bool, usize)> = laid
                    .iter()
                    .map(|&(right, a, b)| {
                        let side = if right == forward { [u[1], -u[0]] } else { [-u[1], u[0]] };
                        let corner = w.add_node([beyond[0] + o * side[0], beyond[1] + o * side[1]]);
                        w.add_sidewalk(if forward { b } else { a }, corner);
                        (right, corner)
                    })
                    .collect();
                w.add_sidewalk(round[0].1, round[1].1);
            }
        }
        // A way over every leg of a junction where three or more meet that no sidewalk crossed:
        // a T's through legs.
        for &j in &order {
            if net.junctions[j].legs.len() < 3 {
                continue;
            }
            for i in 0..net.junctions[j].legs.len() {
                cross(&mut w, &mut crossings, j, i);
            }
        }
        let least = |polygon: &[[f64; 2]]| key(polygon.iter().fold([f64::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]));
        if let Some(map) = &self.map {
            // The blocks between the streets, then the bands between them and the edge, from
            // the west and the south.
            let mut regions: Vec<(Vec<[f64; 2]>, Vec<bool>)> =
                net.faces.iter().map(|f| (f.polygon.clone(), vec![false; f.polygon.len()])).collect();
            regions.extend(bands(net, map.size));
            regions.sort_by_key(|(polygon, _)| least(polygon));
            for (polygon, edge) in &regions {
                self.face_walls(&mut w, net, polygon, edge, &reach, h, s);
            }
            return (w, crossings);
        }
        // Blocks between the streets, and the city's edge: each bound, and whether a street,
        // rather than the edge, lies beyond it.
        let spans = |at: &[f64], to: f64| -> Vec<(f64, f64, bool, bool)> {
            let mut b = vec![(0.0, at[0] - h, false, true)];
            b.extend(at.windows(2).map(|p| (p[0] + h, p[1] - h, true, true)));
            b.push((at[at.len() - 1] + h, to, true, false));
            b
        };
        let inset = |street: bool| if street { s } else { 0.0 };
        for &(x0, x1, west, east) in &spans(&xs, width) {
            for &(y0, y1, south, north) in &spans(&ys, height) {
                if west && east && south && north {
                    // The faces within the block, west to east and south to north.
                    let within = |p: [f64; 2]| x0 <= p[0] && p[0] <= x1 && y0 <= p[1] && p[1] <= y1;
                    let mut faces: Vec<&plan::Face> = net.faces.iter().filter(|f| within(f.centre())).collect();
                    faces.sort_by_key(|f| least(&f.polygon));
                    for face in faces {
                        self.face_walls(&mut w, net, &face.polygon, &vec![false; face.polygon.len()], &reach, h, s);
                    }
                    continue;
                }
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

    /// The walls of the region `polygon`, a block or a part of one, or a band beside the city's
    /// edge, `edge[i]` whether its side from vertex `i` lies along the edge, where there is no
    /// street to draw in from: along its building line, the region drawn in by half a street and
    /// a sidewalk, anticlockwise from its south-western corner, where it has room for one; then
    /// along its kerbs, the region drawn in by half a street, flattest first and from the south,
    /// each from its western end, and open for a sidewalk's width where a crossing meets it,
    /// `reach` out along the leg from the junction, as [`walkway`](Self::walkway) lays them: from
    /// a corner out to the crossing, and either side of where one lands on a kerb that runs
    /// straight on.
    #[allow(clippy::too_many_arguments)]
    fn face_walls(&self, w: &mut Walkway, net: &plan::Network, polygon: &[[f64; 2]], edge: &[bool], reach: &[Vec<f64>], h: f64, s: f64) {
        let n = polygon.len();
        // A vertex a side runs straight through; a cul-de-sac's head, where the polygon turns
        // back on itself, is a corner.
        let straight = |i: usize| {
            let (a, b, c) = (polygon[(i + n - 1) % n], polygon[i], polygon[(i + 1) % n]);
            let scale = (b[0] - a[0]).hypot(b[1] - a[1]) * (c[0] - b[0]).hypot(c[1] - b[1]);
            let on = (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1]);
            turn(a, b, c).abs() <= 1e-9 * scale && on > 0.0
        };
        let proper: Vec<usize> = (0..n).filter(|&i| !straight(i)).collect();
        let corners: Vec<[f64; 2]> = proper.iter().map(|&i| polygon[i]).collect();
        let by = |d: f64| -> Vec<f64> { edge.iter().map(|&e| if e { 0.0 } else { d }).collect() };
        // The room for a building line is the region's outline's, any cul-de-sac's slit closed.
        let outline = plan::outline(polygon);
        let room = if outline.len() == n { inset_area_by(polygon, &by(h + s)) } else { inset_area(&outline, h + s) };
        if room > 0.0 {
            let corner_by: Vec<f64> = proper.iter().map(|&i| if edge[i] { 0.0 } else { h + s }).collect();
            if let Some(line) = inset_with_caps(&corners, &corner_by) {
                let line: Vec<[f64; 2]> = line.into_iter().map(|(_, p)| p).collect();
                let m = line.len();
                let from = (0..m).min_by(|&a, &b| line[a][0].total_cmp(&line[b][0]).then(line[a][1].total_cmp(&line[b][1]))).unwrap();
                // Anticlockwise: the clockwise line read backwards.
                for k in 0..m {
                    let (a, b) = (line[(from + m - k) % m], line[(from + 2 * m - k - 1) % m]);
                    w.add_wall(a, b);
                }
            }
        }
        let Some(kerb) = inset_with_caps(polygon, &by(h)) else { return };
        // Where the kerb from vertex `i` is open, m along the side leaving it the way `d` points:
        // from the kerb's end out to the crossing's far edge at a corner, and about the crossing
        // where the kerb runs straight through.
        let open = |i: usize, d: [f64; 2], from: [f64; 2]| -> Option<(f64, f64)> {
            let j = net.junction_at(polygon[i])?;
            let junction = &net.junctions[j];
            if junction.legs.len() < 3 {
                return None;
            }
            let along = |l: usize| {
                let (a, b) = (junction.at, net.junctions[net.links[l].to].at);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                (dx * d[0] + dy * d[1]) / dx.hypot(dy)
            };
            let leg =
                (0..junction.legs.len()).max_by(|&a, &b| along(junction.legs[a].out).total_cmp(&along(junction.legs[b].out))).unwrap();
            let r = reach[j][leg] - ((from[0] - junction.at[0]) * d[0] + (from[1] - junction.at[1]) * d[1]);
            Some(if straight(i) { (r - s / 2.0, r + s / 2.0) } else { (0.0, r + s / 2.0) })
        };
        // Each kerb from one corner to the next, through any vertex where it runs straight on,
        // less its openings; along the edge there is none. A cul-de-sac's head is two corners,
        // either end of the cap round it.
        let stops: Vec<usize> = (0..kerb.len()).filter(|&k| !straight(kerb[k].0)).collect();
        let mut walls: Vec<([f64; 2], [f64; 2])> = Vec::new();
        for (c, &k) in stops.iter().enumerate() {
            let (i, a) = kerb[k];
            if edge[i] {
                continue;
            }
            let next = stops[(c + 1) % stops.len()];
            let (end, b) = kerb[next];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = dx.hypot(dy);
            let u = [dx / len, dy / len];
            let back = |(p, q): (f64, f64)| (len - q, len - p);
            let mut gaps: Vec<(f64, f64)> = open(i, u, a).into_iter().collect();
            gaps.extend(open(end, [-u[0], -u[1]], b).map(back));
            let mut m = (k + 1) % kerb.len();
            while m != next {
                let v = kerb[m].0;
                gaps.extend(open(v, u, a));
                gaps.extend(open(v, [-u[0], -u[1]], b).map(back));
                m = (m + 1) % kerb.len();
            }
            gaps.sort_by(|x, y| x.0.total_cmp(&y.0));
            let mut from = 0.0;
            for (p, q) in gaps.into_iter().chain(std::iter::once((len, len))) {
                if p > from + 1e-9 {
                    let (p, q) = ([a[0] + from * u[0], a[1] + from * u[1]], [a[0] + p * u[0], a[1] + p * u[1]]);
                    walls.push(if (p[0], p[1]) <= (q[0], q[1]) { (p, q) } else { (q, p) });
                }
                from = from.max(q);
            }
        }
        let rank = |(p, q): &([f64; 2], [f64; 2])| {
            let steep = (q[1] - p[1]).abs() > (q[0] - p[0]).abs();
            let (x, y) = ((p[0] / plan::RESOLUTION).round() as i64, (p[1] / plan::RESOLUTION).round() as i64);
            if steep {
                (true, x, y)
            } else {
                (false, y, x)
            }
        };
        walls.sort_by_key(rank);
        for (a, b) in walls {
            w.add_wall(a, b);
        }
    }

    /// The junctions whose control is chosen by their point, with
    /// [`control_at`](Self::control_at): a built street's where three or more legs meet off the
    /// lattice, and on a free map the founded junctions where three or more meet.
    pub fn chosen_junctions(&self) -> Vec<[f64; 2]> {
        let plan = self.plan();
        let founded = if self.free() { 0 } else { plan.net.declared };
        plan.net.junctions[founded..].iter().filter(|j| j.legs.len() >= 3 && self.lattice_point(j.at).is_none()).map(|j| j.at).collect()
    }

    /// The city's gates.
    pub fn gates(&self) -> Vec<Gate> {
        self.plan().gates.clone()
    }

    /// Each of the plan's junctions that is a [`Bend`], as one, by the lane graph's junction id.
    pub fn bends(&self) -> Vec<Option<Bend>> {
        self.plan().bends.clone()
    }

    /// Intersections per area over the city and around each block, counting a junction where
    /// `legs` or more legs meet, within `buffer` m of each block's centre, and the share of them
    /// where four or more meet: a [`DesignDensity`]. On a grid a block's centre is its cell's; on
    /// a free map its founded face's.
    pub fn design_measures(&self, buffer: f64, legs: usize) -> DesignDensity {
        assert!(buffer > 0.0 && legs >= 3, "a buffer of {buffer} m and {legs} legs");
        let plan = self.plan();
        let at: Vec<([f64; 2], bool)> =
            plan.net.junctions.iter().filter(|j| j.legs.len() >= legs).map(|j| (j.at, j.legs.len() >= 4)).collect();
        let share = |four_way: usize, of: usize| (of > 0).then(|| four_way as f64 / of as f64);
        let faces: Vec<([f64; 2], &plan::Face)> = plan.net.faces.iter().map(|f| (f.centre(), f)).collect();
        let size = self.size();
        let blocks = self
            .cells()
            .into_iter()
            .map(|(column, row)| {
                let centre = match &self.map {
                    Some(_) => plan.blocks[column - 1].centre(),
                    None => {
                        let Grid { block, edge, .. } = self.grid;
                        [edge + (column as f64 - 0.5) * block, edge + (row as f64 - 0.5) * block]
                    }
                };
                let within: Vec<bool> =
                    at.iter().filter(|(p, _)| (p[0] - centre[0]).hypot(p[1] - centre[1]) <= buffer).map(|&(_, four)| four).collect();
                let (intersections, four_way) = (within.len(), within.iter().filter(|&&four| four).count());
                let area = disc_in_rectangle(centre, buffer, size);
                let density = intersections as f64 / area;
                let block_size =
                    BlockSize::over(faces.iter().filter(|(c, _)| (c[0] - centre[0]).hypot(c[1] - centre[1]) <= buffer).map(|&(_, f)| f));
                BlockDesignDensity {
                    column,
                    row,
                    centre,
                    intersections,
                    area,
                    density,
                    four_way,
                    four_way_share: share(four_way, intersections),
                    block_size,
                }
            })
            .collect();
        let area = size[0] * size[1];
        let four_way = at.iter().filter(|&&(_, four)| four).count();
        DesignDensity {
            intersections: at.len(),
            area,
            density: at.len() as f64 / area,
            four_way,
            four_way_share: share(four_way, at.len()),
            block_size: BlockSize::over(plan.net.faces.iter()),
            blocks,
        }
    }

    /// The bend at `net`'s junction `j`, if it is one: a junction of two legs that turn, at a point
    /// between the first and the last of a street by points, founded or built, with the radius the
    /// street gives it; or a cul-de-sac's head, a junction of one leg within a block, with none.
    /// Two streets' ends meeting there, or the lattice's corner, make a junction and not a bend,
    /// and their turning speed stays the connectors' question; a gate is neither.
    fn bend_at(&self, net: &plan::Network, j: usize) -> Option<Bend> {
        let junction = &net.junctions[j];
        if let [_] = junction.legs.as_slice() {
            let head = !at_edge(junction.at, self.size());
            return head.then_some(Bend { radius: None, deflection: std::f64::consts::PI, head: true });
        }
        let [a, b] = junction.legs.as_slice() else { return None };
        let deflection = std::f64::consts::PI - wrap(b.bearing - a.bearing).abs();
        if deflection < ANGLE_TOL {
            return None;
        }
        let founded = self.map.iter().flat_map(|m| m.streets.iter().map(|s| (&s.points, &s.bends)));
        let built = self.streets.iter().map(|s| (&s.points, &s.bends));
        founded.chain(built).find_map(|(points, bends)| {
            let i = points[1..points.len() - 1].iter().position(|&p| near(p, junction.at))?;
            Some(Bend { radius: bends.get(i).copied(), deflection, head: false })
        })
    }

    /// The sites behind `gate`.
    pub fn sites_at(&self, gate: &Gate) -> impl Iterator<Item = &Site> {
        let (side, street) = (gate.side, gate.street);
        self.demand.sites.iter().filter(move |s| self.street_number(&s.street) == Some(street) && s.side.is_none_or(|x| x == side))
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
        let face = &net.faces[self.face(&plan, column, row, part)];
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

    /// Opens `streets` built by points, being built or not, as [`open`](Self::open) opens the
    /// lattice's segments: a block a street now runs across is cut into the parts the plan's
    /// faces make of it, each use on it spread over them by the ground each has between the
    /// streets round it, out of what the block had, so the street's strip is lost.
    pub fn open_streets(&mut self, streets: &[Street]) {
        let was = self.parts();
        self.street_works.retain(|s| !streets.contains(s));
        let new: Vec<Street> = streets.iter().filter(|s| !self.streets.contains(s)).cloned().collect();
        self.streets.extend(new);
        self.repart(&was);
    }

    /// Takes `streets` built by points, or being built, down, as [`take_down`](Self::take_down)
    /// takes the lattice's segments down.
    pub fn take_down_streets(&mut self, streets: &[Street]) {
        let was = self.parts();
        self.streets.retain(|s| !streets.contains(s));
        self.street_works.retain(|s| !streets.contains(s));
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

    /// Each block's parts, by column and row, in [`Part`]'s order, each with the ground it has
    /// between the kerbs of the streets round it, m²: [`Part::Whole`] alone if it is not cut.
    fn parts(&self) -> Vec<BlockParts> {
        let plan = self.plan();
        let half = self.grid.street_width() / 2.0;
        self.cells()
            .into_iter()
            .map(|(c, r)| {
                let mut parts: Vec<(Part, f64)> =
                    self.named(&plan, c, r).into_iter().map(|(f, part)| (part, inset_area(&plan.net.faces[f].outline(), half))).collect();
                parts.sort_by(|a, b| a.0.cmp(&b.0));
                ((c, r), parts)
            })
            .collect()
    }

    /// Spreads each use on a block whose parts are no longer those in `was` over the parts it
    /// has now, each by the ground it has between the streets round it, out of what the block's
    /// parts had: a street built across the block takes its strip, and one taken down does not
    /// give it back, the parts then sharing what they had. For a street across a block's middle
    /// each half keeps half of what is left of the block, and each quarter a quarter of that.
    fn repart(&mut self, was: &[BlockParts]) {
        for ((column, row), parts) in self.parts() {
            let before = &was.iter().find(|w| w.0 == (column, row)).expect("every block had parts").1;
            if before.len() == parts.len() && before.iter().zip(&parts).all(|(b, p)| b.0 == p.0) {
                continue;
            }
            let ground = |parts: &[(Part, f64)]| parts.iter().map(|p| p.1).sum::<f64>();
            let out_of = ground(before).max(ground(&parts));
            let share = |area: f64| if out_of > 0.0 { area / out_of } else { 1.0 / parts.len() as f64 };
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
                parts.iter().map(move |&(part, area)| Block {
                    dwellings: b.dwellings.map(|x| x * share(area)),
                    floor_area: b.floor_area.map(|x| x * share(area)),
                    leasable_area: b.leasable_area.map(|x| x * share(area)),
                    part,
                    ..b.clone()
                })
            });
            blocks.splice(at..at, spread);
            self.demand.blocks = blocks;
        }
    }

    /// The share of a block's floor a street built across it takes: its width over the block's
    /// width between the kerbs of the streets round it; on a free map, over the side of a square
    /// of a block's mean area.
    pub fn strip(&self) -> f64 {
        let w = self.grid.street_width();
        let block = match &self.map {
            Some(_) => {
                let blocks = &self.plan().blocks;
                (blocks.iter().map(|f| f.area).sum::<f64>() / blocks.len() as f64).sqrt()
            }
            None => self.grid.block,
        };
        w / (block - w)
    }

    /// Where the city's trips start and end: each gate, in the order of [`gates`](Self::gates),
    /// then each block with anything on it, by row and then column, each on its links that are
    /// not closed.
    pub fn ends(&self) -> Vec<End> {
        let mut ends: Vec<End> = self
            .gates()
            .into_iter()
            .map(|g| End { on: vec![g.entry], off: vec![g.exit], share: vec![1.0], place: Place::Gate(g) })
            .collect();
        let mut blocks: Vec<(usize, usize, Part)> = self.demand.blocks.iter().map(|b| (b.row, b.column, b.part)).collect();
        blocks.sort();
        blocks.dedup();
        for (row, column, part) in blocks {
            let kerbs = self.kerbs_of(column, row, part);
            let share = self.kerb_shares(&kerbs);
            ends.push(End { on: kerbs.clone(), off: kerbs, share, place: Place::Block(column, row, part) });
        }
        // A closed link takes no trips; the links left open share them out again by their shares.
        for end in &mut ends {
            let open: Vec<bool> = end.on.iter().map(|l| !self.closed.contains(l)).collect();
            end.on.retain(|l| !self.closed.contains(l));
            end.off.retain(|l| !self.closed.contains(l));
            end.share = end.share.iter().zip(&open).filter(|(_, &o)| o).map(|(&s, _)| s).collect();
            let sum: f64 = end.share.iter().sum();
            if sum > 0.0 {
                end.share.iter_mut().for_each(|s| *s /= sum);
            }
        }
        ends
    }

    /// The share of a block's trips each of its kerbs `kerbs` takes, by
    /// [`kerb_split`](Self::kerb_split): an equal share each, or each its length's share of
    /// their sum.
    pub fn kerb_shares(&self, kerbs: &[LinkId]) -> Vec<f64> {
        match self.kerb_split {
            KerbSplit::Equal => vec![1.0 / kerbs.len() as f64; kerbs.len()],
            KerbSplit::Frontage => {
                let plan = self.plan();
                let lengths: Vec<f64> = kerbs.iter().map(|l| plan.net.links[l.0].length).collect();
                let sum: f64 = lengths.iter().sum();
                lengths.iter().map(|l| l / sum).collect()
            }
        }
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
    /// feeding each link it starts trips on as a steady flow at that link's share of its rate in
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
            for (&link, &share) in end.on.iter().zip(&end.share) {
                let headway = if rate * share > 0.0 { 1.0 / (rate * share) } else { f64::INFINITY };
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

/// A block, by column and row, with its parts in [`Part`]'s order, each with the ground it has
/// between the kerbs of the streets round it, m².
type BlockParts = ((usize, usize), Vec<(Part, f64)>);

/// Junction `j`'s first axis: the bearing of a leg of the street that was there first, the one
/// laid earliest among those that meet there; east, where no street does.
fn axis_of(net: &plan::Network, j: usize) -> f64 {
    net.junctions[j].legs.iter().min_by_key(|leg| net.links[leg.out].street).map_or(0.0, |leg| leg.bearing)
}

/// How far out along each leg of junction `j` its crossing lies, m from the junction: as far as
/// the further of the two corners either side of the leg, `corner(i)` being the one in the gap
/// after leg `i`. Nothing where fewer than three legs meet.
fn mouths(net: &plan::Network, j: usize, corner: &dyn Fn(usize) -> [f64; 2]) -> Vec<f64> {
    let legs = &net.junctions[j].legs;
    let n = legs.len();
    if n < 3 {
        return Vec::new();
    }
    let at = net.junctions[j].at;
    (0..n)
        .map(|i| {
            let b = net.junctions[net.links[legs[i].out].to].at;
            let (dx, dy) = (b[0] - at[0], b[1] - at[1]);
            let len = dx.hypot(dy);
            let along = |p: [f64; 2]| ((p[0] - at[0]) * dx + (p[1] - at[1]) * dy) / len;
            along(corner(i)).max(along(corner((i + n - 1) % n)))
        })
        .collect()
}

/// Whether a founded street can be reached from `net`'s junction `from` along its links.
fn reaches_founded(net: &plan::Network, from: usize) -> bool {
    let mut seen = vec![false; net.junctions.len()];
    let mut stack = vec![from];
    while let Some(j) = stack.pop() {
        if std::mem::replace(&mut seen[j], true) {
            continue;
        }
        for leg in &net.junctions[j].legs {
            if leg.out < net.founded {
                return true;
            }
            stack.push(net.links[leg.out].to);
        }
    }
    false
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
            assert_eq!(bearing(g, l), bearing(f, l));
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
    fn intersections_are_junctions_of_three_legs_or_more_within_a_buffer_clipped_to_the_city() {
        let mut c = city();
        let half_mile = 804.672;
        let d = c.design_measures(half_mile, 3);
        assert_eq!((d.intersections, d.area, d.blocks.len()), (16, 760.0 * 760.0, 9));
        // The lattice's sixteen crossings are all four-way.
        assert_eq!((d.four_way, d.four_way_share), (16, Some(1.0)));
        // The streets enclose nine faces of 120 m by 120 m between their middle lines.
        let size = |s: Option<BlockSize>| s.map(|s| (s.faces, s.mean_area.round(), s.mean_perimeter.round()));
        assert_eq!(size(d.block_size), Some((9, 14_400.0, 480.0)));
        // Clifton's half mile reaches every corner of the starter city from every block, so each
        // block reads the city's figure.
        for b in &d.blocks {
            assert_eq!((b.intersections, b.four_way, b.four_way_share), (16, 16, Some(1.0)), "{b:?}");
            assert!((b.area - d.area).abs() < 1.0 && (b.density - d.density).abs() < 1e-12, "{b:?}");
            assert_eq!(size(b.block_size), size(d.block_size), "{b:?}");
        }
        // A buffer within the city is a whole disc, and sees the block's own four corners.
        let short = c.design_measures(150.0, 3);
        let sw = &short.blocks[0];
        assert_eq!((sw.column, sw.row, sw.centre, sw.intersections), (1, 1, [260.0, 260.0], 4));
        assert!((sw.area - std::f64::consts::PI * 150.0 * 150.0).abs() < 1.0, "{}", sw.area);
        assert!((short.blocks[4].centre, short.blocks[8].centre) == ([380.0, 380.0], [500.0, 500.0]));
        // A street across a block makes two junctions of three legs; a crossing has four. The two
        // Ts lower the four-way share from one to 16 of 18, and a buffer of three legs that sees
        // only four-way junctions reads a share of one.
        let cut = vec![Segment::new([2, 1], [2, 2]).unwrap(), Segment::new([2, 2], [2, 3]).unwrap()];
        c.open(&cut);
        let (three, four) = (c.design_measures(half_mile, 3), c.design_measures(half_mile, 4));
        assert_eq!((three.intersections, four.intersections), (18, 16));
        assert_eq!((three.four_way, three.four_way_share), (16, Some(16.0 / 18.0)));
        assert_eq!((four.four_way, four.four_way_share), (16, Some(1.0)));
        // The cut runs up the middle of the south-west block from the first row's street to the
        // second's, so within 150 m that block sees its four corners and both Ts, four of six, and
        // the middle block sees its four corners and the nearer T, 134 m off, four of five.
        let short = c.design_measures(150.0, 3);
        let sw = &short.blocks[0];
        assert_eq!((sw.centre, sw.intersections, sw.four_way), ([260.0, 260.0], 6, 4), "{sw:?}");
        assert!((sw.four_way_share.unwrap() - 4.0 / 6.0).abs() < 1e-12);
        let middle = &short.blocks[4];
        assert_eq!(
            (middle.centre, middle.intersections, middle.four_way, middle.four_way_share),
            ([380.0, 380.0], 5, 4, Some(0.8)),
            "{middle:?}"
        );
        // A buffer that sees no intersection has no share, and reads the block's own face.
        let none = c.design_measures(10.0, 3);
        assert_eq!((none.blocks[8].intersections, none.blocks[8].four_way_share), (0, None));
        assert_eq!(size(none.blocks[8].block_size), Some((1, 14_400.0, 480.0)));
        // The cut halves the south-west block into two faces of 60 m by 120 m, so the city's ten
        // faces average 12 960 m² and 456 m round. Within 140 m of its centre lie the two halves'
        // centres and those of the two whole blocks beside it, 120 m off; within 140 m of the
        // middle block's lie the five whole blocks', the nearer half's being 150 m off.
        assert_eq!(size(three.block_size), Some((10, 12_960.0, 456.0)));
        let near = c.design_measures(140.0, 3);
        assert_eq!(size(near.blocks[0].block_size), Some((4, 10_800.0, 420.0)), "{:?}", near.blocks[0]);
        assert_eq!(size(near.blocks[4].block_size), Some((5, 14_400.0, 480.0)), "{:?}", near.blocks[4]);
    }

    #[test]
    fn a_bend_is_not_an_intersection_and_a_free_block_is_read_over_the_ground_the_city_has() {
        let half_mile = 804.672;
        let d = free().design_measures(half_mile, 3);
        let lane = "points = [[600.0, 180.0], [640.0, 514.0]]";
        let bent = "points = [[600.0, 180.0], [650.0, 350.0], [640.0, 514.0]]";
        let bent = free_with(lane, bent).unwrap().design_measures(half_mile, 3);
        assert_eq!(bent.intersections, d.intersections);
        assert_eq!((d.area, d.blocks.len()), (900.0 * 700.0, free().cells().len()));
        // No disc of a half mile fits in the free city, so every block's buffer is clipped to the
        // city, and from every block it reaches the city's far corner, so each reads the city's.
        let disc = std::f64::consts::PI * half_mile * half_mile;
        assert!(d.blocks.iter().all(|b| b.area < disc && (b.area - d.area).abs() < 1.0 && b.intersections == d.intersections));
        // Within 300 m a block in the middle sees more of them than one by the edge, over a
        // disc clipped by the edge.
        let near = free().design_measures(300.0, 3);
        let seen: Vec<usize> = near.blocks.iter().map(|b| b.intersections).collect();
        assert!(seen.iter().any(|&n| n < d.intersections) && seen.iter().max() > seen.iter().min(), "{seen:?}");
        let disc = std::f64::consts::PI * 300.0 * 300.0;
        assert!(near.blocks.iter().any(|b| b.area < disc - 1.0) && near.blocks.iter().all(|b| b.area <= disc + 1.0), "{near:?}");
        let (lo, hi) = near.blocks.iter().fold((f64::INFINITY, 0.0), |(lo, hi), b| (b.density.min(lo), b.density.max(hi)));
        assert!(hi > lo && lo > 0.0, "{lo} {hi}");
    }

    #[test]
    fn a_block_s_kerbs_share_its_trips_equally_or_by_their_length_as_the_city_splits_them() {
        let mut c = city();
        let shares = |c: &StarterCity, place: Place| {
            let e = c.ends().into_iter().find(|e| e.place == place).expect("an end at the place");
            assert_eq!((e.on.len(), e.off.len()), (e.share.len(), e.share.len()));
            assert!((e.share.iter().sum::<f64>() - 1.0).abs() < 1e-12);
            e.share
        };
        let near = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-12);
        // A gate's one link takes all its trips, and a whole grid block's four kerbs a quarter each.
        assert!(c.ends().iter().filter(|e| matches!(e.place, Place::Gate(_))).all(|e| e.share == [1.0]));
        assert_eq!(shares(&c, Place::Block(1, 1, Part::Whole)), [0.25; 4]);
        // Every kerb of a whole grid block is a block long, so the two splits coincide there.
        c.kerb_split = KerbSplit::Frontage;
        assert!(near(&shares(&c, Place::Block(1, 1, Part::Whole)), &[0.25; 4]));
        // Cut north–south, each half has two kerbs of a block and two of half one, and its
        // neighbour south of it five, one side cut in two: by frontage a third and a sixth, and
        // a quarter and an eighth; by the equal split a quarter and a fifth.
        let cut = vec![Segment::new([2, 1], [2, 2]).unwrap(), Segment::new([2, 2], [2, 3]).unwrap()];
        c.open(&cut);
        let sorted = |mut v: Vec<f64>| {
            v.sort_by(f64::total_cmp);
            v
        };
        for part in [Part::West, Part::East] {
            assert!(near(&sorted(shares(&c, Place::Block(1, 1, part))), &[1.0 / 6.0, 1.0 / 6.0, 1.0 / 3.0, 1.0 / 3.0]));
        }
        assert!(near(&sorted(shares(&c, Place::Block(1, 2, Part::Whole))), &[0.125, 0.125, 0.25, 0.25, 0.25]));
        c.kerb_split = KerbSplit::Equal;
        assert_eq!(shares(&c, Place::Block(1, 1, Part::West)), [0.25; 4]);
        assert_eq!(shares(&c, Place::Block(1, 2, Part::Whole)), [0.2; 5]);
        // A kerb closed takes none, and the others share them out again.
        c.kerb_split = KerbSplit::Frontage;
        let kerbs = c.kerbs_of(1, 1, Part::West);
        let longest = *kerbs.iter().max_by(|a, b| c.plan().net.links[a.0].length.total_cmp(&c.plan().net.links[b.0].length)).unwrap();
        c.closed.push(longest);
        let e = c.ends().into_iter().find(|e| e.place == Place::Block(1, 1, Part::West)).unwrap();
        assert!(!e.on.contains(&longest) && e.on.len() == 3);
        assert!(near(&sorted(e.share), &[0.25, 0.25, 0.5]));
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
    fn a_street_may_end_within_a_block_as_a_cul_de_sac_but_not_in_a_band_or_too_near_the_streets_round_it() {
        let mut c = city();
        let street = |points: &[[f64; 2]]| Street { points: points.to_vec(), bends: Vec::new() };
        let refusal = |c: &StarterCity, s: &Street| c.street_refusal(s, StreetLimits::NONE);
        // Up from the first row's street into the south-west block, x 200 to 320 and y 200 to 320.
        let spur = street(&[[260.0, 200.0], [260.0, 260.0]]);
        assert_eq!(refusal(&c, &spur), None);
        // Into the band at the west edge, where it would end on nothing.
        assert_eq!(
            refusal(&c, &street(&[[200.0, 260.0], [100.0, 260.0]])).unwrap(),
            "the street would end at [100.0, 260.0] outside the blocks"
        );
        // The head needs a street's width and two sidewalks, 24 m, between it and the streets round
        // the block, so the kerb round the head and the building line round that have room.
        assert_eq!(
            refusal(&c, &street(&[[260.0, 200.0], [260.0, 300.0]])).unwrap(),
            "the street would end at [260.0, 300.0], too near the streets round its block for its turning head"
        );
        assert_eq!(refusal(&c, &street(&[[260.0, 200.0], [260.0, 295.0]])), None);
        let (before, ends) = (c.plan().graph.clone(), c.ends().len());
        c.open_streets(std::slice::from_ref(&spur));
        // The block stays whole: the spur's two kerbs join its four, the south one cut at the mouth,
        // and each takes an equal share of its trips. Its ground is its outline drawn in, the
        // slit the spur makes closed again.
        assert_eq!(c.cut(1, 1), None);
        let kerbs = c.kerbs(1, 1);
        assert_eq!(kerbs.len(), 7);
        assert_eq!(c.kerb_shares(&kerbs), vec![1.0 / 7.0; 7]);
        assert!(c.ends().iter().any(|e| e.place == Place::Block(1, 1, Part::Whole) && e.on == kerbs));
        assert_eq!(c.ends().len(), ends);
        let ground = c.block_ground(1, 1);
        assert_eq!(ground.len(), 1);
        assert_eq!(ground[0], vec![[308.0, 212.0], [212.0, 212.0], [212.0, 308.0], [308.0, 308.0]]);
        // The mouth cuts the row's street in two each way, and the spur runs out and back.
        let g = c.plan().graph.clone();
        assert_eq!((g.link_count(), g.junction_count()), (before.link_count() + 4, before.junction_count() + 2));
        // A street may end on the spur, which it cuts both ways; taking the spur down would leave it
        // joined to nothing.
        let branch = street(&[[260.0, 230.0], [290.0, 230.0]]);
        assert_eq!(refusal(&c, &branch), None);
        c.open_streets(std::slice::from_ref(&branch));
        assert_eq!(c.kerbs(1, 1).len(), 11);
        assert_eq!(c.demolish_street_refusal(&spur).unwrap(), "a street would be left at [260.0, 230.0] joined to no founded street");
        assert_eq!(c.demolish_street_refusal(&branch), None);
        c.take_down_streets(&[branch, spur]);
        assert_eq!((c.kerbs(1, 1).len(), c.plan().graph.link_count()), (4, before.link_count()));
    }

    #[test]
    fn a_cul_de_sac_s_sidewalks_turn_round_its_head_between_its_kerb_and_the_building_line() {
        let mut c = city();
        let (before, _) = c.walkway();
        let spur = Street { points: vec![[260.0, 200.0], [260.0, 260.0]], bends: Vec::new() };
        c.open_streets(std::slice::from_ref(&spur));
        let (w, _) = c.walkway();
        // The head is no end of the walkway: the two sidewalks meet round it, `o` beyond the
        // head and `o` out from the street's axis, between the kerb cap 9 m beyond the head and
        // the building line's 12 m beyond it; the block's walls run round the slit it makes.
        assert_eq!(w.ends().len(), before.ends().len());
        let close = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6;
        let node = |at: [f64; 2]| (0..w.node_count()).find(|&n| close(w.node(n), at));
        let (left, right) = (node([249.5, 270.5]).unwrap(), node([270.5, 270.5]).unwrap());
        assert!(w.ways(left).iter().any(|way| way.to == right));
        let wall = |a: [f64; 2], b: [f64; 2]| w.walls().iter().any(|&(p, q)| (close(p, a) && close(q, b)) || (close(p, b) && close(q, a)));
        assert!(wall([251.0, 269.0], [269.0, 269.0]), "kerb cap in {:?}", w.walls());
        assert!(wall([248.0, 272.0], [272.0, 272.0]), "building cap in {:?}", w.walls());
        assert!(wall([248.0, 272.0], [248.0, 212.0]) && wall([272.0, 212.0], [272.0, 272.0]), "building line in {:?}", w.walls());
        // The block's south kerb and building line each part at the mouth, and gain the slit's
        // two sides and its cap.
        let added: Vec<([f64; 2], [f64; 2])> = w.walls().iter().copied().filter(|wall| !before.walls().contains(wall)).collect();
        assert_eq!(added.len(), 10, "{added:?}");
        assert!(added.iter().all(|&(p, q)| (p[0] >= 200.0 && q[0] <= 320.0) || (p[1] >= 200.0 && q[1] <= 320.0)), "{added:?}");
        assert_eq!(w.walls().len(), before.walls().len() + 8);
        // The walls stand clear of every sidewalk the spur adds.
        let crosses = |a: [f64; 2], b: [f64; 2], p: [f64; 2], q: [f64; 2]| {
            let side = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            side(a, b, p) * side(a, b, q) < 0.0 && side(p, q, a) * side(p, q, b) < 0.0
        };
        for n in before.node_count()..w.node_count() {
            for way in w.ways(n) {
                let (a, b) = (w.node(n), w.node(way.to));
                assert!(!w.walls().iter().any(|&(p, q)| crosses(a, b, p, q)), "sidewalk {a:?} to {b:?} crosses a wall");
            }
        }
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
        for (col, r) in c.cells() {
            writeln!(s, "kerbs {col} {r} {:?} {:?}", c.cut(col, r), c.kerbs(col, r)).unwrap();
        }
        s
    }

    /// The text of `free-city.toml`.
    fn free_text() -> String {
        std::fs::read_to_string(pack::repo_root().unwrap().join("free-city.toml")).unwrap()
    }

    /// The free city, as founded.
    fn free() -> StarterCity {
        StarterCity::parse(&free_text()).unwrap()
    }

    /// The free city with `from` in its map replaced by `to`, as parse reads it.
    fn free_with(from: &str, to: &str) -> Result<StarterCity, String> {
        let text = free_text();
        assert!(text.contains(from), "{from:?} is in the map");
        StarterCity::parse(&text.replacen(from, to, 1))
    }

    #[test]
    fn the_free_map_founds_a_city_of_four_blocks_between_seven_streets() {
        let c = free();
        assert!(c.free() && c.grid.is_unfounded() && c.lattice().0.is_empty() && c.ring().is_empty());
        assert_eq!(c.size(), [900.0, 700.0]);
        assert_eq!(c.cells(), vec![(1, 0), (2, 0), (3, 0), (4, 0)]);
        let plan = c.plan();
        assert_eq!(plan.blocks.len(), 4);
        // Every founded junction is declared, before any a built street makes, and runs
        // signals; every street's end on the edge is a gate, one each for a street from the
        // edge to a street, two for one from edge to edge, none for one between streets.
        assert_eq!(plan.net.declared, plan.net.junctions.len());
        for (j, junction) in plan.net.junctions.iter().enumerate() {
            assert_eq!(plan.signalled[j], junction.legs.len() >= 2, "junction {j} at {:?}", junction.at);
        }
        let gates = c.gates();
        assert_eq!(gates.len(), 11);
        let map = c.map.as_ref().unwrap();
        let sides = |name: &str| -> Vec<Side> {
            let n = map.streets.iter().position(|s| s.name == name).unwrap() + 1;
            gates.iter().filter(|g| g.street == n).map(|g| g.side).collect()
        };
        assert_eq!(sides("Harbour Road"), vec![Side::West, Side::East]);
        assert_eq!(sides("Ferry Lane"), vec![Side::South, Side::North]);
        assert_eq!(sides("Market Street"), vec![Side::West]);
        assert_eq!(sides("Cross Lane"), Vec::<Side>::new());
        // Every site lies behind one gate, the one its street and side name.
        let behind: usize = gates.iter().map(|g| c.sites_at(g).count()).sum();
        assert_eq!(behind, c.demand.sites.len());
        let market = gates.iter().find(|g| g.side == Side::West && g.street == 6).unwrap();
        assert_eq!(c.sites_at(market).map(|s| s.land_use.as_str()).collect::<Vec<_>>(), vec!["210"]);
        // Each block is one face, whole, with its kerbs round it, and the block named by a
        // point holds the uses placed there; two uses at one point share a block.
        for &(col, r) in &c.cells() {
            assert_eq!(c.cut(col, r), None);
            assert!(!c.kerbs(col, r).is_empty());
            assert!(plan.blocks[col - 1].contains(c.footprint(col, r, Part::Whole)[0]) || !c.footprint(col, r, Part::Whole).is_empty());
        }
        let offices: Vec<usize> = c.demand.blocks.iter().filter(|b| b.at == Some([520.0, 330.0])).map(|b| b.column).collect();
        assert_eq!(offices.len(), 2);
        assert_eq!(offices[0], offices[1]);
        assert!(plan.blocks[offices[0] - 1].contains([520.0, 330.0]));
        assert!(c.block_distance((1, 0), (1, 0)) == 0.0 && c.block_distance((1, 0), (4, 0)) > 100.0);
        // The walkway reaches the edge beside every gate, on either side of the street.
        let (w, crossings) = c.walkway();
        assert_eq!(w.ends().len(), 2 * gates.len());
        assert!(!crossings.is_empty());
        assert_eq!(c.founded_stretches().len(), 7);
    }

    /// The free map lays out as it did when it was founded: its digest was recorded at the
    /// commit that introduced the map, as [`the_grid_maps_lay_out_as_they_did`] records the
    /// grids'. Its streets run at angles, so its lengths come from `hypot`, whose last digit is
    /// the platform's own: the digest is over the text [`rounded`], and is one on macOS and on
    /// Linux. A failure writes what it laid out, rounded, to `target/laid-out-free.txt`.
    #[test]
    fn the_free_map_lays_out_as_it_did() {
        let text = rounded(&laid_out(&free()));
        let (got, want) = (digest(&text), 0xbd54e64472950380u64);
        if got != want {
            let _ = std::fs::write(pack::repo_root().unwrap().join("target/laid-out-free.txt"), &text);
        }
        assert_eq!(got, want, "free: {got:#x}, recorded {want:#x}");
    }

    #[test]
    fn a_free_city_saves_and_loads_as_it_stands() {
        let c = free();
        let saved = c.map().unwrap();
        let again = StarterCity::parse(&saved).unwrap();
        assert_eq!(again.map, c.map);
        assert_eq!(
            again.demand.blocks.iter().map(|b| b.column).collect::<Vec<_>>(),
            c.demand.blocks.iter().map(|b| b.column).collect::<Vec<_>>()
        );
        assert_eq!(laid_out(&again), laid_out(&c));
        assert!(!saved.contains("[grid]"), "a free city saves no grid");
    }

    #[test]
    fn a_free_map_s_sites_name_a_street_that_meets_the_edge_and_the_side_where_it_does_twice() {
        let site = "street = \"Harbour Road\"\nside = \"west\"";
        let err = |from: &str, to: &str| free_with(from, to).unwrap_err();
        assert!(err(site, "street = \"Harbour Road\"").contains("names the side"));
        assert!(err(site, "street = \"Harbour Road\"\nside = \"north\"").contains("does not meet the North side"));
        assert!(err(site, "street = \"Cross Lane\"").contains("does not meet the edge"));
        assert!(err(site, "street = \"Harbor Road\"").contains("no street named"));
        // A street may end within a block, as a cul-de-sac: Cross Lane stopped short of Hill
        // Street leaves one block between Ferry Lane and the Quay, with its head within it.
        let short = free_with("[640.0, 514.0]]", "[640.0, 400.0]]").unwrap();
        assert_eq!(short.cells(), vec![(1, 0), (2, 0), (3, 0)]);
        assert_eq!(short.gates().len(), 11);
        let net = &short.plan().net;
        let head = net.junctions.iter().find(|j| j.at == [640.0, 400.0]).unwrap();
        assert_eq!(head.legs.len(), 1);
        assert_eq!(net.faces.iter().filter(|f| f.kerbs.contains(&head.legs[0].out)).count(), 1);
        let (w, _) = short.walkway();
        assert_eq!(w.ends().len(), 22);
        assert!(err(site, "street = 1\nside = \"west\"").contains("by name, not 1"));
        // A street from the edge to another takes a site with its one side, or none.
        assert!(free_with("street = \"Market Street\"", "street = \"Market Street\"\nside = \"west\"").is_ok());
        assert!(err("street = \"Market Street\"", "street = \"Market Street\"\nside = \"east\"").contains("does not meet the East side"));
        // A block is named by a point inside one.
        assert!(err("at = [260.0, 240.0]", "column = 1\nrow = 1").contains("named by a point"));
        assert!(err("at = [260.0, 240.0]", "at = [50.0, 50.0]").contains("no block lies at"));
        // And a grid's sites and blocks keep their numbers.
        let grid = std::fs::read_to_string(pack::repo_root().unwrap().join("starter-city.toml")).unwrap();
        let grid_err = |from: &str, to: &str| StarterCity::parse(&grid.replacen(from, to, 1)).unwrap_err();
        assert!(grid_err("side = \"west\"\nstreet = 1", "side = \"west\"\nstreet = \"Harbour Road\"").contains("by number"));
        assert!(grid_err("side = \"west\"\nstreet = 1", "street = 1").contains("names the side"));
        assert!(grid_err("column = 1\nrow = 1", "at = [260.0, 240.0]").contains("named by its column and row"));
    }

    #[test]
    fn a_free_map_refuses_streets_that_found_no_city() {
        let err = |from: &str, to: &str| free_with(from, to).unwrap_err();
        // A street ends on the edge or on another street, never on nothing, along the edge or
        // through a corner, and the streets close off a block and join up.
        assert!(err("[640.0, 514.0]]", "[640.0, 100.0]]").contains("on no other street and not within a block"));
        assert!(err("[640.0, 514.0]]", "[640.0, 505.0]]").contains("too near the streets round its block for its turning head"));
        assert!(err("[[0.0, 150.0], [900.0, 195.0]]", "[[0.0, 150.0], [0.0, 195.0]]").contains("along the edge"));
        assert!(err("[[0.0, 150.0], [900.0, 195.0]]", "[[0.0, 0.0], [900.0, 195.0]]").contains("corner"));
        assert!(err("[[0.0, 150.0], [900.0, 195.0]]", "[[0.0, 150.0], [950.0, 195.0]]").contains("leaves the map"));
        assert!(err("[[0.0, 150.0], [900.0, 195.0]]", "[[0.0, 150.0], [450.0, 0.0], [900.0, 195.0]]").contains("between its ends"));
        assert!(err("name = \"Hill Street\"", "name = \"Harbour Road\"").contains("two streets are named"));
        // A founded street bends at a point between its ends, with a radius for each such point.
        let lane = "points = [[600.0, 180.0], [640.0, 514.0]]";
        let bent = "points = [[600.0, 180.0], [650.0, 350.0], [640.0, 514.0]]";
        assert!(err(lane, &format!("{bent}\nbends = [40.0, 40.0]")).contains("has 1 bends, not 2"));
        assert!(err(lane, &format!("{bent}\nbends = [-40.0]")).contains("more than 0 m"));
        let bends = free_with(lane, &format!("{bent}\nbends = [40.0]")).unwrap().bends();
        let bend = bends.iter().flatten().collect::<Vec<_>>();
        assert_eq!(bend.len(), 1);
        assert!((bend[0].radius, bend[0].deflection.to_degrees().round()) == (Some(40.0), 20.0), "{bend:?}");
        assert_eq!(free_with(lane, bent).unwrap().bends().iter().flatten().map(|b| b.radius).collect::<Vec<_>>(), vec![None]);
        assert!(err("size = [900.0, 700.0]", "size = [900.0, 0.0]").contains("size must be positive"));
        assert!(err("sidewalk = 3.0", "sidewalk = 60.0").contains("leaves no room for buildings"));
        // A city on a map has no lattice, so nothing is built or controlled by lattice points.
        assert!(err("[signals]", "[[built]]\na = [0, 0]\nb = [0, 1]\n\n[signals]").contains("no lattice"));
        assert!(err(
            "[map]",
            "[grid]\ncolumns = 4\nrows = 4\nblock = 120.0\nedge = 200.0\nlanes = 2\nlane_width = 3.6\nsidewalk = 3.0\n\n[map]"
        )
        .contains("not both"));
    }

    /// `text` with every decimal in it rounded to six places, a micrometre where it is a length.
    fn rounded(text: &str) -> String {
        use std::fmt::Write;
        let numeric = |c: char| c.is_ascii_digit() || matches!(c, '.' | 'e' | '-');
        let mut s = String::new();
        for piece in text.split_inclusive(|c| !numeric(c)) {
            let token = piece.trim_end_matches(|c| !numeric(c));
            match token.parse::<f64>() {
                // Adding zero makes a negative zero positive.
                Ok(x) if token.contains(['.', 'e']) => write!(s, "{:.6}", (x * 1e6).round() / 1e6 + 0.0).unwrap(),
                _ => s.push_str(token),
            }
            s.push_str(&piece[token.len()..]);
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
                0x466a9b9a933efc3f,
            ),
            (
                "starter-halves",
                {
                    let mut c = city();
                    c.open(&up);
                    c
                },
                0x225eeba40e66defb,
            ),
            (
                "starter-quarters",
                {
                    let mut c = city();
                    c.open(&up);
                    c.open(&across);
                    c
                },
                0xbadb364820db1e1f,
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
                0x6fd1b8474bd35c26,
            ),
            ("larger", larger(), 0xef245dda6c7ef7d4),
            (
                "larger-ring",
                {
                    let mut c = larger();
                    c.open(&ring(&c));
                    c
                },
                0x731827e3ac45d7df,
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
            let [w, s, e, n] = part.span().unwrap();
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
