---
name: city-engine meso turner time probe
description: An example that splits meso's vehicle-seconds bound for each movement on the links into a signal into its last cell and the cells before, by whether the movement's line is not green, held for walkers or open, per vehicle sent on.
type: report
location:
  - kind: file
    value: crates/game/examples/meso-turner-time-probe.rs
---

Run with `cargo run --release -p game --example meso-turner-time-probe`, read at commit 0d9482a.
It runs "meso alone held for the crossings the lens with walkers has in use, stepped as the link
probe steps them. Each step, the vehicles on a link from a gate to a signal or between signals
bound for each movement are counted in its last cell or in the cells before it, and by the
movement's state: its line not green; green while a crossing holds it, the one over its link's
end or over the start of the link it goes to; or open." "Vehicles still reaching speed are bound
for no movement and are not counted."

At 0d9482a, on the game's defaults over 60 minutes, seconds for each vehicle sent on by the turn,
in the cells before the last and in the last; the links from a gate have 10 cells, those between
signals 6:

| link kind | turn | sent | all | not green, before | not green, last | walkers, before | walkers, last | open, before | open, last |
|---|---|---|---|---|---|---|---|---|---|
| gate to signal | left | 1322.6 | 27.55 | 5.60 | 13.34 | 1.45 | 1.77 | 2.81 | 2.59 |
| gate to signal | straight on | 1443.7 | 36.11 | 9.15 | 20.68 | 0.39 | 0.19 | 3.37 | 2.33 |
| gate to signal | right | 1031.4 | 52.36 | 10.03 | 25.16 | 2.46 | 10.42 | 1.73 | 2.57 |
| between signals | left | 2420.7 | 25.07 | 5.57 | 11.73 | 1.79 | 1.45 | 1.90 | 2.63 |
| between signals | straight on | 2750.7 | 38.58 | 10.39 | 20.55 | 0.09 | 0.22 | 4.61 | 2.73 |
| between signals | right | 2678.6 | 65.37 | 13.94 | 29.44 | 4.52 | 12.15 | 1.91 | 3.42 |

Its output is evidence about the engine, never about cities.
