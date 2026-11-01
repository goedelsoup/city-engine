---
name: city-engine greens-waited probe
description: An example that counts, for each signalled movement out of a link into a signal, how many of the movement's greens each tier's vehicles wait through on the link, with their mean seconds on it, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/greens-waited-probe.rs
---

Run with `cargo run --release -p game --example greens-waited-probe`, read at commit 4c37e89. "For
each signalled movement out of a link from a gate to a signal or between signals, a vehicle waits
through a green when the movement's line, green or amber, turns red while the vehicle is on the
link bound for it." "Meso's are counted, not followed, so each movement's vehicles are taken to
leave in the order they came on: the n-th to come on, by the movement's vehicles newly bound for it
each step, is the n-th it sends on." "Meso's vehicles still reaching speed are bound for no
movement and come on to it only once they have."

At 4c37e89, on the game's defaults with walkers over 60 minutes, each tier's vehicles that left by
the movement, their mean seconds on the link, and their shares by the greens they waited through:

| link kind | turn | tier | vehicles | mean s | none | one | two | three or more |
|---|---|---|---|---|---|---|---|---|
| gate to signal | left | micro | 1292 | 38.4 | 0.730 | 0.268 | 0.002 | 0.001 |
| | | meso | 1323 | 27.4 | 0.853 | 0.147 | 0.001 | 0.000 |
| gate to signal | straight on | micro | 1467 | 48.1 | 0.804 | 0.157 | 0.016 | 0.022 |
| | | meso | 1444 | 36.3 | 0.853 | 0.136 | 0.007 | 0.004 |
| gate to signal | right | micro | 1016 | 86.3 | 0.627 | 0.259 | 0.055 | 0.059 |
| | | meso | 1031 | 51.8 | 0.815 | 0.154 | 0.020 | 0.011 |
| between signals | left | micro | 2269 | 41.5 | 0.761 | 0.219 | 0.011 | 0.008 |
| | | meso | 2423 | 24.7 | 0.919 | 0.071 | 0.005 | 0.006 |
| between signals | straight on | micro | 2818 | 37.8 | 0.940 | 0.046 | 0.008 | 0.006 |
| | | meso | 2751 | 38.2 | 0.912 | 0.068 | 0.012 | 0.008 |
| between signals | right | micro | 2455 | 79.6 | 0.686 | 0.233 | 0.042 | 0.039 |
| | | meso | 2679 | 64.5 | 0.804 | 0.133 | 0.033 | 0.029 |

Meso's times between signals leave out the seconds its vehicles spend reaching speed. Its output
is evidence about the engine, never about cities.
