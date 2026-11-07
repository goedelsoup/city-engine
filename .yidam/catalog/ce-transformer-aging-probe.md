---
name: city-engine transformer aging probe
description: An example that places the starter city's transformers as the game does and prints how hot they run and how fast their insulation ages by IEEE C57.91, with a sweep of the steady load.
type: report
location:
  - kind: file
    value: crates/game/examples/transformer-aging-probe.rs
---

Run with `cargo run --release -p game --example transformer-aging-probe`, read at commit
f039593. It places one transformer serving each block (Game::transformers), each at the steady
0.85 of rating of a gameplay default, at the pack's 30 °C reference ambient, with its own R drawn
uniformly over the pack's range, and prints the city's spread of hottest-spot temperature, F_AA
and years to one normal life, then sweeps the load from 0.5 to 1.3 at both ends of R's range.
The load and the draw are gameplay defaults; the rises, exponents and aging constants are
civic-infrastructure's. Nothing is fitted. It printed:

    wayback-20260115191652-https-arxiv-org-pdf-1805-00630 and wayback-20241228130443-http-arxiv-org-pdf-1807-03225: 24 transformers at 0.85 of rating, 30 °C ambient; R from 2.67 to 3.57; normal life 20.53 yr at 110 °C
    the city: hottest spot 94.8 to 95.5 °C, F_AA 0.198 to 0.213, one normal life in 96 to 104 yr
    load   hottest spot °C (R 2.67 | 3.57)   F_AA        years to one normal life
    0.50     68.5 |   66.2                0.009 |   0.006     2390.2 |   3212.1
    0.60     75.2 |   73.3                0.020 |   0.016     1031.9 |   1304.0
    0.70     82.7 |   81.3                0.050 |   0.042      414.5 |    492.4
    0.80     91.1 |   90.1                0.130 |   0.116      157.6 |    176.3
    0.85     95.5 |   94.8                0.215 |   0.197       95.7 |    104.0
    0.90    100.2 |   99.7                0.356 |   0.337       57.6 |     60.9
    1.00    110.0 |  110.0                1.000 |   1.000       20.5 |     20.5
    1.10    120.5 |  121.0                2.850 |   2.998        7.2 |      6.8
    1.20    131.7 |  132.8                8.167 |   9.006        2.5 |      2.3
    1.30    143.5 |  145.1               23.359 |  26.890        0.9 |      0.8

At rated load every transformer reaches 110 °C and ages at the normal rate whatever its R, as
C57.91 is built to. At the default's 0.85 its insulation lasts about five normal lives, and at
1.3 under one year; the load default moves the life by more than three orders of magnitude over
the sweep.

Run at 2fce6f36, on the bigger grid, it printed "40 transformers at 0.85 of rating" and "the
city: hottest spot 94.8 to 95.5 °C, F_AA 0.198 to 0.214, one normal life in 96 to 104 yr", and
the same sweep as before: the city's draws of R span the same range.

Run at 9205b4d8, after game::Game::transformers came to rate each unit for its founding trip ends
and to load a unit serving none at nothing, the probe takes only the units serving trip ends and
printed "24 transformers serving trip ends at 0.85 of rating" and "the city: hottest spot 94.8 to
95.5 °C, F_AA 0.198 to 0.214, one normal life in 96 to 104 yr", and the same sweep as before.
