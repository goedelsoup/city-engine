---
name: city-engine miss-route probe
description: An example that counts micro's missed turns by the kind of link planned and taken, over lens route seeds, and costs them in hops on to links between signals by each link's worth drawn from meso's turning shares.
type: report
location:
  - kind: file
    value: crates/game/examples/miss-route-probe.rs
---

# city-engine miss-route probe

`crates/game/examples/miss-route-probe.rs`, in its own words: "What micro's missed turns cost its links between signals in hops, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, stepped a frame at a time. A vehicle misses its turn when it crosses on to a link other than the next its route took on the step before. Each link is valued by the hops on to links between signals a vehicle on it makes from there on, on the mean, drawn link by link from meso's turning shares at the start, as the lens draws routes after a miss; a link to a gate is worth none. Each miss is counted by the kind of link it planned and the kind it took: from a gate to a signal, between signals, or to a gate; and costed as the planned link's worth, with one for coming on to it if it lies between signals, less the taken link's. It prints, for each seed and on the mean over them, the misses by kind planned and taken, the hops they cost on the next link and from there on, and micro's misses as its log counts them. A probe; output is evidence about the engine, never about cities."

At e230289, over 60 minutes and route seeds 1 to 8. A link's worth, on the mean over links of each kind: from a gate 2.120 hops, between signals 0.978, to a gate 0.

| missed turns | planned between, took between | planned between, took to a gate | planned to a gate, took between | planned to a gate, took to a gate | cost on the next link | cost from there on | cost in all | logged |
|---|---|---|---|---|---|---|---|---|
| seed range | 32–57 | 13–25 | 1–9 | 71–136 | 4–21 | 23.1–39.2 | 27.1–59.2 | 135–215 |
| mean | 42.5 | 18.2 | 6.1 | 101.8 | 12.1 | 32.5 | 44.6 | 168.6 |

No miss planned a link from a gate or took one. In every seed the misses by kind sum to micro's log.

Its output is evidence about the engine, never about cities.
