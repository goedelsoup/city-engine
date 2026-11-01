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
bound for no movement yet, shared among the movements by the link's turn shares; and the
vehicles each tier sent over the line in each of those 5 s, micro's a vehicle seen on the link
one step and off it the next, in the bin it was in when last seen there, meso's by its
movements' log, with the seconds each spent on the link for each sent; and in each of the
green's first 20 s the vehicles each tier sent over a lane of the line in a green, over the
lanes of the movements and the greens begun in the run, beside the curve's capacity and the
rate at which a queue of micro's IDM set released standing s0 apart, its head at the line on
the free-start a, sends its cars over. ... A probe; output is evidence about the engine, never
about cities."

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

At 68d052a, over 10 minutes with SEED 1 to 12, the mean and the least and most by seed; meso's run
is the same on every seed. Between signals the through and right movements took 68.5% of what
micro sent over those lines (66.0% to 70.3%) and 68.3% of meso's, the left the rest; from a
gate 64.1% (60.5% to 67.3%) and 64.5%. Its seconds on the link for each vehicle sent, every
vehicle-second on the link over every vehicle sent from it, those still on it when the run
ends counted in the first and not the second alike for both tiers: between signals through or
right micro 35.20 (33.95 to 36.56), meso 35.00, meso less micro −0.20 (−1.56 to 1.05); left
micro 25.36, meso 24.10, −1.26 (−2.16 to −0.31); from a gate through or right micro 35.19,
meso 32.43, −2.76 (−3.59 to −2.13); left micro 26.99, meso 23.26, −3.73 (−5.07 to −2.43). Of
what each sent, the share in the green's first 5 s: between signals through or right micro
48.2% (46.2% to 50.8%), meso 59.5%; left 46.5% (44.7% to 48.3%) and 53.3%; from a gate through
or right 52.6% (50.1% to 56.2%) and 66.3%, left 42.0% (38.4% to 45.5%) and 47.2%. In its first
10 s: between signals through or right 63.6% (62.5% to 66.8%) and 70.4%. Meso sent 780 a run
through or right between signals, micro 763.8 (733 to 799). On the game's seed over 30 minutes
between signals through or right micro sent 2,644 at 33.14 s each, 1,264 in the first 5 s, and
meso 2,676 at 33.94, 1,601 in the first 5 s.

At 4c72805 the curve's capacity is 0.536 vehicles a lane a second, and the released queue sends
its cars over, by the second from its moving off, 1 0 0 1 0 0 1 0 1 1 0 1 0 1 0 1 1 0 1 0.
Over 10 minutes with SEED 1 to 12, vehicles sent a lane a green, micro's mean and its least and
most by seed against meso's: between signals through or right, in the green's first second
micro 0.000 on every seed, meso 0.28; in its second micro 0.449 (0.43 to 0.47), meso 0.23; in
its third micro 0.000, meso 0.20; in its first 5 s micro 0.728 (0.71 to 0.76), meso 0.93; in
its first 20 s micro 1.471 (1.40 to 1.53), meso 1.52. Between signals left: first second
0.000 against 0.36, second 0.594 (0.54 to 0.65) against 0.28, first 5 s 0.969 against 1.15,
first 20 s 1.364 against 1.42. From a gate through or right: first second 0.000 against 0.32,
second 0.467 against 0.26, first 5 s 0.801 against 1.03, first 20 s 1.359 against 1.40; left
0.000 against 0.35, 0.640 against 0.25, 1.074 against 1.21, 1.777 against 1.87. On the game's
seed over 30 minutes the same: micro 0.00 in the first second of every way and kind, 0.53 to
0.67 in the second.

Run again at eca0d98 with SEED 1 to 12 over 10 minutes, under the game's lag and under
HEADLAG=standing; micro's figures are the same under both. Between signals, through, meso sends
0.02 a lane a green in the green's first second under standing against 0.28 under the game's
lag, micro 0.000; 0.85 in the first 5 s against 0.93, micro 0.73; 1.45 in the first 20 s against
1.52, micro 1.40 to 1.53. Left, 0.10 against 0.36 in the first second. From a gate, through, 0.01
against 0.32. Seconds on the link for each vehicle sent, meso under standing against the game's
lag, micro: between signals through 35.59 against 35.00, 35.18; left 24.18 against 24.10,
25.36; from a gate through 33.64 against 32.43, 35.19; left 23.69 against 23.26, 26.99.
