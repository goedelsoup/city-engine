---
name: city-engine walk probe
description: An example that runs the starter city's walkers for a stretch of game time and prints how many came and went, how long crossings took, and how many started or ended against their signal.
type: report
location:
  - kind: file
    value: crates/game/examples/walk-probe.rs
---

Run with `cargo run --release -p game --example walk-probe`, read at commit e0e5656. It runs
"the starter city's walkers over its first `minutes` of game time (default 60), on the game's
pedestrian defaults, at the lens's top speed", and calls a crossing late "when it ends after its
green's amber and all-red, when the conflicting traffic is released; walkers and vehicles do not
see each other, so a late walker meets no one." Over 60 minutes it printed: "1452 walkers came
in, 1216 left, 236 on the walkway at the end, 261 at most"; "3786 crossings finished, 95991
walker-seconds waiting at a kerb"; "a crossing takes 16.0 s at the median, 21.5 at the 90th
percentile, 29.3 at the 99th"; "crossings over a minute: 4"; and "stepped off outside WALK: 0;
finished after the conflicting traffic's release: 27; longest crossing 348.9 s".

Before 915a287, when a walker pushed off its way still headed straight for its waypoint, the
same run printed 1430 in, 1109 left and 321 on the walkway, 3704 crossings, a 99th percentile of
40.3 s, 94 late and a longest crossing of 258.5 s. The longest at e0e5656 was walked on
crossing 33, from 778.99 s to 1127.90 s: the walker crossing it stood beside its start kerb, at
about (449.5, 189.1), for minutes, 0.3 to 0.5 m from a walker on the sidewalk heading east at
right angles to it, both moving under 1 m/s and turning back and forth. Before 915a287 the
longest crossing ended the same way, in the middle of the road: at 800 s its walker, heading
north, stood 0.38 m from one heading east, at about (449.8, 200.2). Replayed with those two
alone in an empty crowd on the pack's 1995 set, at the game's step, they crept about 1 m in
10 s. "A probe; output is evidence about the engine, never about cities or crowds."
