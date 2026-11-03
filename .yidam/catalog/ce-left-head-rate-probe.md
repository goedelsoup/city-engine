---
name: city-engine left-head-rate probe
description: What each tier's left turn sends in each state of its signal while a left-turner is held at its head and while not, by route seed, from the city-engine left-head-rate probe
type: report
location:
  - kind: file
    value: crates/game/examples/left-head-rate-probe.rs
---

# city-engine left-head-rate probe

`crates/game/examples/left-head-rate-probe.rs`, in its own words: "What each tier's left turn sends in each state of its signal while a left-turner waits at its head, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Left turns, their states and each tier's sends in them are the left-part-sends probe's. A tier's left turn is held at its head on a step when, as the step begins, it has one left-turner or more within the length of meso's last cell of the line: micro's on the link bound for the link the left turn goes to, and meso's the left movement's vehicles in its last cell. It prints, for each seed and on the mean over them, by the kind of link and for each tier, the seconds a left turn spends in each state, the share of them held at its head, and the sends a minute of each while held and while not. A probe; output is evidence about the engine, never about cities."

At 299e95e, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns
      micro:
        red: seconds a left turn 1840, share held at its head 0.593; sends a minute held 0.00, not 0.00
        arrow: seconds a left turn 560, share held at its head 0.288; sends a minute held 29.67, not 0.00
        permissive, crossing in use: seconds a left turn 562, share held at its head 0.336; sends a minute held 0.10, not 0.00
        permissive, crossings free: seconds a left turn 638, share held at its head 0.291; sends a minute held 9.68, not 0.00
      meso:
        red: seconds a left turn 1840, share held at its head 0.306; sends a minute held 0.00, not 0.00
        arrow: seconds a left turn 560, share held at its head 0.177; sends a minute held 22.99, not 4.77
        permissive, crossing in use: seconds a left turn 579, share held at its head 0.049; sends a minute held 0.00, not 0.00
        permissive, crossings free: seconds a left turn 621, share held at its head 0.032; sends a minute held 10.01, not 3.22
    between signals: 24 left turns
      micro:
        red: seconds a left turn 1840, share held at its head 0.517; sends a minute held 0.00, not 0.00
        arrow: seconds a left turn 560, share held at its head 0.295; sends a minute held 27.59, not 0.00
        permissive, crossing in use: seconds a left turn 546, share held at its head 0.250; sends a minute held 0.05, not 0.00
        permissive, crossings free: seconds a left turn 654, share held at its head 0.259; sends a minute held 6.87, not 0.00
      meso:
        red: seconds a left turn 1840, share held at its head 0.203; sends a minute held 0.00, not 0.00
        arrow: seconds a left turn 560, share held at its head 0.172; sends a minute held 25.04, not 4.08
        permissive, crossing in use: seconds a left turn 561, share held at its head 0.071; sends a minute held 0.00, not 0.00
        permissive, crossings free: seconds a left turn 639, share held at its head 0.042; sends a minute held 9.55, not 2.43
```

Permissive with both crossings free, micro's left turn has a left-turner held at its head for 0.291 of that time from a gate and 0.259 between signals, 0.251 to 0.312 seed by seed. While one is held it sends 9.68 a minute from a gate (9.17 to 10.73 by seed) and 6.87 between signals (6.25 to 7.40). Meso's has a whole vehicle of the left movement in its last cell for 0.032 and 0.042 of that time, and then sends 10.01 and 9.55 a minute. Unlike micro's, meso's also sends while it is not held, 3.22 and 2.43 a minute, because its last cell holds fractions of a vehicle. Its figures are the same on every seed. On the arrow, while held, micro sends 29.67 and 27.59 a minute against meso's 22.99 and 25.04.

The two tiers' "held" are not the same measure. Micro's counts whole vehicles. Meso's needs one whole vehicle's worth of a fluid in its last cell, so the shares held are not comparable across tiers, and only the rates while held are set side by side here.
