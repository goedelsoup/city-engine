---
name: city-engine amber-head-window probe
description: What micro's left-turner at the head of its left turn judges by as the amber of its own line comes on
type: report
location:
  - kind: file
    value: crates/game/examples/amber-head-window-probe.rs
---

# city-engine amber-head-window probe

`crates/game/examples/amber-head-window-probe.rs`, in its own words: "What micro's left-turner at the head of its left turn has to judge by when the amber of its own line comes on, permissive with both crossings free, with micro's yield-on-amber trials off and with yield on amber kept to vehicles that could still stop, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers, micro alone. Left turns and their states are the left-amber-sends probe's. An amber watched is one that comes on with the left turn in that state; its head is the left-turner nearest the line within meso's last cell, standing below 2 m/s or moving, or none. For a head, its time to judge is the δ + v/(2a) of the stop decision at its speed v as the amber comes on, and its gap is clear if both its yield margins are. It prints, for each seed and on the mean over them, by plan and by the kind of link, the left turns watched, the stop decision's δ and a, the ambers watched a left turn, and for each class of head their share, the head's mean speed and time to judge, the share with its gap clear as the amber comes on, the share whose head goes in that amber, and the left-turners sent in it an amber; and, for comparison, the mean over the left turns of meso's amber used by a queue leaving at the start of a green, which the trials do not touch. A probe; output is evidence about the engine, never about cities."

At fcae50b, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off:
    from a gate: 12 left turns, ambers watched a left turn 36.83, meso's amber used by a queue leaving 2.96 s
      no head: share 0.741, speed 0.00 m/s, time to judge 0.00 s, gap clear 0.000, head went 0.000, sent an amber 0.066
      head standing: share 0.141, speed 0.13 m/s, time to judge 1.02 s, gap clear 0.072, head went 0.000, sent an amber 0.000
      head moving: share 0.118, speed 8.36 m/s, time to judge 2.36 s, gap clear 0.645, head went 0.583, sent an amber 0.583
    between signals: 24 left turns, ambers watched a left turn 37.67, meso's amber used by a queue leaving 2.96 s
      no head: share 0.710, speed 0.00 m/s, time to judge 0.00 s, gap clear 0.000, head went 0.000, sent an amber 0.013
      head standing: share 0.210, speed 0.16 m/s, time to judge 1.03 s, gap clear 0.059, head went 0.008, sent an amber 0.008
      head moving: share 0.080, speed 5.16 m/s, time to judge 1.84 s, gap clear 0.605, head went 0.523, sent an amber 0.523
   yield on amber, stoppable:
    from a gate: 12 left turns, ambers watched a left turn 36.83, meso's amber used by a queue leaving 2.96 s
      no head: share 0.742, speed 0.00 m/s, time to judge 0.00 s, gap clear 0.000, head went 0.000, sent an amber 0.063
      head standing: share 0.141, speed 0.14 m/s, time to judge 1.02 s, gap clear 0.074, head went 0.010, sent an amber 0.010
      head moving: share 0.118, speed 8.42 m/s, time to judge 2.37 s, gap clear 0.639, head went 0.579, sent an amber 0.582
    between signals: 24 left turns, ambers watched a left turn 37.67, meso's amber used by a queue leaving 2.96 s
      no head: share 0.710, speed 0.00 m/s, time to judge 0.00 s, gap clear 0.000, head went 0.000, sent an amber 0.012
      head standing: share 0.210, speed 0.16 m/s, time to judge 1.03 s, gap clear 0.054, head went 0.030, sent an amber 0.030
      head moving: share 0.080, speed 5.14 m/s, time to judge 1.84 s, gap clear 0.613, head went 0.538, sent an amber 0.561
```

With both trials off, each left turn sees 36.83 ambers come on in that state from a gate and 37.67 between signals. In 0.741 and 0.710 of them no left-turner is within meso's last cell, 0.708 to 0.792 and 0.692 to 0.725 seed by seed. A head stands below 2 m/s in 0.141 and 0.210, and its time to judge is 1.02 and 1.03 s. Its gap is clear as the amber comes on in 0.072 and 0.059 of them, 0.029 to 0.145 and 0.046 to 0.080 seed by seed. It goes in that amber in none from a gate and 0.008 between signals. A head moves in 0.118 and 0.080, at 8.36 and 5.16 m/s, with 2.36 and 1.84 s to judge, and goes in that amber in 0.583 and 0.523. In an amber with no head, 0.066 and 0.013 left-turners are sent.

With yield on amber kept to vehicles that could still stop, the standing head goes in 0.010 and 0.030 of its ambers, 0 to 0.046 and 0.015 to 0.041 seed by seed. The rest is much as with the trials off.

Meso's amber used by a queue leaving at the start of a green is 2.96 s on the mean over the left turns, on either kind of link.
