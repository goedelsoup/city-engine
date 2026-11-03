---
name: city-engine left-clear-head probe
description: Where and how fast micro's head left-turner stands when held with its gap clear, and its spells standing so, by route seed, from the city-engine left-clear-head probe
type: report
location:
  - kind: file
    value: crates/game/examples/left-clear-head-probe.rs
---

# city-engine left-clear-head probe

`crates/game/examples/left-clear-head-probe.rs`, in its own words: "Where and how fast micro's left-turner stands when held at the head of its left turn with its gap clear, in the permissive part of its green with both crossings free, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers. Left turns, their states, a left turn held at its head and what holds its head are the left-head-hold probe's. Where neither its gap nor its headway is short, each step is put by the head's distance from its line as the step begins, under 5 m, 5 m to 20 m, or 20 m or more, and by whether it is below 2 m/s. It prints, for each seed and on the mean over them, by the kind of link, the seconds a left turn spends held at its head with its gap clear, the cell length on the mean, the share in each class and its left-turners sent on a minute in each. A probe; output is evidence about the engine, never about cities."

At 7e41356, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns; cell length 20.0 m; seconds a left turn held at its head with its gap clear 73.5
      under 2 m, below 2 m/s: share 0.001; sends a minute 0.00
      under 2 m, 2 m/s or more: share 0.129; sends a minute 189.47
      2 to 8 m, below 2 m/s: share 0.473; sends a minute 0.00
      2 to 8 m, 2 m/s or more: share 0.221; sends a minute 0.00
      8 m or more, below 2 m/s: share 0.000; sends a minute 0.00
      8 m or more, 2 m/s or more: share 0.176; sends a minute 0.00
      spells standing within 8 m with the gap clear: 21.3 a left turn; mean 1.63 s; share 3 s or longer 0.258
    between signals: 24 left turns; cell length 20.0 m; seconds a left turn held at its head with its gap clear 69.3
      under 2 m, below 2 m/s: share 0.002; sends a minute 0.00
      under 2 m, 2 m/s or more: share 0.093; sends a minute 179.09
      2 to 8 m, below 2 m/s: share 0.614; sends a minute 0.00
      2 to 8 m, 2 m/s or more: share 0.179; sends a minute 0.00
      8 m or more, below 2 m/s: share 0.000; sends a minute 0.00
      8 m or more, 2 m/s or more: share 0.112; sends a minute 0.00
      spells standing within 8 m with the gap clear: 18.4 a left turn; mean 2.32 s; share 3 s or longer 0.435
```

Held at the head with its gap clear, permissive with both crossings free, micro's left-turner stands 2 m to 8 m from its line below 2 m/s for 0.473 of that time from a gate and 0.614 between signals. It moves at 2 m/s or more within 2 m of the line for 0.129 and 0.093 of that time, and almost all its sends come from there. It has 21.3 and 18.4 spells a left turn standing within 8 m with the gap clear, lasting 1.63 s and 2.32 s on the mean, 1.53 to 1.75 and 2.24 to 2.38 seed by seed. Of those spells, 0.258 and 0.435 last 3 s or longer.

A spell ends when its left-turner moves to 2 m/s or more, its gap or headway closes, or the part ends, so its length is not by itself the time to pull away. Every left turn watched has a cell length of 20.0 m.
