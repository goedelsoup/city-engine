---
name: city-engine line probe
description: An example that runs the link probe's two runs, the whole-city lens and meso alone, and sums each tier's vehicle-seconds in the line's cell of the links into a signal and upstream of it, by the next turn and by 5 s of that turn's cycle from its green.
type: report
location:
  - kind: file
    value: crates/game/examples/line-probe.rs
---

Run with `[SEED=n] cargo run --release -p game --example line-probe -- [minutes]`. "On the
links into a signal, from a gate and between signals, it sums each tier's vehicle-seconds in the
last of meso's cells, micro's by where its vehicles are along the link, by the way each vehicle
turns next, through or left, and by where its movement's line is in its cycle, in 5 s from the
start of its green ... and the same upstream of the line's cell, meso's vehicles reaching speed,
bound for no movement yet, shared among the movements by the link's turn shares. ... A probe;
output is evidence about the engine, never about cities."

At c1254be the cycle is 90 s, the through and right movements green 25 s and the left 39 s,
each with 5 s of amber; green and amber are taken as the first 30 s and 44 s from green. Over
10 minutes with SEED 1 to 12, meso less micro, in seconds a vehicle that entered, the mean and
the least and most by seed:

- Between signals, through or right: in the line's cell during green and amber −0.97 (−1.08 to
  −0.85), in its first 5 s −0.72 (−0.77 to −0.65), during red +4.23 (3.37 to 5.08); upstream of
  it during green and amber −0.26 (−0.57 to 0.04), during red −2.33 (−2.86 to −1.60); the whole
  link during green and amber −1.23 (−1.64 to −0.87), during red +1.89 (1.16 to 3.48).
- Between signals, left: in the line's cell during green and amber −0.63 (−0.82 to −0.48),
  during red +1.06 (0.32 to 1.54); upstream during red −0.31 (−0.60 to −0.01); the whole link
  during green and amber −0.99 (−1.47 to −0.63), during red +0.75 (−0.28 to 1.53).
- From a gate, through or right: in the line's cell during green and amber −0.49 (−0.58 to
  −0.37), during red +1.53 (0.81 to 2.13); upstream during red −1.81 (−2.14 to −1.45); the whole
  link during green and amber −0.98 (−1.20 to −0.72), during red −0.28 (−1.22 to 0.60).
- From a gate, left: the whole link during green and amber −0.77 (−1.02 to −0.35), during red
  −0.48 (−1.32 to 0.17).

On the game's seed over 30 minutes between signals, through or right: in the line's cell −1.07
during green and amber and +5.04 during red, upstream −0.35 and −1.96, the whole link −1.42 and
+3.08. Micro's vehicles are split by the next link of their own routes and meso's by its
movements, so the two tiers' shares through and left need not be the same. Its output is
evidence about the engine, never about cities.
