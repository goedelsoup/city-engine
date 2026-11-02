---
name: city-engine green-end-hold probe
description: An example that names each signalled movement's green into a signal by what held it on micro's last green step, a crossing in use, a vehicle giving way, or neither, and prints each tier's vehicles sent in the green and left on the link as it ends, beside what meso's lanes pass at capacity over the seconds walkers held it.
type: report
location:
  - kind: file
    value: crates/game/examples/green-end-hold-probe.rs
---

Run with `cargo run --release -p game --example green-end-hold-probe -- [minutes]`, read at
commit f376e5e. "For each signalled movement out of a link from a gate to a signal or between
signals, a green ends when its line, green or amber, turns red, and is named by what held the
movement on micro's last step of it while green, before any amber: a crossing in use over its
turn, the one over its link's end or over the start of the link it goes to; else a vehicle bound
for it waiting at its lane's end to give way, as micro's log names it; else neither. Each green's
seconds a crossing held the movement are summed, as are each tier's vehicles it sent on in the
green, micro's as they cross on to the link it goes to and meso's from its log, and each tier's
vehicles left on the link bound for it as the green ends, micro's by their next leg and meso's as
meso steps over the green's end. Beside them it prints what meso's lanes for the movement pass at
the curve's capacity over the seconds held." Meso gives a movement giving way Drew's capacity for
a lane giving way while what it gives way to is open. Every left movement into a signal gives
way on meso, and no straight-on or right one does. It extends the [left-behind
probe](ce-left-behind-probe.md), which counts what each tier leaves as a green ends without
naming what held it.

At f376e5e, on the game's defaults with walkers, over 60 minutes, a green:

| link kind | turn | held at the green's end by | greens | s a crossing held it | sent, micro / meso | left, micro / meso | meso's lanes over the s held |
|---|---|---|---|---|---|---|---|
| gate to signal | left | a crossing in use | 39 | 30.16 | 1.282 / 1.372 | 1.282 / 0.858 | 16.153 |
| gate to signal | left | giving way | 102 | 16.33 | 2.706 / 3.257 | 1.824 / 0.427 | 8.745 |
| gate to signal | left | neither | 339 | 12.09 | 2.850 / 2.764 | 0.383 / 0.332 | 6.476 |
| gate to signal | straight on | a crossing in use | 6 | 26.94 | 1.167 / 0.875 | 5.833 / 6.081 | 28.858 |
| gate to signal | straight on | giving way | 19 | 0.00 | 3.263 / 3.120 | 1.789 / 0.356 | 0.000 |
| gate to signal | straight on | neither | 455 | 0.05 | 3.092 / 3.031 | 0.758 / 0.401 | 0.058 |
| gate to signal | right | a crossing in use | 35 | 28.10 | 0.057 / 0.244 | 3.829 / 2.540 | 15.049 |
| gate to signal | right | neither | 445 | 12.38 | 2.279 / 2.299 | 1.121 / 0.351 | 6.632 |
| between signals | left | a crossing in use | 57 | 29.11 | 2.018 / 1.969 | 1.754 / 1.527 | 15.592 |
| between signals | left | giving way | 227 | 17.19 | 2.674 / 3.376 | 2.088 / 0.431 | 9.205 |
| between signals | left | neither | 676 | 11.32 | 2.288 / 2.281 | 0.108 / 0.075 | 6.065 |
| between signals | straight on | a crossing in use | 8 | 28.83 | 0.375 / 0.223 | 2.125 / 4.290 | 30.875 |
| between signals | straight on | giving way | 3 | 0.00 | 2.667 / 2.426 | 0.333 / 0.078 | 0.000 |
| between signals | straight on | neither | 949 | 0.02 | 3.091 / 2.889 | 0.258 / 0.333 | 0.020 |
| between signals | right | a crossing in use | 63 | 27.59 | 0.159 / 0.216 | 4.524 / 4.112 | 14.778 |
| between signals | right | neither | 897 | 12.96 | 2.726 / 2.971 | 1.036 / 0.643 | 6.943 |

Its output is evidence about the engine, never about cities.
