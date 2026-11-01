---
name: city-engine left-behind probe
description: An example that reads, as each signalled movement's green ends, each tier's vehicles still on the link bound for it, micro's by distance from the line and by what they were doing, with the share of the green walkers held the movement, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/left-behind-probe.rs
---

Run with `cargo run --release -p game --example left-behind-probe`, read at commit f49b48c. "For
each signalled movement out of a link from a gate to a signal or between signals, a green ends
when its line, green or amber, turns red. Micro's vehicles then on the link bound for the
movement, their next leg on to the link it goes to, are each named by their distance from their
lane's end, within 20 m, 20 to 60 m, 60 to 100 m, or farther; and by what they were doing: on a
lane that does not lead on to it; moving, at or above 0.1 m/s; or standing behind a vehicle bound
elsewhere, behind one bound for the movement, or with none ahead on its lane. Meso's are its
vehicles on the link bound for the movement, and those in its last cell, as meso steps over the
green's end."

At f49b48c, on the game's defaults with walkers over 60 minutes, each tier's vehicles on the link
bound for the movement as its green ends, a green; micro's by what they were doing, summed over
distance; and the share of the green's seconds a crossing held the movement on micro, on greens
micro ended with none left and with some, with those greens' count:

| link kind | turn | greens | micro | meso | meso last cell | micro moving | micro standing, none ahead | micro standing behind one bound for it | micro standing behind one bound elsewhere | micro off course | walkers held, none left | walkers held, some left |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| gate to signal | left | 480 | 0.762 | 0.395 | 0.111 | 0.490 | 0.185 | 0.087 | 0.000 | 0.000 | 0.309 (249) | 0.350 (231) |
| gate to signal | straight on | 480 | 0.863 | 0.470 | 0.079 | 0.707 | 0.029 | 0.052 | 0.075 | 0.000 | 0.001 (259) | 0.027 (221) |
| gate to signal | right | 480 | 1.319 | 0.511 | 0.211 | 0.925 | 0.096 | 0.223 | 0.067 | 0.008 | 0.399 (253) | 0.508 (227) |
| between signals | left | 960 | 0.674 | 0.246 | 0.115 | 0.150 | 0.257 | 0.265 | 0.000 | 0.001 | 0.265 (649) | 0.412 (311) |
| between signals | straight on | 960 | 0.274 | 0.365 | 0.126 | 0.198 | 0.020 | 0.021 | 0.034 | 0.000 | 0.002 (819) | 0.048 (141) |
| between signals | right | 960 | 1.265 | 0.870 | 0.525 | 0.914 | 0.076 | 0.238 | 0.032 | 0.003 | 0.368 (584) | 0.613 (376) |

From a gate, micro's right-turners left as the right turn's green ends, a green, by distance from
their lane's end:

| distance | moving | standing, none ahead | standing behind one bound for it | standing behind one bound elsewhere | off course |
|---|---|---|---|---|---|
| within 20 m | 0.225 | 0.096 | 0.075 | 0.015 | 0.004 |
| 20–60 m | 0.290 | 0.000 | 0.027 | 0.021 | 0.004 |
| 60–100 m | 0.198 | 0.000 | 0.048 | 0.010 | 0.000 |
| farther | 0.212 | 0.000 | 0.073 | 0.021 | 0.000 |

Of its 480 right-turn greens from a gate, micro ended 253 with none left, 123 with one, 32 with
two, 22 with three, 15 with four, and 35 with five to 23, which hold 320 of the 633 left.

Micro's and meso's sources feed vehicles at a steady headway. Its output is evidence about the
engine, never about cities.
