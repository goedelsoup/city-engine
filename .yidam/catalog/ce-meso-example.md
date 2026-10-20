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
At 2813fda the example runs the game's lens with the whole city in view against meso alone,
both from 08:00, "the busiest hour of start-time shares dft-nts-2025/all_purposes (gameplay
default)", with the trips the trip distribution gives. Both entered 1,200 by minute 10, a steady
flow on both. Vehicles in the city from minute 3 ran 196–231 on the lens and 213.0–272.9 on
meso; by minute 10 the lens had let out 970, meso 927.1. Neither had a vehicle waiting at the
edge. It closed with "time in the city: micro 96.5 s, meso 110.3 s a vehicle; meso's densest
cell 100% of jam". Meso held more on every approach, not on one jammed link. With meso's offer
from a cell taken as each movement's own vehicles, up to its lanes' capacity, rather than the
cell's demand shared among its movements, meso fell to 103.6 s; that change was a probe, run and
reverted, and is not the engine's.
At 7294455, with lane groups on meso, both tiers entered 1,200 by minute 10 and neither had a
vehicle waiting at the edge. Vehicles in the city from minute 3 ran 195–230 on the lens and
208.7–242.1 on meso; by minute 10 the lens had let out 970, meso 957.9. It closed with "time
in the city: micro 96.5 s, meso 103.0 s a vehicle; meso's densest cell 100% of jam", where at
2813fda meso took 110.3 s. With meso letting through every amber, as a probe run and reverted,
meso took 99.1 s, and with half of each amber 100.6 s; neither is the engine's.
At 6492e4f, with meso using the amber by micro's stop decision and macro pricing it, both tiers
entered 1,200 by minute 10 and neither had a vehicle waiting at the edge. Vehicles in the city
from minute 3 ran 188–223 on the lens and 201.6–233.2 on meso; by minute 10 the lens had let out
978, meso 966.8. It closed with "time in the city: micro 95.0 s, meso 99.4 s a vehicle; meso's
densest cell 100% of jam". Micro's figure moved from 96.5 s because the assignment, pricing the
amber, routes the trips differently.
