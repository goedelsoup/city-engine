---
name: city-engine queue-time probe
description: An example that splits each tier's time on links from a gate and between signals, by the way its vehicles turn off them, into time moving and time queued, over lens route seeds, beside meso's movements of each turn.
type: report
location:
  - kind: file
    value: crates/game/examples/queue-time-probe.rs
---

# city-engine queue-time probe

`crates/game/examples/queue-time-probe.rs`, in its own words: "Where each tier's time on a link from a gate to a signal or between signals goes, moving or queued, by the way its vehicles turn off it, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Each tier's vehicle-seconds and vehicles sent on are summed by the way each vehicle turns off its link as the turn-time probe sums them. Micro's are split by the vehicle's speed, those below 2 m/s queued; meso's moving time is each vehicle sent on's time to drive the link at its free speed, the rest queued. Beside them, meso's movements of each turn: how many, their lanes, how many give way, the share of the run their line is green and the vehicles each lane sends on. It prints, for each seed and on the mean over them, each tier's time each, moving and queued, by the kind of link and turn, and meso's movements. A probe; output is evidence about the engine, never about cities."

At 3ac3b56, over 60 minutes and route seeds 1 to 8; seconds each vehicle sent on, moving and queued (micro below 2 m/s queued; meso's moving time its link's length at free speed):

| | s each | moving | queued | micro's queued, seed range |
|---|---|---|---|---|
| micro, from a gate, left | 40.46 | 16.26 | 24.19 | 21.30–27.12 |
| meso, from a gate, left | 27.56 | 10.01 | 17.56 | — |
| micro, from a gate, straight on | 51.14 | 15.90 | 35.24 | 31.87–36.66 |
| meso, from a gate, straight on | 36.13 | 10.01 | 26.12 | — |
| micro, from a gate, right | 88.17 | 18.46 | 69.71 | 62.28–78.83 |
| meso, from a gate, right | 52.38 | 10.01 | 42.37 | — |
| micro, between signals, left | 44.35 | 13.85 | 30.50 | 28.48–32.99 |
| meso, between signals, left | 25.08 | 6.00 | 19.08 | — |
| micro, between signals, straight on | 40.34 | 11.90 | 28.45 | 25.65–30.53 |
| meso, between signals, straight on | 38.59 | 6.00 | 32.59 | — |
| micro, between signals, right | 86.18 | 14.22 | 71.96 | 66.23–77.73 |
| meso, between signals, right | 65.39 | 6.00 | 59.39 | — |

Meso's movements, the same each seed:

| | movements | lanes | giving way | green, share of the run | sent on a lane |
|---|---|---|---|---|---|
| from a gate, left | 12 | 12 | 12 | 0.433 | 110.2 |
| from a gate, straight on | 12 | 24 | 0 | 0.278 | 60.2 |
| from a gate, right | 12 | 12 | 0 | 0.278 | 86.0 |
| between signals, left | 24 | 24 | 24 | 0.433 | 100.9 |
| between signals, straight on | 24 | 48 | 0 | 0.278 | 57.3 |
| between signals, right | 24 | 24 | 0 | 0.278 | 111.6 |

The probe as first committed, at 22bf086, counted green time on seed 1 alone and printed it as none; 3ac3b56 counts it on every seed, and its other figures are the same.

Its output is evidence about the engine, never about cities.
