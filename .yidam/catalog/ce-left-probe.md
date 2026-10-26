---
name: city-engine left probe
description: An example that runs the starter city on the lens and on meso alone and follows each permissive left turn, what it serves on its arrow, permissive green and amber, its oncoming flow against Drew's capacity, and the vehicle-seconds each tier spends on it in each state.
type: report
location:
  - kind: file
    value: crates/game/examples/left-probe.rs
---

Run with `cargo run --release -p game --example left-probe`, read at commit 0454681, over
minutes 10 to 40 of the starter city from its busiest hour, on the game's seed. The city has 36
permissive left turns. Together they gave "micro 857 on arrows, 618 permissive, 42 on amber, 124
an hour permissive against Drew's 644 | meso 930.2, 599.8, 47.4, 120 against 665": in the
permissive green both tiers served about a fifth of Drew's capacity at the oncoming flow they
met. As each state began the turns held a mean of "micro 1.19, meso 1.26" vehicles at the
arrow and "micro 0.12, meso 0.08" at the permissive green. In the permissive green the tiers
spent "micro 7750, 538 of them standing, meso 4598" vehicle-seconds on the turns, and micro's
split by speed, below 1, 5, 10 and 15 m/s and above, as "[538.0, 896.0, 1613.0, 2643.0,
2061.0]". On the arrow the figures were "micro 3335, 686 of them standing, meso 1780", and at
red "micro 24194, 14333 of them standing, meso 25979". Vehicles bound for a left turn, on the
link before it, took "micro 36366, 35805 of them in the left-turn lane, meso 32759"
vehicle-seconds, of "micro 189155, meso 183062" in all. Meso charges its start-up lag on the
link a movement goes on to, so its vehicle-seconds on a turn read low against micro's. Its
output is evidence about the engine, never about cities.

Run at 9a634cc over minutes 10 to 40, meso's vehicle-seconds in all rose from 187,379 to
187,601 with the giving-way charge, and those on a turn in its permissive green stayed 4,567
against micro's 7,974. Its output is evidence about the engine, never about cities.
