---
name: city-engine approach probe
description: An example that counts each tier's seconds on the links into a signal in meso's 20 m cells back from the line, micro's standing or moving, by the turn each vehicle makes next, for each vehicle sent on.
type: report
location:
  - kind: file
    value: crates/game/examples/approach-probe.rs
---

Run with `cargo run --release -p game --example approach-probe`, read at commit 8df4ee4. "Each step,
micro's vehicles on such a link are counted in the cell their distance to their lane's end falls
in, standing below 0.1 m/s or moving, by the turn their next leg makes; meso's vehicles bound for
each movement are counted in each of its cells." "Meso's vehicles still reaching speed are bound
for no movement and are not counted."

At 8df4ee4, on the game's defaults with walkers over 60 minutes, seconds for each vehicle sent on by
the turn, in each 20 m cell from the line back; the links from a gate have 10 cells, those between
signals 6:

| link kind | turn | tier | sent | each | 0–20 m | 20–40 | 40–60 | 60–80 | 80–100 | 100–120 | 120–140 | 140–160 | 160–180 | 180–200 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| gate to signal | left | micro standing | 1292 | 39.04 | 17.75 | 1.43 | 0.34 | 0.04 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| | | micro moving | | | 5.83 | 3.12 | 1.98 | 1.53 | 1.33 | 1.24 | 1.18 | 1.12 | 1.11 | 1.02 |
| | | meso | 1322.6 | 27.55 | 17.70 | 1.70 | 1.07 | 1.01 | 1.01 | 1.01 | 1.01 | 1.01 | 1.01 | 1.01 |
| gate to signal | straight on | micro standing | 1476 | 48.78 | 19.52 | 3.58 | 2.83 | 0.78 | 0.92 | 0.26 | 0.31 | 0.42 | 0.20 | 0.04 |
| | | micro moving | | | 5.55 | 2.88 | 2.14 | 1.71 | 1.54 | 1.37 | 1.30 | 1.20 | 1.17 | 1.05 |
| | | meso | 1443.7 | 36.11 | 23.20 | 2.86 | 1.93 | 1.56 | 1.32 | 1.16 | 1.05 | 1.01 | 1.01 | 1.01 |
| gate to signal | right | micro standing | 1016 | 88.38 | 34.85 | 8.00 | 6.84 | 3.31 | 3.21 | 1.79 | 1.99 | 0.57 | 0.93 | 0.49 |
| | | micro moving | | | 6.38 | 4.49 | 3.30 | 2.48 | 2.16 | 1.86 | 1.73 | 1.49 | 1.32 | 1.16 |
| | | meso | 1031.4 | 52.36 | 38.14 | 3.47 | 2.24 | 1.75 | 1.42 | 1.22 | 1.07 | 1.02 | 1.02 | 1.02 |
| between signals | left | micro standing | 2269 | 43.00 | 19.95 | 2.65 | 1.56 | 0.50 | 0.30 | 0.02 | | | | |
| | | micro moving | | | 6.33 | 3.77 | 2.45 | 1.79 | 1.66 | 2.02 | | | | |
| | | meso | 2420.7 | 25.07 | 15.82 | 2.92 | 1.82 | 1.61 | 1.49 | 1.41 | | | | |
| between signals | straight on | micro standing | 2944 | 36.81 | 17.74 | 1.96 | 1.31 | 0.30 | 0.55 | 0.11 | | | | |
| | | micro moving | | | 5.35 | 2.67 | 1.84 | 1.53 | 1.54 | 1.91 | | | | |
| | | meso | 2750.7 | 38.58 | 23.50 | 7.07 | 3.34 | 2.05 | 1.44 | 1.19 | | | | |
| between signals | right | micro standing | 2455 | 82.80 | 37.39 | 10.90 | 7.82 | 2.89 | 1.83 | 0.65 | | | | |
| | | micro moving | | | 6.39 | 4.75 | 3.46 | 2.45 | 2.07 | 2.21 | | | | |
| | | meso | 2678.6 | 65.37 | 45.00 | 9.71 | 4.74 | 2.82 | 1.79 | 1.32 | | | | |

Its output is evidence about the engine, never about cities.
