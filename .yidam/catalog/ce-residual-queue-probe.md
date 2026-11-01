---
name: city-engine residual queue probe
description: An example that reads each tier's vehicles bound for a signalled movement as its green starts and ends, by link kind and turn, and how often a green ends with one standing on micro.
type: report
location:
  - kind: file
    value: crates/game/examples/residual-queue-probe.rs
---

Run with `cargo run --release -p game --example residual-queue-probe`, read at commit 804bb7b. It
runs "the lens with walkers and meso alone held for the crossings it has in use, stepped as the
link probe steps them. At each green's start and end on a movement out of a link from a gate to
a signal or between signals, micro's vehicles on the link bound for it, their next leg on to the
link it goes to, are read on the lens's step the line changes, all of them and those standing,
and meso's on the link and in its last cell bound for it as meso steps over the change."

At 804bb7b, on the game's defaults over 60 minutes, by link kind and turn: greens, the share ending
with a vehicle bound for the movement standing on micro, and at a green's start and end micro's
vehicles bound, those standing, meso's bound and those in its last cell:

| link kind | turn | greens | ending with one standing | start: micro | standing | meso | last cell | end: micro | standing | meso | last cell |
|---|---|---|---|---|---|---|---|---|---|---|---|
| gate to signal | left | 480 | 0.150 | 2.17 | 1.66 | 1.81 | 1.42 | 0.70 | 0.20 | 0.47 | 0.19 |
| gate to signal | straight on | 480 | 0.100 | 2.82 | 2.26 | 2.46 | 1.97 | 0.84 | 0.24 | 0.48 | 0.07 |
| gate to signal | right | 480 | 0.135 | 2.72 | 2.39 | 1.93 | 1.53 | 1.44 | 0.47 | 0.64 | 0.33 |
| between signals | left | 960 | 0.195 | 2.21 | 1.65 | 1.90 | 1.27 | 0.70 | 0.43 | 0.34 | 0.20 |
| between signals | straight on | 960 | 0.040 | 2.12 | 2.11 | 2.25 | 1.78 | 0.33 | 0.10 | 0.41 | 0.10 |
| between signals | right | 960 | 0.111 | 2.91 | 2.91 | 2.67 | 2.01 | 1.49 | 0.47 | 1.14 | 0.70 |

A green's end is when its line stops showing green, so the vehicles bound then include those
that go on to cross in the amber. Its output is evidence about the engine, never about cities.
