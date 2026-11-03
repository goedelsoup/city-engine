---
name: city-engine amber-reach-sends probe
description: What each tier's left turn sends in its own amber with micro's yield-on-amber trial judged while a vehicle could still reach its line
type: report
location:
  - kind: file
    value: crates/game/examples/amber-reach-sends-probe.rs
---

# city-engine amber-reach-sends probe

`crates/game/examples/amber-reach-sends-probe.rs`, in its own words: "What each tier's left turn sends in the amber of its own line, permissive with both crossings free, against the green before it, with micro's yield-on-amber trials off and on, judging for δ + v/(2a) kept stoppable or while a vehicle could still reach its line, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. The plans are the trials off; yield on amber kept to vehicles that could still stop; and yield on amber judged while a vehicle could still reach its line within the amber. Left turns, their states and each tier's sends in them are the left-amber-sends probe's; meso's are the same under every plan, as the trials touch only micro. Micro's log gives its conflicts under 1 s of post-encroachment time and its crossings of a line on red over the run. It prints, for each seed and on the mean over them, by plan, those conflicts and crossings on red and, by the kind of link, the left turns watched and, for each tier, the seconds a left turn spends in each state over the run, the sends a left turn in each, and the sends a minute of each. A probe; output is evidence about the engine, never about cities."

At cfe5f73, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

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
   yield on amber, to reach: micro conflicts under 1 s 1.4, crossings on red 6.6
    from a gate: 12 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.31, sends a minute 0.01
        arrow: seconds a left turn 560, sends a left turn 70.15, sends a minute 7.52
        permissive, crossing in use: seconds a left turn 562, sends a left turn 0.30, sends a minute 0.03
        permissive, crossings free, green: seconds a left turn 448, sends a left turn 24.12, sends a minute 3.23
        permissive, crossings free, amber: seconds a left turn 190, sends a left turn 15.40, sends a minute 4.86
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 74.61, sends a minute 7.99
        permissive, crossing in use: seconds a left turn 579, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free, green: seconds a left turn 432, sends a left turn 26.34, sends a minute 3.66
        permissive, crossings free, amber: seconds a left turn 189, sends a left turn 9.27, sends a minute 2.94
    between signals: 24 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.29, sends a minute 0.01
        arrow: seconds a left turn 560, sends a left turn 66.66, sends a minute 7.14
        permissive, crossing in use: seconds a left turn 546, sends a left turn 0.14, sends a minute 0.02
        permissive, crossings free, green: seconds a left turn 461, sends a left turn 16.10, sends a minute 2.09
        permissive, crossings free, amber: seconds a left turn 193, sends a left turn 14.21, sends a minute 4.42
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 71.76, sends a minute 7.69
        permissive, crossing in use: seconds a left turn 561, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free, green: seconds a left turn 447, sends a left turn 22.91, sends a minute 3.08
        permissive, crossings free, amber: seconds a left turn 192, sends a left turn 6.19, sends a minute 1.93
```

With yield on amber judged while a vehicle could still reach its line within the amber, micro's left turn sends 15.40 left-turners a left turn over the hour in its own amber from a gate and 14.21 between signals, 14.08 to 16.83 and 13.46 to 14.96 seed by seed. With the trials off it sends 4.48 and 2.05, and meso's sends 9.27 and 6.19. On its arrow micro's sends 70.15 and 66.66, against 79.83 and 75.97 with the trials off; on green, 24.12 and 16.10 against 25.49 and 17.35. On red it sends 0.31 and 0.29, against none. Its log holds 1.4 conflicts under 1 s, 0 to 3 seed by seed, and 6.6 crossings on red, 1 to 11. With the trials off those are 0.1 and none.

With yield on amber kept to vehicles that could still stop, the figures are as the amber-trial-sends probe gives them: 4.47 and 2.31 in that amber, 0.2 conflicts under 1 s and no crossing on red.

Summed over the five states printed, micro's left turn sends 110.12 a left turn from a gate and 95.48 between signals with the trials off, 109.57 and 95.87 kept stoppable, and 110.28 and 97.40 judged to reach. Meso's sends 110.22 and 100.86.
