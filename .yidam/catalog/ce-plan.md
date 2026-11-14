---
name: city-engine plan crate
description: The crate that holds the city's plan as geometry — streets laid between points, resolved to junctions, links, each street's pieces and the faces the streets enclose.
type: document
location:
  - kind: file
    value: crates/plan/src/lib.rs
---

Read at commit 8b55e6e2, where it was added, and again at fb89db7b, 659817c5, 0fd94202, 67d2fb09
and 4a93a12a with crates/game/src/city.rs. Its header says "A Layout is streets laid between points on a plane, m,
y up. Resolving it finds where they meet and gives a Network: the junctions, the links between
them, each street as the links it was cut into, and the faces the streets enclose, which a
city's blocks stand on. Nothing here knows a lane, a signal or a block; the city lays those on
what this reports." A street "is a polyline, every point of it a junction, two-way: each piece
of it between junctions is two links, one each way. Where a street crosses or ends on another,
both are cut there. A junction's legs are its links out, by bearing; a face is traced with the
street on its left and the face on its right, as a kerb is driven where traffic keeps right."
On numbering: "Links are numbered so that a street laid at the founding keeps its numbers when
later streets cut it: each of a founded street's windows between its points is one link each
way at the founding, and the piece of it that keeps that number is the first in the direction
driven, or at the street's end, where its gate is, the piece at the end. The other pieces are
numbered after every founded street's kept ones, and the streets laid later after those."
RESOLUTION is 1e-3 m: "Two points closer than this, m, are one. Positions are kept as given;
this only decides equality". A length is "exact along an axis, where a plan on a grid is
measured", else the hypotenuse. Resolving refuses a street lying along another with
"street j lies along street i". Its Cargo.toml lists no dependencies. Its five tests resolve a
3×3 grid to 21 junctions, 48 links and 4 faces of 10 000 m²; cut founded streets by a later one
leaving their numbers; keep the piece at a street's end; meet two streets at an angle in a
four-leg junction and a triangular face; and refuse a street along another.
At fb89db7b city.rs's layout() declares the grid's inner junctions row-major, then each row's
and each column's edge points, lays a founded street along each row and column from edge to
edge and the lattice's runs after them, and plan() reads the network it resolves to for the
junctions, their controls, the links and their lengths, the links the works meet, and which
links are founded. The test the_grid_maps_lay_out_as_they_did, from ad7220ac, keeps an FNV-1a
digest of the plan's graph, lines, gates, conflicts and yields, the walkway and crossings and
every block's cut and kerbs for eight maps: the starter city as founded, with the ring, with a
block in halves and in quarters, with works and with a signalled band, and the larger city as
founded and with the ring; the digests are those recorded before layout() existed. At 659817c5
plan() keeps the plan last laid with the grid, signals and streets built, working and controlled
it was laid from, in an Arc<Mutex<_>> a copy of the city shares, and hands it back while they
stand. At 0fd94202 the test the_layout_s_faces_are_the_blocks_and_their_parts holds the network's
faces to the starter city's blocks: one face a block, each of the block's area, with the same
kerbs as kerbs_of gives it, whole, in quarters and in halves. kerbs_of and walkway still read
grid coordinates.
At 67d2fb09 Face::contains casts a ray over the polygon's edges, Face::centre is the shoelace
centroid, and Network::face_at is "the face `p` lies in, if any"; a test finds the two faces of
a 3×3 grid by points inside them and none beyond the last street or at a negative x. At
4a93a12a Plan keeps the Network it was laid from; cut() takes "the plan's faces whose centres
lie within the block, each named by the side of the block's middle its centre is on", one face
None, two West and East "if centres differ in x else South and North", four the quarters, and
panics on any other count; face() finds the face the middle of a part lies in, by its span;
footprint() is "the corners of the plan's face round it, clockwise, on the middle lines of the
streets round it"; kerbs_of() takes the face's kerbs, "cut them into sides at each bend,
starting after one, then take the sides anticlockwise from the lowest", a side being a run of
links with one direction. All 118 of the crate's tests pass unchanged, the digest test among
them. walkway() still reads the grid.

At dd30af66 outline() is "the polygon with every slit removed: a vertex whose two neighbours
are one point, the head of a street that ends within the face, goes with one of them, until
none is left", and Face::outline gives a face's; a test removes a spur's slit from a square and
leaves a polygon without one as it was.
