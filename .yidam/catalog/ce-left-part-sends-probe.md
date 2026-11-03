---
name: city-engine left-part-sends-probe probe
description: What each tier's left turn sends in each state of its signal, red, arrow, and permissive with a crossing in use or free.
type: report
location:
  - kind: file
    value: crates/game/examples/left-part-sends-probe.rs
---

# city-engine left-part-sends-probe probe

`crates/game/examples/left-part-sends-probe.rs`, in its own words: "What each tier's left turn sends in each state of its signal, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Left turns, their states, red, arrow, and permissive with a crossing in use or with both free, each tier by its own state on its step, are the left-head probe's. Each tier's seconds in each state are summed over its steps, and its left-turners sent counted in the state of the step they go in, micro's as they cross on to the link the left turn goes to and meso's from its log. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched and, for each tier, the seconds a left turn spends in each state over the run, the sends a left turn in each, and the sends a minute of each. A probe; output is evidence about the engine, never about cities."

At 10ba862, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 79.83, sends a minute 8.55
        permissive, crossing in use: seconds a left turn 562, sends a left turn 0.32, sends a minute 0.03
        permissive, crossings free: seconds a left turn 638, sends a left turn 29.97, sends a minute 2.82
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 74.61, sends a minute 7.99
        permissive, crossing in use: seconds a left turn 579, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free: seconds a left turn 621, sends a left turn 35.61, sends a minute 3.44
    between signals: 24 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 75.97, sends a minute 8.14
        permissive, crossing in use: seconds a left turn 546, sends a left turn 0.11, sends a minute 0.01
        permissive, crossings free: seconds a left turn 654, sends a left turn 19.40, sends a minute 1.78
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 71.76, sends a minute 7.69
        permissive, crossing in use: seconds a left turn 561, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free: seconds a left turn 639, sends a left turn 29.11, sends a minute 2.73
```

As the level has it, over the hour each left turn spends 1840 s at red, 560 s on an arrow, and, by micro's own state, 562 s from a gate and 546 s between signals permissive with a crossing in use and 638 and 654 s with both free; by meso's, 579 and 561 s and 621 and 639 s. A left turn from a gate sends, on micro, 79.83 left-turners on its arrow, 0.32 permissive with a crossing in use and 29.97 with both free, 8.55, 0.03 and 2.82 a minute; on meso 74.61, 0.00 and 35.61, 7.99, 0.00 and 3.44 a minute. Between signals micro sends 75.97, 0.11 and 19.40, 8.14, 0.01 and 1.78 a minute; meso 71.76, 0.00 and 29.11, 7.69, 0.00 and 2.73 a minute. Seed by seed micro sends 8.18 to 8.93 a minute on the arrow from a gate and 7.95 to 8.45 between signals, and 2.70 to 2.96 and 1.65 to 1.88 a minute with both crossings free; meso's are the same on every seed. Over all states a left turn sends 110.12 an hour on micro and 110.22 on meso from a gate, and 95.48 and 100.87 between signals.
