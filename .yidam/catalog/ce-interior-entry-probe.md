---
name: city-engine interior-entry probe
description: An example that counts each tier's vehicles coming on to links between signals by the kind of link they came from, over lens route seeds, with those bound straight on, micro's missed turns and the vehicles each tier holds at the end by kind of link.
type: report
location:
  - kind: file
    value: crates/game/examples/interior-entry-probe.rs
---

# city-engine interior-entry probe

`crates/game/examples/interior-entry-probe.rs`, in its own words: "Where each tier's vehicles coming on to a link between signals come from, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Micro's vehicles are counted as they come on to a link between signals, by the link they came from: one from a gate, one between signals, or none, placed there; and by whether their next leg goes straight on. Meso's are the vehicles its movements into such links have sent, by the link they come from, and those bound straight on the share of them its turning shares give. Micro's missed turns over the run, anywhere, are read from its log. It prints, for each seed and on the mean over them, each tier's vehicles come on from each, those bound straight on, micro's missed turns and the vehicles held at the end by the kind of link. A probe; output is evidence about the engine, never about cities."

At f073835, over 60 minutes and route seeds 1 to 8:

| | from a gate's link | from between signals | all | bound straight on (share) | held at end, gate links | held at end, between signals | missed turns |
|---|---|---|---|---|---|---|---|
| micro, seed range | 3535–3566 | 4196–4303 | 7755–7854 | 2699–2855 (0.344–0.365) | 63–76 | 126–151 | 135–215 |
| micro, mean | 3552.9 | 4263.0 | 7815.9 | 2751.2 (0.352) | 68.6 | 138.8 | 168.6 |
| meso | 3567.3 | 4384.0 | 7951.4 | 2779.4 (0.350) | 52.3 | 101.3 | — |

Meso's numbers do not depend on the lens route seed. Micro takes on fewer in every seed, 135.5 fewer on the mean: 14.4 fewer from a gate's link and 121.0 fewer from between signals. At the end it holds 16.3 more on links from a gate and 37.5 more on links between signals. Seed 1's straight-on share, 0.365, is the highest of the eight.

Its output is evidence about the engine, never about cities.
