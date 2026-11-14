//! The city's plan as geometry.
//!
//! A [`Layout`] is streets laid between points on a plane, m, y up. Resolving it finds where
//! they meet and gives a [`Network`]: the junctions, the links between them, each street as the
//! links it was cut into, and the faces the streets enclose, which a city's blocks stand on.
//! Nothing here knows a lane, a signal or a block; the city lays those on what this reports.
//!
//! A street is a polyline, every point of it a junction, two-way: each piece of it between
//! junctions is two links, one each way. Where a street crosses or ends on another, both are
//! cut there. A junction's legs are its links out, by bearing; a face is traced with the
//! street on its left and the face on its right, as a kerb is driven where traffic keeps right.
//!
//! Links are numbered so that a street laid at the founding keeps its numbers when later streets
//! cut it: each of a founded street's windows between its points is one link each way at the
//! founding, and the piece of it that keeps that number is the first in the direction driven,
//! or at the street's end, where its gate is, the piece at the end. The other pieces are
//! numbered after every founded street's kept ones, and the streets laid later after those.

use std::collections::HashMap;

/// A position on the plan, m, y up.
pub type Point = [f64; 2];

/// Two points closer than this, m, are one. Positions are kept as given; this only decides
/// equality, so a point reached two ways compares equal.
pub const RESOLUTION: f64 = 1e-3;

fn key(p: Point) -> (i64, i64) {
    ((p[0] / RESOLUTION).round() as i64, (p[1] / RESOLUTION).round() as i64)
}

/// The distance from `a` to `b`: exact along an axis, where a plan on a grid is measured.
fn length(a: Point, b: Point) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    if dx == 0.0 {
        dy.abs()
    } else if dy == 0.0 {
        dx.abs()
    } else {
        dx.hypot(dy)
    }
}

/// Twice the signed area of the triangle `o`, `a`, `b`: positive when `b` is left of `o` to `a`.
fn cross(o: Point, a: Point, b: Point) -> f64 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

/// A street as laid: its points, each a junction, and whether it was laid at the founding.
#[derive(Debug, Clone, PartialEq)]
pub struct Street {
    pub points: Vec<Point>,
    pub founded: bool,
}

/// Streets laid between points, before they are resolved into a network.
#[derive(Debug, Clone, Default)]
pub struct Layout {
    declared: Vec<Point>,
    streets: Vec<Street>,
}

/// A junction: where it is, and its legs, by bearing.
#[derive(Debug, Clone, PartialEq)]
pub struct Junction {
    pub at: Point,
    pub legs: Vec<Leg>,
}

/// A leg of a junction: the link out along it, the link in along it, and the bearing of the link
/// out, radians anticlockwise from east.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Leg {
    pub out: usize,
    pub into: usize,
    pub bearing: f64,
}

/// A directed link between two junctions, along `street`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    pub from: usize,
    pub to: usize,
    pub street: usize,
    pub length: f64,
}

/// A street resolved: its links in the order driven forward, from its first point to its last,
/// and back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Laid {
    pub forward: Vec<usize>,
    pub back: Vec<usize>,
}

/// A face the streets enclose: its corners, the junctions round it, clockwise, so the face is on
/// the right of each of its kerbs, which are the links round it in that order, and its area, m².
///
/// A street that ends inside the face, a cul-de-sac, is traced out and back, so the polygon
/// carries its points twice as a slit from the face's boundary to the street's head, and both
/// of its links are the face's kerbs; the area is unchanged, the slit enclosing none, and
/// [`outline`](Self::outline) is the boundary alone.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub polygon: Vec<Point>,
    pub kerbs: Vec<usize>,
    pub area: f64,
}

/// `polygon` with its slits removed: a vertex whose neighbours are one point is a slit's head,
/// and goes with one of them, until none is left. A polygon with no slit is returned as it is.
pub fn outline(polygon: &[Point]) -> Vec<Point> {
    let mut p = polygon.to_vec();
    loop {
        let n = p.len();
        let Some(i) = (n >= 3).then(|| (0..n).find(|&i| key(p[(i + n - 1) % n]) == key(p[(i + 1) % n]))).flatten() else {
            return p;
        };
        let j = (i + 1) % n;
        p.remove(i.max(j));
        p.remove(i.min(j));
    }
}

impl Face {
    /// The face's boundary: its polygon with every cul-de-sac's slit removed ([`outline`]).
    pub fn outline(&self) -> Vec<Point> {
        outline(&self.polygon)
    }

    /// Whether `p` lies inside the face: a ray from it eastward crosses the face's edges an odd
    /// number of times. A point on an edge is on neither side for certain.
    pub fn contains(&self, p: Point) -> bool {
        let mut inside = false;
        for (a, b) in self.polygon.iter().zip(self.polygon.iter().cycle().skip(1)) {
            if (a[1] > p[1]) != (b[1] > p[1]) {
                let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                if p[0] < x {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// The face's centroid.
    pub fn centre(&self) -> Point {
        let mut c = [0.0, 0.0];
        for (a, b) in self.polygon.iter().zip(self.polygon.iter().cycle().skip(1)) {
            let cross = a[0] * b[1] - b[0] * a[1];
            c[0] += (a[0] + b[0]) * cross;
            c[1] += (a[1] + b[1]) * cross;
        }
        // The polygon runs clockwise, so its signed area is the negative of `area`.
        c.map(|x| x / (-6.0 * self.area))
    }
}

/// A layout resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct Network {
    /// The junctions: those declared first, in the order declared, then those the streets make,
    /// west to east and south to north.
    pub junctions: Vec<Junction>,
    /// How many of the junctions were declared.
    pub declared: usize,
    pub links: Vec<Link>,
    /// Links numbered below this are a founded street's.
    pub founded: usize,
    pub streets: Vec<Laid>,
    pub faces: Vec<Face>,
    twins: Vec<usize>,
    by_key: HashMap<(i64, i64), usize>,
}

/// A piece of a street's window between two of the junctions on it.
struct Piece {
    from: usize,
    to: usize,
    length: f64,
}

impl Layout {
    pub fn new() -> Self {
        Self::default()
    }

    /// Declares a junction at `at`, numbered in the order declared, before any a street makes.
    pub fn declare(&mut self, at: Point) -> usize {
        self.declared.push(at);
        self.declared.len() - 1
    }

    /// Lays a street along `points`, in the order laid.
    pub fn street(&mut self, points: Vec<Point>, founded: bool) -> usize {
        assert!(points.len() >= 2, "a street runs between at least two points");
        self.streets.push(Street { points, founded });
        self.streets.len() - 1
    }

    /// Resolves the layout, or says which street lies along another, which no plan may hold.
    pub fn resolve(&self) -> Result<Network, String> {
        // Every window of every street, and where along each the others cut it.
        let windows: Vec<(usize, usize, Point, Point)> = self
            .streets
            .iter()
            .enumerate()
            .flat_map(|(s, st)| st.points.windows(2).enumerate().map(move |(w, p)| (s, w, p[0], p[1])))
            .collect();
        let mut cuts: Vec<Vec<(f64, Point)>> = vec![Vec::new(); windows.len()];
        for (i, &(si, _, a, b)) in windows.iter().enumerate() {
            for (j, &(sj, _, c, d)) in windows.iter().enumerate().skip(i + 1) {
                if let Some((t, u)) = meet(a, b, c, d).map_err(|_| format!("street {sj} lies along street {si}"))? {
                    let tol = |p: Point, q: Point| RESOLUTION / length(p, q);
                    let (ta, tb) = (tol(a, b), tol(c, d));
                    // The point they meet at is an end of one where it is one, so its position
                    // is that end's, exactly.
                    let at = if t < ta {
                        a
                    } else if t > 1.0 - ta {
                        b
                    } else if u < tb {
                        c
                    } else if u > 1.0 - tb {
                        d
                    } else {
                        [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
                    };
                    if t > ta && t < 1.0 - ta {
                        cuts[i].push((t, at));
                    }
                    if u > tb && u < 1.0 - tb {
                        cuts[j].push((u, at));
                    }
                }
            }
        }

        // The junctions: those declared, then every point a street has or is cut at, by position.
        let mut by_key: HashMap<(i64, i64), usize> = HashMap::new();
        let mut at: Vec<Point> = Vec::new();
        for &p in &self.declared {
            if by_key.insert(key(p), at.len()).is_some() {
                return Err(format!("two junctions are declared at {p:?}"));
            }
            at.push(p);
        }
        let declared = at.len();
        let mut made: Vec<Point> = self.streets.iter().flat_map(|s| s.points.iter().copied()).collect();
        made.extend(cuts.iter().flatten().map(|c| c.1));
        made.sort_by_key(|&p| key(p));
        made.dedup_by_key(|&mut p| key(p));
        for p in made {
            if let std::collections::hash_map::Entry::Vacant(e) = by_key.entry(key(p)) {
                e.insert(at.len());
                at.push(p);
            }
        }
        let junction = |p: Point| by_key[&key(p)];

        // Each street's windows, each the pieces the cuts leave, in the order driven forward.
        let mut pieces: Vec<Piece> = Vec::new();
        let mut laid: Vec<Vec<Vec<usize>>> = vec![Vec::new(); self.streets.len()];
        for (i, &(s, _, a, b)) in windows.iter().enumerate() {
            let mut on = std::mem::take(&mut cuts[i]);
            on.sort_by(|x, y| x.0.total_cmp(&y.0));
            on.dedup_by_key(|c| key(c.1));
            let path: Vec<Point> = std::iter::once(a).chain(on.into_iter().map(|c| c.1)).chain([b]).collect();
            let window = path.windows(2).map(|p| {
                pieces.push(Piece { from: junction(p[0]), to: junction(p[1]), length: length(p[0], p[1]) });
                pieces.len() - 1
            });
            laid[s].push(window.collect());
        }

        // Link numbers: founded streets' kept pieces, then their other pieces, then the rest,
        // each street forward then back.
        let mut forward = vec![usize::MAX; pieces.len()];
        let mut back = vec![usize::MAX; pieces.len()];
        let mut links: Vec<Link> = Vec::new();
        let number = |links: &mut Vec<Link>, ids: &mut Vec<usize>, piece: usize, s: usize, ahead: bool| {
            let p = &pieces[piece];
            let (from, to) = if ahead { (p.from, p.to) } else { (p.to, p.from) };
            ids[piece] = links.len();
            links.push(Link { from, to, street: s, length: p.length });
        };
        let kept = |w: usize, windows: usize, pieces: &[usize], ahead: bool| -> usize {
            // The last window driven keeps the piece at its end; any other, its first.
            match (ahead, w + 1 == windows, w == 0) {
                (true, true, _) => pieces[pieces.len() - 1],
                (true, false, _) => pieces[0],
                (false, _, true) => pieces[0],
                (false, _, false) => pieces[pieces.len() - 1],
            }
        };
        let founded_streets: Vec<usize> = (0..self.streets.len()).filter(|&s| self.streets[s].founded).collect();
        let later: Vec<usize> = (0..self.streets.len()).filter(|&s| !self.streets[s].founded).collect();
        for &s in &founded_streets {
            let n = laid[s].len();
            for (w, ps) in laid[s].iter().enumerate() {
                number(&mut links, &mut forward, kept(w, n, ps, true), s, true);
            }
            for (w, ps) in laid[s].iter().enumerate().rev() {
                number(&mut links, &mut back, kept(w, n, ps, false), s, false);
            }
        }
        for &s in &founded_streets {
            let ahead: Vec<usize> = laid[s].iter().flatten().copied().filter(|&p| forward[p] == usize::MAX).collect();
            for p in ahead {
                number(&mut links, &mut forward, p, s, true);
            }
            let behind: Vec<usize> =
                laid[s].iter().rev().flat_map(|ps| ps.iter().rev()).copied().filter(|&p| back[p] == usize::MAX).collect();
            for p in behind {
                number(&mut links, &mut back, p, s, false);
            }
        }
        let founded = links.len();
        for &s in &later {
            for ps in &laid[s] {
                for &p in ps {
                    number(&mut links, &mut forward, p, s, true);
                }
            }
            for ps in laid[s].iter().rev() {
                for &p in ps.iter().rev() {
                    number(&mut links, &mut back, p, s, false);
                }
            }
        }
        let streets: Vec<Laid> = laid
            .iter()
            .map(|ws| Laid {
                forward: ws.iter().flatten().map(|&p| forward[p]).collect(),
                back: ws.iter().rev().flat_map(|ps| ps.iter().rev()).map(|&p| back[p]).collect(),
            })
            .collect();
        let mut twin = vec![0; links.len()];
        for p in 0..pieces.len() {
            twin[forward[p]] = back[p];
            twin[back[p]] = forward[p];
        }

        // Each junction's legs, by bearing.
        let mut legs: Vec<Vec<Leg>> = vec![Vec::new(); at.len()];
        for (l, link) in links.iter().enumerate() {
            let (a, b) = (at[link.from], at[link.to]);
            legs[link.from].push(Leg { out: l, into: twin[l], bearing: (b[1] - a[1]).atan2(b[0] - a[0]) });
        }
        for legs in &mut legs {
            legs.sort_by(|p, q| p.bearing.total_cmp(&q.bearing));
        }
        let junctions: Vec<Junction> = at.iter().zip(legs).map(|(&at, legs)| Junction { at, legs }).collect();

        // The faces: from each link, round with the face on the right, turning as far right as
        // the junction allows, until back where it started. The face traced anticlockwise is
        // the outside.
        let mut faces = Vec::new();
        let mut traced = vec![false; links.len()];
        for start in 0..links.len() {
            if traced[start] {
                continue;
            }
            let (mut polygon, mut kerbs) = (Vec::new(), Vec::new());
            let mut l = start;
            loop {
                traced[l] = true;
                kerbs.push(l);
                polygon.push(at[links[l].from]);
                let legs = &junctions[links[l].to].legs;
                let came = legs.iter().position(|leg| leg.out == twin[l]).expect("a link in is a leg's link out");
                l = legs[(came + 1) % legs.len()].out;
                if l == start {
                    break;
                }
            }
            let twice: f64 = polygon.iter().zip(polygon.iter().cycle().skip(1)).map(|(p, q)| p[0] * q[1] - q[0] * p[1]).sum();
            if twice < -RESOLUTION * RESOLUTION {
                faces.push(Face { polygon, kerbs, area: -twice / 2.0 });
            }
        }

        Ok(Network { junctions, declared, links, founded, streets, faces, twins: twin, by_key })
    }
}

/// Where the segment `a`–`b` meets `c`–`d`, as how far along each, 0 to 1, if they meet at one
/// point; none if they do not meet, and an error if they lie along one another.
fn meet(a: Point, b: Point, c: Point, d: Point) -> Result<Option<(f64, f64)>, ()> {
    let r = [b[0] - a[0], b[1] - a[1]];
    let s = [d[0] - c[0], d[1] - c[1]];
    let (lr, ls) = (length(a, b), length(c, d));
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() <= 1e-9 * lr * ls {
        // Parallel: along one another if `c` is on `a`–`b`'s line and the two overlap.
        let off = cross(a, b, c).abs() / lr;
        if off < RESOLUTION {
            let along = |p: Point| ((p[0] - a[0]) * r[0] + (p[1] - a[1]) * r[1]) / (lr * lr);
            let (tc, td) = (along(c), along(d));
            let (lo, hi) = (tc.min(td).max(0.0), tc.max(td).min(1.0));
            if (hi - lo) * lr > RESOLUTION {
                return Err(());
            }
        }
        return Ok(None);
    }
    let ca = [c[0] - a[0], c[1] - a[1]];
    let t = (ca[0] * s[1] - ca[1] * s[0]) / den;
    let u = (ca[0] * r[1] - ca[1] * r[0]) / den;
    let (ta, tb) = (RESOLUTION / lr, RESOLUTION / ls);
    Ok(((-ta..=1.0 + ta).contains(&t) && (-tb..=1.0 + tb).contains(&u)).then_some((t, u)))
}

impl Network {
    /// The face `p` lies inside, if one; see [`Face::contains`].
    pub fn face_at(&self, p: Point) -> Option<usize> {
        self.faces.iter().position(|f| f.contains(p))
    }

    /// The junction at `p`, if one is.
    pub fn junction_at(&self, p: Point) -> Option<usize> {
        self.by_key.get(&key(p)).copied()
    }

    /// How far along `link` the point `p` lies, m from its start, if it lies on it strictly
    /// between its ends.
    pub fn along(&self, link: usize, p: Point) -> Option<f64> {
        let l = &self.links[link];
        let (a, b) = (self.junctions[l.from].at, self.junctions[l.to].at);
        let off = cross(a, b, p).abs() / l.length;
        let d = ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / l.length;
        (off < RESOLUTION && d > RESOLUTION && d < l.length - RESOLUTION).then_some(d)
    }

    /// The other direction of `link`.
    pub fn twin(&self, link: usize) -> usize {
        let l = &self.links[link];
        self.junctions[l.to]
            .legs
            .iter()
            .find(|leg| leg.out == l.from || self.links[leg.out].to == l.from)
            .map(|leg| leg.out)
            .expect("every link has a twin")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid of `n` by `n` streets `d` apart, each from `e` before its first junction to `e`
    /// past its last, rows then columns, its junctions declared row by row then edge by edge.
    fn grid(n: usize, d: f64, e: f64) -> Layout {
        let mut lay = Layout::new();
        let far = 2.0 * e + (n - 1) as f64 * d;
        for r in 0..n {
            for c in 0..n {
                lay.declare([e + c as f64 * d, e + r as f64 * d]);
            }
        }
        let mut rows = Vec::new();
        for r in 0..n {
            let y = e + r as f64 * d;
            lay.declare([0.0, y]);
            lay.declare([far, y]);
            rows.push(std::iter::once([0.0, y]).chain((0..n).map(|c| [e + c as f64 * d, y])).chain([[far, y]]).collect::<Vec<_>>());
        }
        let mut columns = Vec::new();
        for c in 0..n {
            let x = e + c as f64 * d;
            lay.declare([x, 0.0]);
            lay.declare([x, far]);
            columns.push(std::iter::once([x, 0.0]).chain((0..n).map(|r| [x, e + r as f64 * d])).chain([[x, far]]).collect::<Vec<_>>());
        }
        for points in rows.into_iter().chain(columns) {
            lay.street(points, true);
        }
        lay
    }

    #[test]
    fn a_grid_resolves_to_its_junctions_links_and_blocks() {
        let net = grid(3, 100.0, 50.0).resolve().unwrap();
        assert_eq!((net.junctions.len(), net.declared), (9 + 12, 21));
        // Each street is 4 windows, each a link each way.
        assert_eq!((net.links.len(), net.founded), (6 * 8, 6 * 8));
        assert_eq!(net.streets[0].forward, vec![0, 1, 2, 3]);
        assert_eq!(net.streets[0].back, vec![4, 5, 6, 7]);
        assert_eq!(net.junctions[4].legs.len(), 4);
        assert_eq!(net.junctions[9].legs.len(), 1);
        let bearings: Vec<f64> = net.junctions[4].legs.iter().map(|l| l.bearing).collect();
        assert!(bearings.windows(2).all(|w| w[0] < w[1]));
        // Four blocks of 100 m square, each with four kerbs, and nothing else enclosed.
        assert_eq!(net.faces.len(), 4);
        for f in &net.faces {
            assert!((f.area - 10_000.0).abs() < 1e-6, "{f:?}");
            assert_eq!(f.kerbs.len(), 4);
            for &k in &f.kerbs {
                let l = &net.links[k];
                let (a, b) = (net.junctions[l.from].at, net.junctions[l.to].at);
                let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                let centre = [f.polygon.iter().map(|p| p[0]).sum::<f64>() / 4.0, f.polygon.iter().map(|p| p[1]).sum::<f64>() / 4.0];
                assert!(cross(a, b, centre) < 0.0, "the face is on the kerb's right, {middle:?}");
            }
        }
    }

    #[test]
    fn a_street_laid_later_cuts_the_founded_ones_and_leaves_their_numbers() {
        let before = grid(3, 100.0, 50.0).resolve().unwrap();
        let mut lay = grid(3, 100.0, 50.0);
        // Up the middle of the south-west block, from the first row's street to the second's.
        lay.street(vec![[100.0, 50.0], [100.0, 150.0]], false);
        let net = lay.resolve().unwrap();
        assert_eq!(net.junctions.len(), before.junctions.len() + 2);
        assert_eq!(net.junction_at([100.0, 50.0]), Some(21));
        assert_eq!(net.junction_at([100.0, 150.0]), Some(22));
        // The first row's second window is cut in two, its first piece keeping the number each
        // way; the two new pieces come after every founded link, then the new street's.
        for l in 0..before.links.len() {
            let (p, q) = (&before.links[l], &net.links[l]);
            assert_eq!((p.from, p.street), (q.from, q.street), "link {l}");
        }
        assert_eq!((net.links.len(), net.founded), (before.links.len() + 6, before.links.len() + 4));
        assert_eq!(net.streets[0].forward, vec![0, 1, 48, 2, 3]);
        assert_eq!(net.streets[0].back, vec![4, 5, 6, 49, 7]);
        assert_eq!(net.links[48], Link { from: 21, to: 1, street: 0, length: 50.0 });
        assert_eq!(net.streets[6].forward, vec![52]);
        // A point on a link strictly between its ends is along it; one at an end is not.
        assert_eq!(before.along(1, [100.0, 50.0]), Some(50.0));
        assert_eq!(net.along(1, [75.0, 50.0]), Some(25.0));
        assert_eq!(net.along(1, [100.0, 50.0]), None);
        assert_eq!(net.along(0, [100.0, 50.0]), None);
        // The block is two halves.
        assert_eq!(net.faces.len(), 5);
        let halves: Vec<&Face> = net.faces.iter().filter(|f| (f.area - 5_000.0).abs() < 1e-6).collect();
        assert_eq!(halves.len(), 2);
    }

    #[test]
    fn a_street_at_its_end_keeps_the_piece_at_the_end() {
        let mut lay = grid(2, 100.0, 50.0);
        // Across the band at the west edge, cutting the first row's first window.
        lay.street(vec![[25.0, 0.0], [25.0, 150.0]], false);
        let net = lay.resolve().unwrap();
        // Forward, the first window is not the last, so its first piece, from the edge, keeps 0;
        // back, that window is the last driven, and the piece at the end, at the edge, keeps 5.
        assert_eq!(net.links[0].from, net.junction_at([0.0, 50.0]).unwrap());
        assert_eq!(net.links[5].to, net.junction_at([0.0, 50.0]).unwrap());
    }

    #[test]
    fn streets_at_an_angle_meet_where_they_cross() {
        let mut lay = Layout::new();
        lay.street(vec![[0.0, 0.0], [100.0, 100.0]], true);
        lay.street(vec![[0.0, 100.0], [100.0, 0.0]], true);
        lay.street(vec![[0.0, 0.0], [100.0, 0.0]], true);
        let net = lay.resolve().unwrap();
        let x = net.junction_at([50.0, 50.0]).unwrap();
        assert_eq!(net.junctions[x].legs.len(), 4);
        assert_eq!(net.junctions.len(), 5);
        assert!((net.links[0].length - 50.0 * 2f64.sqrt()).abs() < 1e-9);
        // The triangle below the crossing is the one face.
        assert_eq!(net.faces.len(), 1);
        assert!((net.faces[0].area - 2_500.0).abs() < 1e-9);
        assert_eq!(net.faces[0].kerbs.len(), 3);
    }

    #[test]
    fn a_point_is_in_one_face_or_none() {
        let net = grid(3, 100.0, 50.0).resolve().unwrap();
        let at = net.face_at([80.0, 120.0]).unwrap();
        assert_eq!(net.faces[at].centre(), [100.0, 100.0]);
        assert_eq!(net.face_at([210.0, 190.0]).map(|f| net.faces[f].centre()), Some([200.0, 200.0]));
        assert_eq!(net.face_at([300.0, 100.0]), None, "beyond the last street");
        assert_eq!(net.face_at([-1.0, 100.0]), None);
        assert_eq!(net.faces.iter().filter(|f| f.contains([120.0, 180.0])).count(), 1);
    }

    #[test]
    fn a_street_ending_inside_a_block_slits_its_face_and_the_outline_closes_it_again() {
        let mut lay = grid(3, 100.0, 50.0);
        // From the south street of the middle block up to a bend, then on to a head inside it.
        lay.street(vec![[190.0, 150.0], [190.0, 200.0], [210.0, 220.0]], false);
        let net = lay.resolve().unwrap();
        let head = net.junction_at([210.0, 220.0]).unwrap();
        assert_eq!(net.junctions[head].legs.len(), 1);
        assert_eq!(net.junctions[net.junction_at([190.0, 150.0]).unwrap()].legs.len(), 3);
        // The block is one face still, of the same area, with the spur's four links among its
        // kerbs and its points out and back in its polygon.
        let f = net.face_at([160.0, 160.0]).unwrap();
        let face = &net.faces[f];
        assert!((face.area - 10_000.0).abs() < 1e-9);
        assert_eq!(face.kerbs.len(), 9);
        assert_eq!(face.polygon.len(), 9);
        assert_eq!(face.polygon.iter().filter(|&&p| p == [190.0, 200.0]).count(), 2);
        assert_eq!(face.outline(), vec![[250.0, 150.0], [190.0, 150.0], [150.0, 150.0], [150.0, 250.0], [250.0, 250.0]]);
        assert_eq!(net.faces.iter().filter(|f| f.polygon.len() != f.outline().len()).count(), 1);
        // The head lies in the face, which is the one at its centre still.
        assert_eq!(net.face_at([210.0, 220.0]), Some(f));
        assert_eq!(face.centre(), [200.0, 200.0]);
        assert_eq!(outline(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]), vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]);
    }

    #[test]
    fn a_street_along_another_is_refused() {
        let mut lay = Layout::new();
        lay.street(vec![[0.0, 0.0], [100.0, 0.0]], true);
        lay.street(vec![[50.0, 0.0], [150.0, 0.0]], false);
        assert_eq!(lay.resolve().unwrap_err(), "street 1 lies along street 0");
        let mut lay = Layout::new();
        lay.street(vec![[0.0, 0.0], [100.0, 0.0]], true);
        lay.street(vec![[100.0, 0.0], [200.0, 0.0]], false);
        assert!(lay.resolve().is_ok(), "end to end is not along");
    }
}
