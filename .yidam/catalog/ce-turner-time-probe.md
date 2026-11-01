---
name: city-engine turner time probe
description: An example that splits micro's vehicle-seconds on the links into a signal, by the way each vehicle turns next, into moving and standing by the line's state, walkers, and what is ahead, per vehicle leaving by that turn.
type: report
location:
  - kind: file
    value: crates/game/examples/turner-time-probe.rs
---

Run with `cargo run --release -p game --example turner-time-probe`, read at commit b3930cc. It
runs the lens with walkers "as the link probe runs the lens. Each step, each vehicle on a link
from a gate to a signal or between signals is counted as moving, at or above 0.1 m/s, while the
line its lane stops at is green or while it is not; or standing: while that line is not green;
while it is green and a crossing holds the vehicle's next turn, the one over its link's end or
over the start of the link it goes on to; or while its way is open." A vehicle standing with its
way open "is further named by what is just ahead of it on its lane: a standing vehicle, a moving
one, or none; and by whether its lane leads on to the link it goes to."

At b3930cc, on the game's defaults over 60 minutes, seconds for each vehicle leaving by the turn:

| link kind | turn | leaving | all | moving, green | moving, not green | standing, not green | standing for walkers | open, behind standing | open, behind moving | open, none ahead |
|---|---|---|---|---|---|---|---|---|---|---|
| gate to signal | left | 1292 | 39.04 | 9.30 | 10.18 | 16.52 | 1.71 | 0.46 | 0.23 | 0.63 |
| gate to signal | straight on | 1476 | 48.78 | 6.40 | 13.51 | 24.23 | 0.44 | 3.81 | 0.26 | 0.13 |
| gate to signal | right | 1016 | 88.38 | 9.68 | 16.70 | 44.32 | 14.94 | 2.17 | 0.49 | 0.07 |
| between signals | left | 2269 | 43.00 | 9.10 | 8.92 | 21.12 | 2.17 | 0.87 | 0.27 | 0.55 |
| between signals | straight on | 2944 | 36.81 | 5.27 | 9.56 | 19.55 | 0.12 | 2.01 | 0.24 | 0.05 |
| between signals | right | 2455 | 82.80 | 8.00 | 13.32 | 44.11 | 15.48 | 1.37 | 0.49 | 0.03 |

No vehicle stood with its way open on a lane not leading on to the link it goes to. Its output
is evidence about the engine, never about cities.
