---
name: city-engine turn-time probe
description: An example that sums each tier's vehicle-seconds on links from a gate and between signals by the way its vehicles turn off them, over lens route seeds, against the vehicles each sends on by turn.
type: report
location:
  - kind: file
    value: crates/game/examples/turn-time-probe.rs
---

# city-engine turn-time probe

`crates/game/examples/turn-time-probe.rs`, in its own words: "How long each tier keeps its vehicles on links from a gate to a signal and between signals by the way they turn off them, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Each tier's vehicle-seconds on links of each kind are summed over its steps by the way each vehicle turns off the link, micro's by the next leg its route takes and meso's by the movement its link's cells hold it for, and so are its vehicles sent on, micro's as they cross on to another link by the leg they planned on the step before and meso's from its log. Vehicle-seconds over vehicles sent on is each tier's mean time on such a link for that turn. It prints, for each seed and on the mean over them, each tier's vehicle-seconds, vehicles sent on and time each, by the kind of link and turn. A probe; output is evidence about the engine, never about cities."

At 4d3c7e0, over 60 minutes and route seeds 1 to 8; vehicle-seconds over vehicles sent on, s each:

| | vehicle-seconds | sent on | s each | micro's seed range |
|---|---|---|---|---|
| micro, from a gate, left | 53463 | 1321.5 | 40.46 | 37.27–43.72 |
| meso, from a gate, left | 36451 | 1322.6 | 27.56 | — |
| micro, from a gate, straight on | 73212 | 1431.6 | 51.14 | 47.71–52.66 |
| meso, from a gate, straight on | 52155 | 1443.7 | 36.13 | — |
| micro, from a gate, right | 90574 | 1027.2 | 88.17 | 80.44–98.17 |
| meso, from a gate, right | 54024 | 1031.4 | 52.38 | — |
| micro, between signals, left | 104730 | 2361.4 | 44.35 | 42.16–46.96 |
| meso, between signals, left | 60714 | 2420.7 | 25.08 | — |
| micro, between signals, straight on | 109601 | 2716.6 | 40.34 | 37.39–42.40 |
| meso, between signals, straight on | 106160 | 2750.7 | 38.59 | — |
| micro, between signals, right | 224000 | 2599.1 | 86.18 | 80.16–92.30 |
| meso, between signals, right | 175160 | 2678.6 | 65.39 | — |

Micro's rows are means over the seeds. Meso's vehicle-seconds count its vehicles in a link's cells only, not those starting on it, so they sum short of the link-time probe's.

Its output is evidence about the engine, never about cities.
