---
name: city-engine surplus-split probe
description: An example that compares the mean vehicles micro and meso hold on each link into a signal, by the way they turn over its end, splitting micro's straight-on vehicles by whether they turn right at the next link's end and whether they are in the kerb lane.
type: report
location:
  - kind: file
    value: crates/game/examples/surplus-split-probe.rs
---

Run with `cargo run --release -p game --example surplus-split-probe -- [minutes]`, read at commit
7f679e7. "Before each of meso's steps, on each link from a gate to a signal and between signals,
meso's vehicles bound for each movement are summed by the way the movement turns, and micro's
vehicles on the link by the way each turns over its end; micro's straight-on vehicles are further
split by whether they turn right at the next link's end and whether they are in the kerb lane. It
prints the means over those steps, by the kind of link and for the links where micro holds the
most beyond meso." Meso is held for the crossings micro's walkers have in use, as the link probe
holds it.

At 7f679e7, on the game's defaults with walkers, over 60 minutes, 3600 samples; mean vehicles,
micro against meso:

| | micro | meso | left | straight on | of micro's, right next in the kerb lane / another lane / otherwise | right |
|---|---|---|---|---|---|---|
| 12 links from a gate, summed | 59.46 | 39.61 | 14.22 / 10.12 | 20.17 / 14.48 | 11.04 / 0.07 / 9.05 | 25.08 / 15.00 |
| 24 links between signals, summed | 113.61 | 94.98 | 27.12 / 16.86 | 30.05 / 29.48 | 8.60 / 0.24 / 21.20 | 56.44 / 48.64 |
| link 4, from a gate | 13.16 | 6.68 | 0.53 / 0.27 | 4.45 / 2.85 | 3.25 / 0.07 / 1.12 | 8.19 / 3.56 |
| link 41, between | 7.59 | 2.42 | 0.40 / 0.23 | 2.88 / 0.88 | 2.45 / 0.05 / 0.38 | 4.31 / 1.30 |
| link 1, between | 5.39 | 2.10 | 0.56 / 0.29 | 2.07 / 0.82 | 1.55 / 0.03 / 0.49 | 2.75 / 1.00 |
| link 21, between | 5.43 | 2.36 | 0.41 / 0.24 | 2.20 / 0.80 | 1.85 / 0.03 / 0.32 | 2.82 / 1.32 |
| link 40, from a gate | 5.85 | 2.90 | 2.05 / 1.45 | 2.31 / 0.77 | 1.72 / 0.00 / 0.59 | 1.49 / 0.68 |
| link 24, from a gate | 5.99 | 3.73 | 0.33 / 0.22 | 2.10 / 1.33 | 1.38 / 0.00 / 0.72 | 3.57 / 2.18 |
| link 20, from a gate | 5.10 | 3.18 | 3.11 / 1.95 | 1.05 / 0.80 | 0.49 / 0.00 / 0.57 | 0.93 / 0.42 |
| link 29, between | 3.85 | 2.37 | 0.50 / 0.31 | 1.40 / 0.88 | 0.98 / 0.04 / 0.38 | 1.95 / 1.18 |

The eight links are those where micro holds the most beyond meso, in that order.

Its output is evidence about the engine, never about cities.
