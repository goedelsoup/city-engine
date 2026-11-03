---
name: city-engine amber-trial-sends probe
description: What micro's yield-on-amber trials do to its left turn's sends in the amber of its own line
type: report
location:
  - kind: file
    value: crates/game/examples/amber-trial-sends-probe.rs
---

# city-engine amber-trial-sends probe

`crates/game/examples/amber-trial-sends-probe.rs`, in its own words: "What each tier's left turn sends in the amber of its own line, permissive with both crossings free, against the green before it, with micro's yield-on-amber trials off and on, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. The plans are both trials off; yield on amber; and yield on amber kept to vehicles that could still stop. Left turns, their states and each tier's sends in them are the left-amber-sends probe's; meso's are the same under every plan, as the trials touch only micro. Micro's log gives its conflicts under 1 s of post-encroachment time and its crossings of a line on red over the run. It prints, for each seed and on the mean over them, by plan, those conflicts and crossings on red and, by the kind of link, the left turns watched and, for each tier, the seconds a left turn spends in each state over the run, the sends a left turn in each, and the sends a minute of each. A probe; output is evidence about the engine, never about cities."

At 85ac981, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off: micro conflicts under 1 s 0.1, crossings on red 0.0
    from a gate: 12 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 79.83, sends a minute 8.55
        permissive, crossing in use: seconds a left turn 562, sends a left turn 0.32, sends a minute 0.03
        permissive, crossings free, green: seconds a left turn 448, sends a left turn 25.49, sends a minute 3.42
        permissive, crossings free, amber: seconds a left turn 190, sends a left turn 4.48, sends a minute 1.41
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 74.61, sends a minute 7.99
        permissive, crossing in use: seconds a left turn 579, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free, green: seconds a left turn 432, sends a left turn 26.34, sends a minute 3.66
        permissive, crossings free, amber: seconds a left turn 189, sends a left turn 9.27, sends a minute 2.94
    between signals: 24 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 75.97, sends a minute 8.14
        permissive, crossing in use: seconds a left turn 546, sends a left turn 0.11, sends a minute 0.01
        permissive, crossings free, green: seconds a left turn 461, sends a left turn 17.35, sends a minute 2.26
        permissive, crossings free, amber: seconds a left turn 193, sends a left turn 2.05, sends a minute 0.64
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 71.76, sends a minute 7.69
        permissive, crossing in use: seconds a left turn 561, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free, green: seconds a left turn 447, sends a left turn 22.91, sends a minute 3.08
        permissive, crossings free, amber: seconds a left turn 192, sends a left turn 6.19, sends a minute 1.93
   yield on amber: micro conflicts under 1 s 34.2, crossings on red 53.5
    from a gate: 12 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 2.67, sends a minute 0.09
        arrow: seconds a left turn 560, sends a left turn 72.54, sends a minute 7.77
        permissive, crossing in use: seconds a left turn 562, sends a left turn 0.35, sends a minute 0.04
        permissive, crossings free, green: seconds a left turn 448, sends a left turn 24.41, sends a minute 3.27
        permissive, crossings free, amber: seconds a left turn 190, sends a left turn 9.92, sends a minute 3.13
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 74.61, sends a minute 7.99
        permissive, crossing in use: seconds a left turn 579, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free, green: seconds a left turn 432, sends a left turn 26.34, sends a minute 3.66
        permissive, crossings free, amber: seconds a left turn 189, sends a left turn 9.27, sends a minute 2.94
    between signals: 24 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.95, sends a minute 0.03
        arrow: seconds a left turn 560, sends a left turn 72.37, sends a minute 7.75
        permissive, crossing in use: seconds a left turn 546, sends a left turn 0.11, sends a minute 0.01
        permissive, crossings free, green: seconds a left turn 461, sends a left turn 16.71, sends a minute 2.17
        permissive, crossings free, amber: seconds a left turn 193, sends a left turn 6.77, sends a minute 2.11
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 71.76, sends a minute 7.69
        permissive, crossing in use: seconds a left turn 561, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free, green: seconds a left turn 447, sends a left turn 22.91, sends a minute 3.08
        permissive, crossings free, amber: seconds a left turn 192, sends a left turn 6.19, sends a minute 1.93
   yield on amber, stoppable: micro conflicts under 1 s 0.2, crossings on red 0.0
    from a gate: 12 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 79.32, sends a minute 8.50
        permissive, crossing in use: seconds a left turn 562, sends a left turn 0.34, sends a minute 0.04
        permissive, crossings free, green: seconds a left turn 448, sends a left turn 25.44, sends a minute 3.41
        permissive, crossings free, amber: seconds a left turn 190, sends a left turn 4.47, sends a minute 1.41
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 74.61, sends a minute 7.99
        permissive, crossing in use: seconds a left turn 579, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free, green: seconds a left turn 432, sends a left turn 26.34, sends a minute 3.66
        permissive, crossings free, amber: seconds a left turn 189, sends a left turn 9.27, sends a minute 2.94
    between signals: 24 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 76.31, sends a minute 8.18
        permissive, crossing in use: seconds a left turn 546, sends a left turn 0.09, sends a minute 0.01
        permissive, crossings free, green: seconds a left turn 461, sends a left turn 17.16, sends a minute 2.23
        permissive, crossings free, amber: seconds a left turn 193, sends a left turn 2.31, sends a minute 0.72
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 71.76, sends a minute 7.69
        permissive, crossing in use: seconds a left turn 561, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free, green: seconds a left turn 447, sends a left turn 22.91, sends a minute 3.08
        permissive, crossings free, amber: seconds a left turn 192, sends a left turn 6.19, sends a minute 1.93
```

With both trials off, micro's left turn sends 4.48 left-turners a left turn over the hour in its own amber from a gate and 2.05 between signals, 4.08 to 5.33 and 1.88 to 2.21 seed by seed, against meso's 9.27 and 6.19, which no plan touches. Micro's log holds 0.1 conflicts under 1 s on the mean, 0 to 1 seed by seed, and no crossing on red.

With yield on amber, micro's sends in that amber are 9.92 and 6.77, 8.67 to 11.17 and 6.00 to 7.17 seed by seed. It also sends 2.67 and 0.95 a left turn on red, where with the trials off it sends none. Its sends on the arrow fall from 79.83 to 72.54 and from 75.97 to 72.37, and on green from 25.49 to 24.41 and from 17.35 to 16.71. Its log holds 34.2 conflicts under 1 s, 28 to 44 seed by seed, and 53.5 crossings on red, 50 to 60.

With yield on amber kept to vehicles that could still stop, micro's sends in that amber are 4.47 and 2.31, 3.67 to 5.50 and 1.96 to 2.71 seed by seed. It sends none on red. Its log holds 0.2 conflicts under 1 s, 0 to 1 seed by seed, and no crossing on red.
