---
name: city-engine meso example
description: An example that loads the starter city on the micro and meso tiers from empty and prints them side by side each game minute.
type: report
location:
  - kind: file
    value: crates/game/examples/meso.rs
---

Run with `cargo run --release -p game --example meso`, read at commit db5ef7e, over ten game
minutes. It printed the meso curve, "the equilibrium of IDM set lankershim-2005-pooled-fit
(gameplay default): 1928 vehicles an hour a lane at 41.3 a km, jam at 125.3 a km". Vehicles in
the city from minute 2 ran 212–238 on micro and 197.9–229.9 on meso; by minute 10 micro had
entered 1,585 and let out 1,352, meso 1,524.5 and 1,314.5. Micro's sources each insert a vehicle
at their start, so its entries run about 60 ahead of meso's steady flow throughout. Neither
tier had a vehicle waiting at the edge. It closed with "time in the city: micro 75.4 s, meso
75.7 s a vehicle; meso's densest cell 100% of jam". Run for five minutes, the same figure was
68.4 s and 67.5 s. Its output is evidence about the engine, never about cities.
