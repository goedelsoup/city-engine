---
name: city-engine left-head-hold probe
description: What holds micro's head left-turner in the permissive part with both crossings free by its yield margins, with sends and slow shares, by route seed, from the city-engine left-head-hold probe
type: report
location:
  - kind: file
    value: crates/game/examples/left-head-hold-probe.rs
---

# city-engine left-head-hold probe

`crates/game/examples/left-head-hold-probe.rs`, in its own words: "What holds micro's left-turner at the head of its left turn in the permissive part of its green with both crossings free, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers. Left turns and their states are the left-part-sends probe's, by micro's own crossings, and a left turn is held at its head as the left-head-rate probe has it. Each step one is held in that part, its left-turner nearest the line, as the step begins, is put by micro's yield margins for its lane, distance and speed against its gap acceptance: with the first vehicle bound across reaching the point less than the critical gap after it would, the gap short; or else within the turn headway of the last to go, the headway short; or else neither; or on a lane that does not give way. Micro's own test also lets a vehicle go that can no longer stop, and judges the headway by the leader on the lane where one is nearer. It prints, for each seed and on the mean over them, by the kind of link, the seconds a left turn spends so held, the share in each class, its left-turners sent on a minute in each, and the share of each with the head below 2 m/s. A probe; output is evidence about the engine, never about cities."

At 7bd0ace, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns; seconds a left turn held at its head 185.5
      gap short: share 0.560; sends a minute 0.01; share below 2 m/s 0.847
      headway short: share 0.043; sends a minute 0.16; share below 2 m/s 0.102
      neither: share 0.396; sends a minute 24.44; share below 2 m/s 0.474
      lane does not give way: share 0.000; sends a minute 0.00; share below 2 m/s 0.000
    between signals: 24 left turns; seconds a left turn held at its head 169.3
      gap short: share 0.542; sends a minute 0.03; share below 2 m/s 0.827
      headway short: share 0.047; sends a minute 0.16; share below 2 m/s 0.086
      neither: share 0.410; sends a minute 16.73; share below 2 m/s 0.616
      lane does not give way: share 0.001; sends a minute 0.00; share below 2 m/s 0.622
```

Permissive with both crossings free, the shares of the time held at the head fall alike by link: the gap is short 0.560 of it from a gate and 0.542 between signals, the headway short 0.043 and 0.047, and neither short 0.396 and 0.410. Seed by seed, the gap is short 0.552 to 0.574 and 0.528 to 0.561 of it. Almost nothing is sent while the gap is short or the headway short. Where neither is short, the left turn sends 24.44 a minute from a gate (22.93 to 26.49 by seed) and 16.73 between signals (15.67 to 17.71). The head is below 2 m/s for 0.474 and 0.616 of that time.

A head counted where neither margin is short may still be held by what micro's own test adds: a leader nearer than the last to go, or no longer being able to stop. A head on a lane that does not give way is barely ever seen (0.001 of the time between signals).
