# Proposal: free geometries

**Status:** proposed 2026-11-12. Phase 1, `plan-geometry`, was built on 2026-11-13: the
`plan` crate, the grid compiled into it, `plan()` laid on what it reports, and the plan cached
by the state it was laid from. The run differed from this text in two ways: `walkway()` and
`kerbs_of()` still read grid coordinates, since both are about blocks and move with them in
phase 2, where a test already holds the layout's faces to the blocks and their parts; and
`gates()` needed no change, since the gates are the plan's. Phase 2, `block-faces`, was built
the same day: `cut()`, `kerbs_of()` and a new `footprint()` read the plan's faces, and the viewer
shades a block from its footprint. It differed from this text more than phase 1 did:
`(column, row, Part)` stays as the block's label everywhere, in `game`, the cordon, saves and
probes, and the face is found from the point at the part's middle, since replacing the label
would have touched some 160 probe files for no change in any number; the block id and polygon
in saves move to phase 5, where maps are written as streets and blocks; and `walkway()` still
reads the grid, since it covers the founded streets only. Phase 3, `free-build`, was built the
same day: `Game::build_street` builds a street by its points, ending on streets, refused where it
ends on nothing or would make junctions nearer than the least spacing, 40 m, a labelled gameplay
default with a draft question to traffic-design; a cut block's uses are shared by each part's
area, a part the lattice cannot name labelled by its centre; saves gain `[[street]]`; and the
viewer's `X` switches build mode to points. It differed from this text in four ways: streets
are axis-aligned only, snapped across or up, since turn classes by angle are phase 4's, so no
least meeting angle was needed; the lattice stays as the default build mode rather than a
snapping guide, points mode behind `X`, so every lattice test and probe stands; the walk between
blocks still reads the grid, since it covers the founded streets only; and "crossing a block
part way" stopped being a rule as written, a street from street to street cutting every face it
passes through. Phase 4, `free-junctions`, was built the same day: a junction's legs are sorted
by bearing and each turn classed by the angle between legs, through less than 45° from straight
on, else left or right; signals group the legs on two axes, the founded street's first, and
refuse a junction whose legs do not pair up or with more than four; a give-way junction ranks
its lanes by class and each yields to every higher-ranked lane it conflicts with; conflict
points and yields come from the classes, so the plan half of the grid's digests stands; and the walkway lays
kerbs, corners, feet and crossings by leg from the plan, square to each leg, so a skewed
crossing shows in the walk round the kerb and the setback along the leg rather than in a longer
crossing. It differed from this text in three ways: the least meeting angle deferred from
phase 3 is here, 45°, the turn classes' own bound, a labelled gameplay default with a draft
question to traffic-design; a street with a bend is legal geometry already, each bend a two-leg
junction, with speed on bends still phase 6's; and crossings are laid at signalled junctions
only, a give-way junction's sidewalk running on over the leg's mouth, since the pack's gap
models say a walker waits for a gap and the engine has no such model yet, a second draft
question. One thing moved that the plan did not: laying the walkway for built streets gives a
built street's signalled T's their crossings, whose walker flows reach the macro tier's
pedestrian turn adjustment, so the probes that build a street carry a few per cent fewer
vehicles a day on it than at main, with the lanes, signals, conflicts and yields byte for byte
the same. Phase 5, `free-founding`, was built the same day: a map may be founded on `[map]`,
its size and its streets' lanes, lane width and sidewalk, with a `[[map.street]]` each by name
and points, rather than on `[grid]`; a block on it is named by a point `at` inside it; a
founded street's gate is where it ends on the map's edge, and a site names its street by name
and, where the street meets the edge at both ends, the side; `free-city.toml` is the third map,
seven streets at odd angles closing off four blocks, and the viewer, the headless example and
the probes that take a map take it. It differed from this text in three ways: the streets are a
`[[map.street]]` under the map's table rather than a `[[street]]`, which a built street already
is; a block is named by a point only, its polygon being the plan's to find, since a polygon in
the map would be a second statement of what the streets say; and a city founded on a map has no
lattice, so nothing is built on one there, built streets being by points only and the controls
chosen by point. One thing moved that the plan did not: a founded junction on a map runs signals
unless the map's `[[junction]]` chooses give-way for it, and a map whose founded junction's legs
do not pair up on two axes is refused until it does, since the grid's rule that every founded
junction runs signals has no give-way to fall back on. The grid maps load unchanged, to the
digest. Phase 6, `bends`, was built the same day: a street by points, built or founded, bends
at a point between its ends where the plan makes a junction of two legs that turn, with a radius
from the street's `bends` or 30 m, a gameplay default; every piece ending at a bend has its
desired speed capped at the pack's fastest-path speed–radius relation at that radius, the
exponent exported and the coefficient quoted as a labelled gameplay default, on micro as a cap
under the limit and on meso as a curve from the capped set; the corpus's warning and TTI's
advice are quoted beside the probe's numbers. It differed from this text in two ways: a bend is
read from the plan rather than declared, so a lattice corner and two streets' ends meeting are
junctions and not bends, which keeps the grid digests and leaves the speed a car takes a turn
at open as before; and the arcs are checked to fit along the stretch between two bends only
where radii are given, since the default radius is a gameplay default and not geometry the
street claims. Phase 7, `design-measures`, was built the same day and departs from this text
in one way: no trial adjusts a trip. The pack exports one parameter of Clifton's Model I, the
standardized coefficient the table below calls exported and unused, and the corpus's own node
says it is not applied on its own; the four coefficients that are stay unexported, and the
model adjusts a p.m. peak rate at Portland convenience stores, restaurants and bars, none of
the game's uses at none of its hours, so an honest trial could not be built. The measure was,
intersections of three or more legs within Clifton's half mile of each block clipped to the
city, and the probe sets the engine's driving and walking against it beside Ewing and
Cervero's −0.12 and 0.39, read around the pack as labelled gameplay defaults, fitting nothing;
the question goes to land-use-activity. Nothing here is a claim; the corpus records what gets
built, phase by phase.
**Builds on:** [built-streets-lie-on-a-lattice](../../.yidam/corpus/design-decision/built-streets-lie-on-a-lattice.yml)
and [lane-graph-continuous-space](../../.yidam/corpus/design-decision/lane-graph-continuous-space.yml)
(decisions §3). It changes how the city is *laid out*, not how anything drives on it.

## What "free geometry" means here

- A street runs along any line between points the player places, later with bends.
- A junction has any number of legs at any angle.
- A block is a face the streets enclose, any polygon, with its own frontage on each street.
- A founding map is written as streets and blocks. The grid is one such map, compiled from
  `[grid]` as it is written today.

Out of scope: terrain and elevation, parcels inside a block (land and development's own future
work), curved lanes with their own lengths, and any tile grid for movement.

## Why

**Play.** The lattice allows a ring and mid-block cuts and nothing else. A bypass that skirts the
town, a diagonal, a T-shaped settlement, a street that stops at another, a town that was never a
grid: none can be founded or built. The build UX settled on 2026-11-09 (ghost, Enter, Escape,
cost and forecast, works, construction time, a lane taken from each street met) carries over
unchanged; only *where* a street may go changes.

**The corpora already hold claims the engine cannot reach.** Each of these has no engine
quantity to be set against today:

| Corpus claim | Where it is | What free geometry gives it |
|---|---|---|
| Clifton 2015 model I: ITE rates adjusted by standardized intersection density, β = −0.117 | land-use-activity's pack, `beta_std_intersection_density`, exported and unused | intersections per area is a number the player changes |
| Design (street connectivity) elasticity of VMT −0.12, of walking 0.39 | land-use-activity, Ewing and Cervero 2010 | a probe comparator, printed beside the engine's, fitted to nothing |
| Fastest-path speed–radius relation | traffic-design's pack, both exponents exported | a bend's speed |
| Corner radius, entry path radius, horizontal curve radius, intersection sight distance | traffic-design `design-parameter/` | spans to read before any geometry default is invented |
| HCM 2010 roundabout entry capacity | traffic-design, 2010 constants `[verified]`, current ones `[open]` | a roundabout is a ring of one-way links, only possible off the lattice |

## What binds the engine to the grid today

Everything below sim-core. sim-core itself reads lengths, lanes, connectors and a junction's
position for drawing, and is free already: `network`, `micro`, `meso`, `assign`, `lens`,
`emission`, `pavement`, `water`, `walkway` and `social_force` need no change. The conformance
harness builds its own networks and should not move either.

| Binding | What it assumes | Where |
|---|---|---|
| Block identity | a block is `(column, row)` plus a `Part` of a square | `city::Place::Block`, `Block`, `Part::span`; `BlockValue`, `BlockLden`, `BlockPm25`, `Deterrence.cells`, `block_cells`, the cordon's blocks in `game/src/lib.rs`; `[[demand.block]]` in saved maps; `viewer/src/price.rs` and `cordon.rs` draw rectangles from `grid.block` and `grid.edge` |
| Lattice points | a buildable place is `[usize; 2]` on the lattice | `city::Segment`, `built`, `works`, `controls`; `Game::build`, `demolish`, `set_control`, `laying`, `works()`; `viewer/src/streets.rs` `Target`; saved `built` and `[[control]]` |
| Axis-aligned plan | headings are sign steps; left is `[-y, x]`; a phase is east–west or north–south; `between` tests a point on an axis-aligned window; a pocket needs a leg to the left; a T's foot turns where it can; gates come from chain order | `city::heading`, `phase_of`, `Plan`, `plan()`, `give_way` |
| Kerbs | found by heading and one coordinate on a square part | `kerbs_of` |
| Cutting | halves and quarters only; the strip is `width / block`; a street across a block part way is refused; parts split a use evenly | `cut`, `part_way`, `strip`, `repart`, `open`, `take_down` |
| Walkway | four corners at `±o` from each junction, four crossings, walls from the spans of `xs` and `ys`, every crossing `street_width` long | `walkway()`; `WebsterPlan` and `MidblockWait` read `street_width` |
| Distances | the walk between blocks is Manhattan by cells times `block`; every façade is `facade_distances` from its street | `BlockTimes::times`, `block_lden` |
| Viewer | block rectangles; `lane_ends` already offsets by the perpendicular, so links at any angle draw | `main.rs`, `inspect.rs`, `price.rs`, `cordon.rs` |
| Tests | counts such as `4 * (columns + rows)` ends and 16 junctions | `game/src/lib.rs` tests, `viewer` tests |

One cost to clear first: `plan()` is rebuilt inside `walkway()`, `gates()` and every
`kerbs_of()` call, each a scan over every link. A free map has more links and more calls, so
the geometry layer must be built once and cached before anything else is added.

## The target model

A `plan` layer between the map and the lane graph. Recommended as a new crate, `crates/plan`,
with no sim-core dependency beyond the id types: `game/src/lib.rs` is past eight thousand lines
and `city.rs` is where the grid lives, so the geometry should not go into either.

**Points and streets.** A point is a pair of metres snapped to a millimetre, so equal points
compare equal. A street is a polyline of points with a lane count and whether it was founded.
Streets are split where they cross or touch; every point where two or more meet, and every
street end, is a junction. Links are the directed pieces between junctions, their length the
polyline's.

**Junctions.** Legs are sorted by bearing. A movement is classed by its signed turn angle:
ahead within a band about zero, left and right in bands either side, a U-turn beyond. The
bands are a layout rule of the engine, like the equal kerb split, and go in a design decision,
not in `gameplay-defaults.toml`: no corpus is being stood in for. Signals need two axes: legs
are paired with the leg nearest opposite them, and a junction whose legs make two pairs, or
one pair and a stub, runs the four-phase plan on them; any other junction gives way, and
asking it to run signals is refused with the reason. Give-way ranking and conflict points keep
their rules, read off the turn classes rather than the compass.

**Faces.** Half-edges traced by angle give the faces; the outer one is dropped. A face is a
block when a use stands on it. A block keeps a stable id from the map; a face a street cuts
off a block keeps the block's id with a part index, so prices stay with the block, as the
quarter-block decision chose. Kerbs are the half-edges round the face with it on their right,
each with its frontage length. The building line is the face inset by half the street's width
and the sidewalk, the kerb line by half the width; corners are mitred.

**Walkway.** One crossing per leg, across it a sidewalk's distance out from the junction,
corners on the bisectors between neighbouring legs, walls along the inset face edges, open
where a crossing meets them.

**Cutting.** A built street through a face takes a strip its width wide along its length as
the road, and the rest splits by polygon area. This is the lattice's `0.1765` generalised:
across a square block through its middle it gives the same share.

**Bends.** A bend is a junction of two legs with no control. That reuses the connectors,
the stop lines, the drawing and the noise line sources as they are, and lets each straight
piece carry its own desired speed, read from the pack's fastest-path relation at the bend's
radius. Curved lanes with inner and outer lengths are not built.

**Compatibility.** A `[grid]` map compiles to streets, rows then columns, each from edge to
edge, blocks named by column and row, and built lattice segments compile to streets along
lattice lines. The compile must give the *same lane graph*: `LaneGraph` derives `PartialEq`,
and the test is equality of graph, stop lines, conflicts and yields on the starter and larger
cities, as founded, with the ring, and with each cut-block case. Link ids must come out in
today's order, because a saved map's drive is keyed by `LinkId`; the rule that a cut founded
link's gate-side piece keeps the id is kept. After that, `mise run probe-compare main HEAD`
over every probe, and the conformance baseline untouched.

## Phases

Each is one `phase/` branch, settled and merged as the repository does now, with the corpus
nodes it owes. Order matters through the fourth; the last three are independent of one another.

| # | Phase | Play changes | Gate |
|---|---|---|---|
| 1 | `plan-geometry` | none | lane graphs equal on both maps; probe-compare clean |
| 2 | `block-faces` | none | block outputs equal on both maps by id; saves round-trip |
| 3 | `free-build` | streets placed anywhere | cut-block probes reproduce; new probes |
| 4 | `free-junctions` | junctions at any angle | diagonal and five-leg probes |
| 5 | `free-founding` | maps written as streets and blocks; a third map | the grid maps load unchanged |
| 6 | `bends` | streets with bends; speed on them | bend probe against the pack's relation |
| 7 | `design-measures` | intersection density adjusts trips, as a trial | Clifton and Ewing–Cervero probes |

**1. `plan-geometry`.** Build the `plan` crate: points, streets, splitting at crossings,
junctions with sorted legs, faces, link ordering. Compile `[grid]` plus the lattice's `built`,
`works` and `controls` into it. Make `plan()`, `walkway()`, `gates()` and `kerbs_of()` read the
cached layer. Nothing the player sees changes. Corpus: `establish` a component node for the
crate; `revise` the §3 decision to say the plan is a planar graph of streets; `establish` a
design decision that the grid is a map the plan is compiled from, not the model.

**2. `block-faces`.** Replace `(column, row, Part)` with a block id and a face polygon across
`game`, the viewer's shading and the cordon, and in saved maps, with column and row kept as
the label of a grid map's blocks. Kerbs and frontages come from the face. Keep the equal kerb
split and the Manhattan walk in this phase, so every number stays put; both are revisited in
phase 3 where the change can be measured. Corpus: `revise` the kerb-split decision to name
frontage as the alternative it does not yet take.

**3. `free-build`.** Build mode places points: click to add, snapping to a junction or a street
within reach, Enter builds the polyline, Escape lets go; the lattice stays as a snapping guide
the player can turn off. A street may end on another street; a loose end is still refused;
crossing a block "part way" stops being a rule, since any street from street to street cuts
the faces it passes through. Refusals for a junction closer than a least spacing and a meeting
angle under a least angle are gameplay defaults, labelled, after reading traffic-design's
corner radius and intersection sight distance for what they say and quoting them where they
speak. The walk between blocks becomes the way on foot between faces, measured against the
Manhattan walk on the starter city before it is made the default. Saves gain `[[street]]`
with points, and a lattice save loads by compiling as before. Corpus: `supersede` the lattice
decision; `establish` engine-choice nodes for each new default; a draft `[open]` question to
traffic-design if the corpus is silent on junction spacing.

**4. `free-junctions`.** Turn classes by angle, two-axis signal grouping with refusal, give-way
ranking by class, conflict points from the classes, crossings and corners at any angle,
façade distances per kerb. Probes: a diagonal across the starter city, a five-leg junction
giving way, a skewed crossing's crossing lengths. Corpus: `revise` the conflict-point and
give-way decisions.

**5. `free-founding`.** A map format of `[[street]]` and `[[block]]`, a block named by a point
inside it or its polygon, gates where a street ends on the map's declared edge, sites attached
by street name. A third map that is not a grid, checked in beside the other two, for the
examples and probes that take a map. Corpus: `revise` the larger-city decision's reasoning to
cover the third map.

**6. `bends`.** A vertex of a polyline street with a radius, read as a two-leg junction; each
piece's desired speed capped by the pack's fastest-path speed–radius relation, with the
corpus's own warning that it overpredicts on a curve drivers are slowing into recorded beside
it. Where the pack's relation is used for a corner turn, TTI's advice against it is quoted and
the choice labelled the engine's. Corpus: `establish` a design decision for bends as two-leg
junctions; `establish` the engine-choice for the radius where the map gives none.

**7. `design-measures`.** Intersections per area around each block feeds Clifton's model I
adjustment of ITE rates, a trial first and a default only on confirmation, as the repository
does with default changes. A probe sets the engine's VMT and walking against intersection
density beside Ewing and Cervero's −0.12 and 0.39, labelled the corpus's, fitting nothing.
Roundabouts come after this, as their own phase: the 2010 constants are verified and the
current ones open, so a roundabout control would be a gameplay default standing in for an
open claim, which is allowed and must be labelled.

## Decisions for a person

- **Kerb shares by frontage.** Phase 3 can weight a block's trip ends by frontage length
  rather than a quarter a kerb. It is a revision of a decided simplification and changes the
  starter city's numbers. Recommended, measured first, confirmed at the end of the run.
  *Measured* by `kerb-split-probe`, and offered as the off-by-default trial `kerb-split =
  "frontage"` in `gameplay-defaults.toml`, switched by `Game::set_kerb_split`: on the founded
  city the two splits coincide; with block (1, 1) cut north–south 305 vehicles a day move
  between links; on the free city 648 move, the day's vehicle-km rise 0.1% and the walk share
  falls from 0.0827 to 0.0822. *Confirmed* after the run, as the follow-up phase
  `kerb-frontage-default`: the game runs on frontage, and equal stays the value the binding
  takes for comparison.
- **Cul-de-sacs.** A street ending at nothing was refused through phase 4; allow it, with
  turning at its end, only if play asks for it. *Allowed* after the run, as the follow-up phase
  `cul-de-sacs`: a street may end within a block, its head a one-leg junction where vehicles
  turn back on the gameplay default `cul-de-sac-radius`, 6 m, capped at the relation's
  4.62 m/s, and walkers turn round on the sidewalk; both kerbs face the block, which stays
  whole, and the head counts no intersection. A street ending in the band, on nothing, or
  nearer than a street's width and two sidewalks to the streets round its block, is still
  refused. Measured by `cul-de-sac-probe`; the turn's room and time are a draft question for
  traffic-design.
- **Walk between blocks.** Switching from the Manhattan walk moves the land market. Recommended
  after measurement on both maps, not silently in phase 2.
- **A crate or a module.** Recommended a crate; a module in `city.rs` keeps the grid and the
  free form in one file and that file is already the hardest to change.

## Risks

- **Behaviour drift on the grid maps** is the main risk and the reason phases 1 and 2 change
  no number. Lane-graph equality and probe-compare are the gates, run before each merge.
- **Link id order** must match today's for saved drives to load; the compile's ordering is a
  test, not a hope.
- **Floating-point geometry.** Snapping to a millimetre and an orientation test with a
  tolerance cover the cases a player can make; a degenerate crossing is refused, never guessed.
- **Odd junctions.** A five-leg or acute junction gets no signals, and Webster's plan assumes
  two axes; both are stated refusals, not silent fallbacks.
- **Scope.** Bends, roundabouts and design measures are last on purpose; each is small once
  faces and free junctions exist, and large before.
