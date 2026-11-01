---
name: city-engine storage probe
description: An example that counts each tier's vehicles bound for a signalled movement by distance back from the line at each green's start, and how full the last 20 m is as a share of jam, micro's over the movement's lanes and meso's over its group's, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/storage-probe.rs
---

Run with `cargo run --release -p game --example storage-probe`, read at commit b354329. "At each
green's start on a signalled movement out of a link from a gate to a signal or between signals,
micro's vehicles on the link bound for it, their next leg on to the link it goes to, are counted
by their distance to their lane's end, and with the vehicles of any way within 20 m of the end of
a lane leading on to it; meso's vehicles bound for it are counted by the distance from its cells'
downstream ends to the line, on its next step."

At b354329, on the game's defaults with walkers over 60 minutes, jam density is a vehicle every 7.98 m.
At a green's start, the last 20 m as a share of jam, micro's over the lanes leading on to the
movement and meso's over the lanes of its group, then each tier's bound vehicles by distance back
from the line:

| link kind | turn | greens | micro lanes | micro full | meso full | tier | all | 0–20 m | 20–40 m | 40–60 m | 60–100 m | farther |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| gate to signal | left | 480 | 1.00 | 0.61 | 0.57 | micro | 2.17 | 1.52 | 0.27 | 0.08 | 0.18 | 0.12 |
| | | | | | | meso | 1.81 | 1.42 | 0.14 | 0.04 | 0.06 | 0.15 |
| gate to signal | straight on | 480 | 2.00 | 0.65 | 0.70 | micro | 2.82 | 1.89 | 0.26 | 0.30 | 0.18 | 0.19 |
| | | | | | | meso | 2.46 | 1.97 | 0.14 | 0.07 | 0.10 | 0.18 |
| gate to signal | right | 480 | 1.00 | 0.86 | 0.70 | micro | 2.72 | 1.39 | 0.41 | 0.34 | 0.29 | 0.30 |
| | | | | | | meso | 1.93 | 1.53 | 0.13 | 0.06 | 0.08 | 0.13 |
| between signals | left | 960 | 1.00 | 0.57 | 0.51 | micro | 2.21 | 1.50 | 0.41 | 0.24 | 0.07 | 0.00 |
| | | | | | | meso | 1.90 | 1.27 | 0.30 | 0.11 | 0.17 | 0.05 |
| between signals | straight on | 960 | 2.00 | 0.72 | 0.76 | micro | 2.12 | 1.81 | 0.18 | 0.08 | 0.05 | 0.01 |
| | | | | | | meso | 2.25 | 1.78 | 0.33 | 0.09 | 0.05 | 0.00 |
| between signals | right | 960 | 1.00 | 0.91 | 0.76 | micro | 2.91 | 1.76 | 0.57 | 0.36 | 0.19 | 0.03 |
| | | | | | | meso | 2.67 | 2.01 | 0.42 | 0.14 | 0.09 | 0.01 |

A right turn's group on meso is the two lanes it shares with straight-on traffic. Its output is
evidence about the engine, never about cities.
