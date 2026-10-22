---
name: city-engine scale runs
description: The game crate's scale example timing the starter city's grid, made larger, against the multi-rate clocks' sizing targets.
type: report
location:
  - kind: file
    value: crates/game/examples/scale.rs
---

Run with `cargo run --release -p game --example scale -- [junctions [lens-blocks [warm-up
[minutes [demand]]]]]`, read at commit 1d2984c, on an Apple M4 Pro. The city is
starter-city.toml with its grid made `junctions` across and up, and each street's gate given
the sites of the first street on its side, times `demand`; so demand comes in at the edge
only and grows with the edge, not the area. It times building the city and one assignment,
then `warm-up` game minutes at speed 100 on meso alone, then `minutes` at speed 1 with the
camera on a box `lens-blocks` blocks across at the centre. Frames are 1/60 s; those that ran
an assignment are counted apart. Times vary by machine. Its output is evidence about the
engine, never about cities.

At 70 by 70 junctions, demand ×1: 280 gates, 238,000 dwellings beyond them, 19,880 links and
59,360 lanes, built and assigned in 159.9 s. One assignment of the busiest hour's 78,120
origin–destination pairs took 108.24 s, relative gap 9.6e-5 after 35 iterations (an earlier
run, 100.88 s). Over 20 game minutes at speed 100 on meso alone, frames took 61.65 ms on
average, 99th percentile 81.7 ms, worst 100.0 ms; the 4 that ran an assignment took 79.7 s on
average; 10,528 vehicles were in the city. Over 5 game minutes at speed 1 with a lens of 6,240
links, frames took 1.42 ms on average, 99th percentile 17.5 ms, worst 23.9 ms, with at most 330
vehicles on micro; the one assignment frame took 78.2 s. No game time was dropped.

At 30 by 30 junctions, 120 gates, 3,720 links and 11,040 lanes:

| Demand | Build | One assignment | Meso, speed 100, mean / 99th / worst | Lens | Micro, speed 1, mean / 99th / worst | Most on micro |
|---|---|---|---|---|---|---|
| ×1 | 3.0 s | 2.01 s, 9.5e-5 after 7 | — | 1,520 links | — | 372 |
| ×1.2 | 4.0 s | 3.55 s, 9.9e-5 after 13 | 9.88 / 13.0 / 14.9 ms | 3,480 links, the whole city | 5.53 / 28.9 / 123.0 ms | 3,658 |
| ×3 | 63.3 s | 45.44 s, 2.0e-4 after 200 | 10.72 / 13.1 / 16.1 ms | 3,480 links | 18.38 / 85.7 / 331.4 ms | 8,272 |
| ×6 | 93.5 s | 47.64 s, 4.4e-3 after 200 | 10.79 / 13.6 / 17.4 ms | 3,480 links | 36.44 / 161.0 / 677.9 ms | 15,396 |

At ×3 and ×6 the assignment stopped at the 200-iteration cap, not the gap. Frames that ran an
assignment took about 2.0 s at ×1.2, 31.6 s at ×3 and 46.8 s at ×6. The ×1 row is from an
earlier version of the example that did not split frames or take a 99th percentile. No game
time was dropped in any run.
