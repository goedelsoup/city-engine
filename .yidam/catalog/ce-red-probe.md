---
name: city-engine red probe
description: An example that runs the starter city on the lens and on meso alone from its busiest hour and sets each movement's delay on both tiers, and micro's crossings that never stood, beside what the assignment charges it.
type: report
location:
  - kind: file
    value: crates/game/examples/red-probe.rs
---

Run with `cargo run --release -p game --example red-probe`, read at commit 712b3cc, over
minutes 10 to 40 of the starter city from its busiest hour, on the game's seed. Movements that
give way: "1823 micro crossings, 1925 meso; per micro crossing, charged 13.1 s, micro 18.3, meso
15.0; open 0.45 of the cycle on the mean". Signalled movements: "3981 micro crossings, 4083
meso; per micro crossing, charged 21.3 s, micro 25.6, meso 24.1; open 0.29 of the cycle on the
mean". In all, "micro: 0.368 of crossings never stood". Its output is evidence about the
engine, never about cities.

The same probe added to a91cbfb, before the assignment charged a wait at red, gave the
signalled movements micro 18.1 s and meso 17.0, those giving way 15.9 and 10.1, and 0.533 of
micro's crossings never stood, 0.540 of the signalled ones though they are open 0.29 of the
cycle. At d329f93, which charges each driver by when it crossed the line before, the signalled
movements were charged 22.1 s against micro 24.5 and meso 23.4, those giving way 13.2 against
19.7 and 14.5, and 0.387 never stood. Its output is evidence about the engine, never about
cities.
