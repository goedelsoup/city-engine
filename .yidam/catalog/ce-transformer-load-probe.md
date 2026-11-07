---
name: city-engine transformer load probe
description: An example that sums the units the starter city's transformers lose a year, each replaced new as it consumes one normal life, as trials sweep their steady load and spread it evenly about the gameplay default at a fixed mean, beside the sign civic-infrastructure's pack exports for peak-load aging on SAIDI.
type: report
location:
  - kind: file
    value: crates/game/examples/transformer-load-probe.rs
---

Run with `cargo run --release -p game --example transformer-load-probe`, read at commit bc49fce0.
Its output:

    civic-infrastructure's peak load aging effect on SAIDI: Increase, tier Inference
    40 transformers, default load 0.85 of rating
    trial                              units a year hottest °C worn by 20 yr
    every unit at 0.6                        0.0340       75.1      0 of 40
    every unit at 0.7                        0.0877       82.6      0 of 40
    every unit at 0.8                        0.2383       91.0      0 of 40
    every unit at 0.85                       0.3989       95.5      0 of 40
    every unit at 0.9                        0.6730      100.1      0 of 40
    every unit at 1                          1.9480      110.0      0 of 40
    every unit at 1.1                        5.7135      121.0     40 of 40
    every unit at 1.2                       16.8198      132.8     40 of 40
    mean 0.85, spread evenly ±0.1            0.4775      104.6      0 of 40
    mean 0.85, spread evenly ±0.2            0.7738      114.8      5 of 40
    mean 0.85, spread evenly ±0.3            1.5267      125.7     10 of 40

The transformers are game::Game::transformers at the gameplay defaults, each with its own loss
ratio, and a trial changes only their loads. Units a year is the sum over the city of one over a
unit's years to consume one normal life, as if each is replaced new when it does; worn by 20 yr
counts units whose insulation has consumed one normal life by year 20. The spread trials give
the units loads evenly spaced over the default's 0.85 less to more the spread, in the order of
their lower link's id, so the city's mean load stays 0.85. Every load is a trial the level does
not set. At the same mean, a spread of 0.3 loses 1.5267 units a year where an even load loses
0.3989, since a unit's aging rises faster than its load. The effect is the pack's
peak-load-aging-raises-saidi, from the node
failure-mode/transformer-insulation-thermal-aging.yml, its span "consequence: Outage to all
customers served by the unit until it is replaced; replacement cost of the unit [inference].",
its tier inference. Its doc comment says the pack holds no restoration time and no customers
served by a unit, so the engine cannot form SAIDI from units lost and the probe stops there;
that the pack exports a sign and no magnitude, so nothing is fitted to it; and that the output is
evidence about the engine, never about cities.

Re-read at 9205b4d8, after game::Game::transformers came to rate each unit for its founding trip
ends (6ff5294b), the probe takes only the units serving trip ends and prints:

    civic-infrastructure's peak load aging effect on SAIDI: Increase, tier Inference
    24 transformers serving trip ends, default load 0.85 of rating
    trial                              units a year hottest °C worn by 20 yr
    every unit at 0.6                        0.0203       75.1      0 of 24
    every unit at 0.7                        0.0524       82.6      0 of 24
    every unit at 0.8                        0.1426       91.0      0 of 24
    every unit at 0.85                       0.2389       95.5      0 of 24
    every unit at 0.9                        0.4033      100.1      0 of 24
    every unit at 1                          1.1688      110.0      0 of 24
    every unit at 1.1                        3.4319      121.0     24 of 24
    every unit at 1.2                       10.1130      132.7     24 of 24
    mean 0.85, spread evenly ±0.1            0.2861      104.4      0 of 24
    mean 0.85, spread evenly ±0.2            0.4638      114.5      3 of 24
    mean 0.85, spread evenly ±0.3            0.9156      125.3      6 of 24

At an even 0.85 the 24 units lose 0.2389 units a year, and spread by 0.3 about it 0.9156; the 16
on streets meeting a gate carry nothing and are left out.
