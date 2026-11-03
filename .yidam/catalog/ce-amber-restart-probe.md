---
name: city-engine amber-restart probe
description: What becomes of micro's left-turner standing at the head as the amber of its own line comes on
type: report
location:
  - kind: file
    value: crates/game/examples/amber-restart-probe.rs
---

# city-engine amber-restart probe

`crates/game/examples/amber-restart-probe.rs`, in its own words: "What becomes of micro's left-turner standing at the head of its left turn as the amber of its own line comes on, permissive with both crossings free, with micro's yield-on-amber trials off and with yield on amber kept to vehicles that could still stop, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers, micro alone. Left turns, their states, the ambers watched and their heads are the amber-head-window probe's. For each amber whose head stands below 2 m/s as it comes on, it follows that head while it is still the head, until it leaves its link or the all-red after the amber ends: it goes on to its left turn's link in the amber or after it; it starts, reaching 0.5 m/s, and stands again below 0.1 m/s; it starts and is still moving; or it never starts. It prints, for each seed and on the mean over them, by plan and by the kind of link, the left turns watched, the ambers with a standing head a left turn, and the share of those ambers in each class, with, for heads that start and stand again, their mean top speed and the mean seconds since the green's end at which they stood again. A probe; output is evidence about the engine, never about cities."

At cadd476, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off:
    from a gate: 12 left turns, ambers with a standing head a left turn 5.20
      goes in the amber: 0.000
      goes after the amber: 0.000
      starts and stands again: 0.090
      starts and is still moving: 0.000
      never starts: 0.910
      gone otherwise: 0.000
      starts and stands again: top speed 1.24 m/s, stands again 1.14 s after the green's end
    between signals: 24 left turns, ambers with a standing head a left turn 7.92
      goes in the amber: 0.008
      goes after the amber: 0.000
      starts and stands again: 0.120
      starts and is still moving: 0.000
      never starts: 0.872
      gone otherwise: 0.000
      starts and stands again: top speed 1.23 m/s, stands again 1.61 s after the green's end
   yield on amber, stoppable:
    from a gate: 12 left turns, ambers with a standing head a left turn 5.19
      goes in the amber: 0.010
      goes after the amber: 0.000
      starts and stands again: 0.436
      starts and is still moving: 0.000
      never starts: 0.554
      gone otherwise: 0.000
      starts and stands again: top speed 1.50 m/s, stands again 1.14 s after the green's end
    between signals: 24 left turns, ambers with a standing head a left turn 7.93
      goes in the amber: 0.030
      goes after the amber: 0.000
      starts and stands again: 0.428
      starts and is still moving: 0.000
      never starts: 0.542
      gone otherwise: 0.000
      starts and stands again: top speed 1.47 m/s, stands again 1.18 s after the green's end
```

With the trials off, of the ambers with a head standing as they come on, 5.20 a left turn from a gate and 7.92 between signals, the head never starts in 0.910 and 0.872, 0.839 to 0.957 and 0.836 to 0.895 seed by seed. It starts and stands again in 0.090 and 0.120, at a top speed of 1.24 and 1.23 m/s, standing again 1.14 and 1.61 s after the green's end. It goes in the amber in none and 0.008.

With yield on amber kept to vehicles that could still stop, the head starts and stands again in 0.436 and 0.428, 0.354 to 0.507 and 0.351 to 0.489 seed by seed. Its top speed is 1.50 and 1.47 m/s, and it stands again 1.14 and 1.18 s after the green's end. It never starts in 0.554 and 0.542, and goes in the amber in 0.010 and 0.030. On either plan none goes after the amber, none is still moving at the all-red's end, and none is gone otherwise.
