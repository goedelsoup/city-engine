---
name: city-engine discharge profile probe
description: An example that counts the vehicles micro and meso send on through each signalled movement in 5 s bins after its line turns green, with meso's lanes for the movement and the share of each bin walkers hold it, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/discharge-profile-probe.rs
---

Run with `cargo run --release -p game --example discharge-profile-probe`, read at commit 4ec67b5.
"For each signalled movement out of a link from a gate to a signal or between signals, micro's
vehicles leaving the link for the one it goes to and the vehicles meso's movement sends on are
counted by the seconds since the movement's line last turned green, in 5 s bins over the cycle."

At 4ec67b5, on the game's defaults with walkers over 60 minutes, every green lasted 25.0 s, or
38.5 s for a left turn, and meso gave a left or right turn 1.00 lane and a straight-on movement
2.00. Vehicles sent a green in each 5 s bin from the green's start, then the share of each bin's
seconds that walkers held the movement on micro (no vehicle is sent after 45 s):

| link kind | turn | tier | 0–5 | 5–10 | 10–15 | 15–20 | 20–25 | 25–30 | 30–35 | 35–40 | 40–45 | a green |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| gate to signal | left | micro | 1.227 | 0.735 | 0.002 | 0.027 | 0.029 | 0.113 | 0.185 | 0.287 | 0.067 | 2.673 |
| | | meso | 1.278 | 0.443 | 0.145 | 0.031 | 0.058 | 0.117 | 0.218 | 0.270 | 0.180 | 2.742 |
| | | held | 0.03 | 0.03 | 0.17 | 0.84 | 0.77 | 0.60 | 0.31 | 0.11 | 0.04 | |
| gate to signal | straight on | micro | 1.579 | 0.377 | 0.319 | 0.267 | 0.367 | 0.167 | — | — | — | 3.075 |
| | | meso | 1.869 | 0.364 | 0.201 | 0.193 | 0.200 | 0.180 | — | — | — | 3.008 |
| | | held | 0.02 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | |
| gate to signal | right | micro | 0.196 | 0.250 | 0.312 | 0.490 | 0.633 | 0.235 | — | — | — | 2.117 |
| | | meso | 0.310 | 0.170 | 0.343 | 0.533 | 0.538 | 0.254 | — | — | — | 2.149 |
| | | held | 0.79 | 0.77 | 0.61 | 0.36 | 0.13 | 0.05 | 0.03 | 0.02 | 0.02 | |
| between signals | left | micro | 1.253 | 0.624 | 0.006 | 0.003 | 0.006 | 0.089 | 0.167 | 0.201 | 0.011 | 2.360 |
| | | meso | 1.290 | 0.442 | 0.062 | 0.000 | 0.034 | 0.142 | 0.207 | 0.230 | 0.111 | 2.519 |
| | | held | 0.01 | 0.01 | 0.15 | 0.81 | 0.75 | 0.59 | 0.32 | 0.09 | 0.03 | |
| between signals | straight on | micro | 1.502 | 0.344 | 0.689 | 0.261 | 0.180 | 0.091 | — | — | — | 3.067 |
| | | meso | 1.581 | 0.338 | 0.439 | 0.227 | 0.175 | 0.106 | — | — | — | 2.865 |
| | | held | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | 0.01 | |
| between signals | right | micro | 0.207 | 0.194 | 0.347 | 0.630 | 0.850 | 0.329 | — | — | — | 2.557 |
| | | meso | 0.243 | 0.181 | 0.423 | 0.711 | 0.904 | 0.329 | — | — | — | 2.790 |
| | | held | 0.81 | 0.79 | 0.64 | 0.38 | 0.12 | 0.04 | 0.01 | 0.01 | 0.01 | |

The bin after a green's end is its amber, in which both tiers still send vehicles. The held share
also counts walkers in the half of the cycle the movement is not green. Its output is evidence
about the engine, never about cities.
