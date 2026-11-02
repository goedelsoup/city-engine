---
name: city-engine link-time probe
description: An example that sums each tier's vehicle-seconds on links from a gate and between signals, counts its vehicles on them every ten minutes and those sent on, over lens route seeds, and times micro's vehicles off each link by the way they turn.
type: report
location:
  - kind: file
    value: crates/game/examples/link-time-probe.rs
---

# city-engine link-time probe

`crates/game/examples/link-time-probe.rs`, in its own words: "How long each tier keeps its vehicles on links from a gate to a signal and between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Each tier's vehicle-seconds on links of each kind are summed over its steps, its vehicles on them counted every ten minutes, and its vehicles sent on from them counted, micro's as they cross on to another link and meso's from its log; vehicle-seconds over vehicles sent on is each tier's mean time on such a link. Micro's vehicles are also timed from coming on to a link to leaving it, by the way they turned off it. It prints, for each seed and on the mean over them, each tier's vehicles on links of each kind every ten minutes, its vehicle-seconds and vehicles sent on, and micro's times by turn. A probe; output is evidence about the engine, never about cities."

At 3616662, over 60 minutes and route seeds 1 to 8:

| | on at 10, 20, 30, 40, 50, 60 min | vehicle-seconds | sent on | s each (seed range) | timed left / straight on / right, s (seed range) |
|---|---|---|---|---|---|
| micro, from a gate, mean | 48.0 80.4 51.2 81.9 62.6 68.6 | 217249 | 3780.4 | 57.47 (54.10–62.34) | 39.81 (36.43–43.27) / 50.14 (46.83–51.91) / 86.41 (78.52–96.60) |
| meso, from a gate | 35.7 62.4 38.2 43.5 35.7 52.3 | 142631 | 3797.7 | 37.56 | — |
| micro, between signals, mean | 92.8 124.0 148.6 125.4 126.4 138.8 | 438331 | 7677.1 | 57.10 (53.36–59.86) | 43.87 (41.45–46.60) / 39.34 (36.61–41.32) / 85.80 (79.62–92.70) |
| meso, between signals | 78.9 126.1 119.0 104.5 106.5 101.3 | 363644 | 7850.1 | 46.32 | — |

Meso's numbers do not depend on the lens route seed. "s each" is vehicle-seconds over vehicles sent on.

Its output is evidence about the engine, never about cities.
