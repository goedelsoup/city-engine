---
name: city-engine free-start probe
description: An example that runs the meso example's whole-city lens at the busiest hour and counts the vehicle-steps on a queue head's free start and the lane changes made from it, with or without the free start.
type: report
location:
  - kind: file
    value: crates/game/examples/free-probe.rs
---

Run with `[SEED=n] [NOFREE=1] cargo run --release -p game --example free-probe -- [minutes]`.
"NOFREE, if set, runs micro with no free start, every vehicle on its set's a. A probe; output
is evidence about the engine, never about cities."

At e7fd75d, over 10 minutes with SEED 1 to 12, the mean time in the city was 95.86 s a vehicle
(93.64 to 97.94), 55.6% of vehicle-steps on the free start, 11,016 lane changes, 6,534 of them
from the free start and 1,000 of those off it the step after. With NOFREE, 93.99 s (91.61 to
95.57) and 10,618 changes. So the free start cost 1.87 s a vehicle, 0.84 to 2.37 by seed.
The same probe built, uncommitted, at e412d84, before lane changes were judged by the set's a:
95.23 s (93.01 to 97.37), 55.4% on the free start, 253,491 changes, 240,592 from the free start
and 1,118 of those off it the step after; with NOFREE, 93.99 s, the same as at e7fd75d seed by
seed. So there the free start cost 1.23 s, 0.07 to 1.80 by seed. Its output is evidence about
the engine, never about cities.
