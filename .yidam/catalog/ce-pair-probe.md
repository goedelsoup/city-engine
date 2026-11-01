---
name: city-engine pair probe
description: An example that runs the link probe's whole-city lens at the busiest hour and splits each micro lane change by whether it came within a third of a second of the vehicle's coming on to the link or of its last change, and how soon.
type: report
location:
  - kind: file
    value: crates/game/examples/pair-probe.rs
---

Run with `[SEED=n] cargo run --release -p game --example pair-probe -- [minutes]`. "Each change
is taken from micro's own record and split by whether it came within a third of a game second,
a frame of 1/60 s at the lens's top speed, of the vehicle's coming on to the link, of its last
change going back to the lane that change left, or of its last change going on the same way
... A probe; output is evidence about the engine, never about cities."

At e552128, over 10 minutes with SEED 1 to 12, micro made 939.5 lane changes a run (884 to
1,004), 543.2 for routes and 396.3 by MOBIL. Of those for routes, 376.1 (340 to 411) came
within a third of a second of the vehicle's coming on to the link, at the median 0.05 s after
it was first seen there on every seed, one step; 121.1 (106 to 135) within a third of a second
of its last change, going on the same way, every one from the middle lane of three into the
outermost, at the median 0.05 s after on every seed; 45.8 (36 to 55) later, at medians of 0.35
s to 30.60 s by seed and lanes; and 1.0 or fewer on a link it was not seen on. Of MOBIL's,
121.3 (107 to 146) within a third of a second of coming on to the link, at medians of 0.00 to
0.15 s; 13.1 (8 to 20) within a third of a second of its last change, going back, at medians
of 0.10 to 0.30 s; 260.9 (234 to 288) later, at medians of 1.90 to 6.55 s; and 1.5 or fewer on
a link it was not seen on. On the game's seed micro's own record held 965 changes, the same as
the link probe read after every step at 5ad1306. Its output is evidence about the engine, never
about cities.
