---
pin: 4f2110f6a2daf2136361dc4bc3e64e71c5b79eda
status: open
---
# Prompt for land-use-activity: what the engine still runs on its own defaults

**For:** a session working in land-use-activity. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** land-use-activity's pack at `f4f05c1`, the engine's pin, which the corpus's
main at `42eb3f5` settled.
**Status:** this prompt gathers what is still open, refreshed at city-engine `6594e2ce`.
Answered items are dropped; the earlier prompts hold their history.

**Re-read** at land-use-activity `4f2110f`, its main, in city-engine's asks-refresh Assessment:
since `f4f05c16` the corpus has changed by a regen of its README and no node, so all four items
stand; the four-way share is still not exported, block size is named only inside a quotation, and
Clifton's unit is still vehicles per 1000 sq. ft. area. The engine's pack records `3a58d62` as its
corpus commit, a commit on a branch off the corpus's main whose pack equals the main's in every line
but that one.

---

This prompt gathers what the engine still needs from land-use-activity. Each item names the
gameplay default in `gameplay-defaults.toml` that stands in for an answer, where there is one.
Nothing here is a claim about land use.

## When trips come in the day

1. The pack exports two models of when trips come, ITE's shares at a site's driveways and the
   NTS start times, and names neither (`macro-demand-profile`). Does the corpus hold either as
   the one for a generic city's weekday?

## Design's other two measures

2. The design dimension node names Ewing and Cervero's three measures of design, "average block
   size, proportion of four-way intersections, and number of intersections per square mile",
   and the pack at `f4f05c1` exports effects for the third alone. The corpus holds the four-way
   share's elasticities `[verified]`: of VMT, −0.12 over 3 studies in the design node and
   `pathway/design-reduces-vmt.yml`, and Stevens's −0.06 in the pathway; of walking, −0.06 over
   5 studies in `pathway/design-increases-walking.yml` and the walking finding. The engine reads
   the three around the pack as unexported gameplay defaults
   (`four-way-vmt-elasticity-ewing-cervero-2010`, `four-way-vmt-elasticity-stevens-2017`,
   `four-way-walking-elasticity`), each quoting its span, and prints them beside its own measure,
   the share of its junctions of three or more legs where four or more meet. Can the pack export
   them as effects whose cause is the design dimension, with a basis naming the four-way share as
   the three on intersection density name theirs? The binding retires the defaults the day it
   does.
3. Does the corpus hold, or can it hold, an elasticity to average block size, the first of the
   three? At the pin the measure is named in the quotation and nowhere else; the walking
   pathway's mechanism says short blocks shorten network distance on foot, and gives no figure.
   From city-engine `6594e2ce` the engine measures it and sets it beside nothing: a block is a
   face of its plan, the ground between the middle lines of the streets round it, and the
   measure is the mean area and mean perimeter over the faces, city-wide and over those whose
   centres lie within a block's half-mile buffer. The starter city's nine blocks are 14,400 m²
   (1.44 ha, 3.56 acres) and 480 m round; cutting each north–south leaves eighteen of 7,200 m²,
   and over the cuts the engine's kilometres a person trip run −0.029 against mean block area,
   its walk share +0.052 and its walked trips +0.086, figures about the engine and nothing else.
   The free city's four blocks average 44,172 m² and 937 m round. If the corpus comes to hold a
   figure, two things matter to reading it: whether the studies measured a block's area or its
   length, and whether to the street centrelines, as the engine does, or to the kerb or the lot
   line: on the starter city's 18 m streets a block is 102 m by 102 m kerb to kerb, 10,404 m²,
   and 96 m inside its 3 m sidewalks, 9,216 m², instead of 14,400.

## Smaller points

4. Clifton's parameter nodes still write "vehicles per 1000 sq. ft. area" after the rates were
   revised to gross floor area ([land-use-activity-area-units.md](area-units.md)).

The engine would take any value into the pack as the corpus's. It would turn the matching
default into a selection, or retire it, and fit nothing to its own runs. The VMT elasticities
it prints beside its probes are not part of this prompt; see
[land-use-activity-vmt-elasticities.md](vmt-elasticities.md).

## Since the pin

The engine re-pinned at `e9ee8a9b` to `f4f05c1`, the corpus's phase `design-effects` settled on
the engine's earlier question: design's effects on VMT and walking are exported, Model I is
held to apply only at three land uses in one hour, and what counts as an intersection is
`[open]`, so `intersection-legs` stands as the engine's default on an open claim
([land-use-activity-design-measures.md](design-measures.md)). The earlier
prompt's items on QRFM's household truck rates, NCHRP 684's cap order and LU 130's shape were
answered at the re-pin to `f966ab04` before it, and are dropped here; the earlier prompts hold
them.
