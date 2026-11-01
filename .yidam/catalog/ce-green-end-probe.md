---
name: city-engine green end probe
description: An example that places each tier's vehicles bound for a signalled movement as its green ends by distance from the line, micro's also by whether standing and whether they cross on before the next green, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/green-end-probe.rs
---

Run with `cargo run --release -p game --example green-end-probe`, read at commit a4b405d. "At each
green's end on a movement out of a link from a gate to a signal or between signals, micro's
vehicles on the link bound for it, their next leg on to the link it goes to, are read on the
lens's step the line stops showing green: those that cross on before the line is green again,
and of the rest, by their distance from their lane's end, within 20 m, within 100 m or farther,
standing or moving. Meso's bound for it are read as meso steps over the change, by how far their
cell's downstream end lies from the link's end on the same bins."

At a4b405d, on the game's defaults over 60 minutes, a green, by link kind and turn: the share of
greens ending while a crossing holds the movement; micro's bound vehicles crossing on before the
next green, then standing and moving by bin; meso's by bin:

| link kind | turn | greens | held | micro crossing on | ≤20 m standing | ≤20 m moving | ≤100 m standing | ≤100 m moving | farther standing | farther moving | meso ≤20 m | meso ≤100 m | meso farther |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| gate to signal | left | 480 | 0.079 | 0.11 | 0.20 | 0.10 | 0.01 | 0.15 | 0.00 | 0.14 | 0.19 | 0.13 | 0.16 |
| gate to signal | straight on | 480 | 0.013 | 0.16 | 0.04 | 0.04 | 0.13 | 0.20 | 0.05 | 0.19 | 0.07 | 0.23 | 0.18 |
| gate to signal | right | 480 | 0.073 | 0.23 | 0.13 | 0.11 | 0.18 | 0.41 | 0.14 | 0.20 | 0.33 | 0.19 | 0.13 |
| between signals | left | 960 | 0.058 | 0.05 | 0.31 | 0.13 | 0.11 | 0.07 | 0.00 | 0.02 | 0.20 | 0.12 | 0.02 |
| between signals | straight on | 960 | 0.008 | 0.09 | 0.03 | 0.03 | 0.06 | 0.09 | 0.00 | 0.01 | 0.10 | 0.29 | 0.02 |
| between signals | right | 960 | 0.064 | 0.32 | 0.13 | 0.10 | 0.29 | 0.49 | 0.03 | 0.08 | 0.70 | 0.42 | 0.02 |

Meso's last cell covers the 20 m before the line; links from a gate are 200 m long and those
between signals 120 m. Its output is evidence about the engine, never about cities.
