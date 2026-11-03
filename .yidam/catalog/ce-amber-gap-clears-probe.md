---
name: city-engine amber-gap-clears probe
description: When the gap of micro's left-turner standing at the head first clears once the amber of its own line has come on
type: report
location:
  - kind: file
    value: crates/game/examples/amber-gap-clears-probe.rs
---

# city-engine amber-gap-clears probe

`crates/game/examples/amber-gap-clears-probe.rs`, in its own words: "When the gap of micro's left-turner standing at the head of its left turn clears, once the amber of its own line has come on, permissive with both crossings free, with micro's yield-on-amber trials off, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, micro alone. Left turns, their states, the ambers watched and their heads are the amber-head-window probe's. For each amber whose head stands below 2 m/s as it comes on, it follows that head while it is still the head and notes the seconds since the green's end at which both its yield margins are first clear: within the stop decision's δ, from δ to 3 s, from 3 s to the amber's end, in the all-red after it, or not by the all-red's end; or the head is gone first. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched, the ambers with a standing head a left turn, the head's mean distance to its line, and the share of those ambers in each class. A probe; output is evidence about the engine, never about cities."

At 3253095, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns, ambers with a standing head a left turn 5.20, its distance to its line 3.05 m
      within δ: 0.379
      δ to 3 s: 0.555
      3 s to the amber's end: 0.066
      in the all-red: 0.000
      not by the all-red's end: 0.000
      head gone first: 0.000
    between signals: 24 left turns, ambers with a standing head a left turn 7.92, its distance to its line 3.05 m
      within δ: 0.424
      δ to 3 s: 0.495
      3 s to the amber's end: 0.076
      in the all-red: 0.005
      not by the all-red's end: 0.001
      head gone first: 0.000
```

With the trials off, each left turn has 5.20 ambers a run from a gate with a head standing at its line as the amber comes on, 4.33 to 5.75 seed by seed, and 7.92 between signals, 7.25 to 8.83. The head stands 3.05 m short of its line on either kind of link. Its gap first clears within δ, 1.00 s, of the green's end in 0.379 and 0.424 of those ambers, 0.290 to 0.471 and 0.342 to 0.459 seed by seed. It first clears from δ to 3 s in 0.555 and 0.495, and from 3 s to the amber's end in 0.066 and 0.076. Between signals 0.005 clear in the all-red and 0.001 not by its end. From a gate none does either. No head is gone first.
