---
name: city-engine zone VKT probe
description: An example that sweeps a charge on the starter city's office blocks from none to 4 1990 dollars, routes every hour's split trips to equilibrium, and prints the day's vehicle-kilometres on the links along the blocks and on the whole city, beside the sign travel-demand's pack exports for London's charge on vehicle-kilometres in its zone.
type: report
location:
  - kind: file
    value: crates/game/examples/zone-vkt-probe.rs
---

Run with `cargo run --release -p game --example zone-vkt-probe`, read at commit 4f8cd1cd. Its output:

    the office blocks [(2, 2), (3, 2), (2, 3)], 12 links along them; travel-demand's London zone VKT effect: Decrease
    charge  cross in  zone veh-km  city veh-km   zone change
       0.0      2384       4284.0      31752.4        +0.00%
       1.0      2339       4273.1      31723.6        -0.26%
       2.0      2292       4268.4      31693.8        -0.37%
       4.0      2195       4246.8      31631.4        -0.87%

The zone is the 12 links that run along the three blocks with each block on its right, their
kerbs. Each hour's trips are routed with game::route, the game's own assignment, and a link's
vehicle-kilometres are its flow over the hour times its length. Its doc comment says the game
charges only a trip from outside the blocks to inside them, so one driving through the zone or
between two blocks inside pays nothing, as London's charge would not have it; that the pack
exports a sign and no magnitude, so nothing is fitted to it; and that the output is evidence
about the engine, never about cities.

At e26546b9 the probe prints London's zone vehicle-km magnitude, -15%, 2003 against 2002, beside its
own, labelled as the corpus's. Nothing is fitted to it.
