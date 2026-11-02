---
name: city-engine left-held-or-free probe
description: An example that splits each green's permissive part of a left turn, on links from a gate and between signals, by whether the left turn's own crossings are in use, and counts in each part each tier's left-turners sent on, micro's seconds with one giving way and meso's capacity step by step, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-held-or-free-probe.rs
---

# city-engine left-held-or-free probe

`crates/game/examples/left-held-or-free-probe.rs`, in its own words: "What each tier's left-turners do in the permissive part of their green while their own crossings are in use and while they are free, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn is permissive while its own line and any line of the movements it gives way to, by meso's, are green or amber, as the left-at-red probe has it; its crossings are the one over its link's end and the one over the start of the link it goes to, either of which, in use, holds it in both tiers, micro's as the lens has them each step and meso's as handed to it before its step. Over each part each tier counts its left-turners sent on, micro's as they cross on to the link they go to and meso's from its log; micro its seconds with a left-turner named by its log as waiting to give way; and meso the capacity its gap acceptance gives step by step at the flow its log sent that step on the movements it gives way to, times the movement's lanes and the step, as the permissive-gap probe takes it. It prints, for each seed and on the mean over them, by the kind of link and the part, each green's seconds in that part, micro's and meso's left-turners sent on, micro's seconds with one giving way, and meso's capacity step by step. A probe; output is evidence about the engine, never about cities."

At 227af3c, over 60 minutes and route seeds 1 to 8, means over the seeds, per green; seconds are each tier's in the part:

| | s micro | s meso | sent on, micro | sent on, meso | micro s giving way | meso capacity step by step |
|---|---|---|---|---|---|---|
| between signals (972 greens), crossings free | 16.15 | 15.79 | 0.479 | 0.715 | 3.06 | 4.160 |
| between signals, a crossing in use | 13.48 | 13.84 | 0.003 | 0.000 | 5.42 | 3.965 |
| from a gate (486 greens), crossings free | 15.75 | 15.34 | 0.740 | 0.884 | 3.79 | 3.871 |
| from a gate, a crossing in use | 13.88 | 14.29 | 0.008 | 0.000 | 6.08 | 4.099 |

Seed ranges: micro's left-turners sent on with the crossings free 0.443–0.506 between signals and 0.710–0.776 from a gate; its seconds giving way with them free 2.89–3.31 and 3.51–4.14, and with one in use 5.08–5.91 and 5.41–6.51. Meso's figures are the same on every seed, as the route seeds are the lens's and the walkers keep their own seed. Meso's capacity step by step is taken in both parts, though a movement whose crossing is in use offers nothing.

Its output is evidence about the engine, never about cities.
