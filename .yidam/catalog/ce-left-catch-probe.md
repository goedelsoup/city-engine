---
name: city-engine left-catch-probe probe
description: Whether micro's left-turners that come on while their line is green go in that green, by the green left against their time to the line at v0.
type: report
location:
  - kind: file
    value: crates/game/examples/left-catch-probe.rs
---

# city-engine left-catch-probe probe

`crates/game/examples/left-catch-probe.rs`, in its own words: "Whether micro's left-turners that come on to the link to their left turn while its line is green go in that green, by how much green is left against the time they would take to reach the line at v0, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and their sends are the left-trials probe's, each timed from when it is first seen on the link bound for the left turn as the left-spread probe times it. For each that was first seen with the line of the link's pocket green, its margin is the green left then less its distance to the end of its lane over its own v0; it goes in that green if it crosses on to the link it goes to before that green and its amber are out. It prints, for each seed and over all of them, by the kind of link and the margin, below 0, 0 to 5 s, 5 to 15 s and 15 s or more, the sends, the share that went in that green, and the mean time on the link of those that went and those that did not. A probe; output is evidence about the engine, never about cities."

At 6fe684d, over 60 minutes and route seeds 1 to 8. Over all the seeds pooled, as the probe prints them:

```
  all seeds:
    from a gate:
      margin below 0 s: 1048 sends, share in that green 0.176; mean seconds on the link went 10.96, not 61.48
      margin 0 to 5 s: 782 sends, share in that green 0.577; mean seconds on the link went 11.65, not 71.78
      margin 5 to 15 s: 1164 sends, share in that green 0.646; mean seconds on the link went 16.01, not 81.30
      margin 15 s or more: 1564 sends, share in that green 0.701; mean seconds on the link went 24.38, not 92.16
    between signals:
      margin below 0 s: 424 sends, share in that green 0.134; mean seconds on the link went 6.61, not 59.31
      margin 0 to 5 s: 378 sends, share in that green 0.323; mean seconds on the link went 7.85, not 91.81
      margin 5 to 15 s: 2730 sends, share in that green 0.416; mean seconds on the link went 12.92, not 88.42
      margin 15 s or more: 3049 sends, share in that green 0.525; mean seconds on the link went 16.34, not 87.72
```

As the level has it, over all eight seeds, of micro's left-turners that came on to a link from a gate with the pocket's line green, those with a margin below 0 s, 1048 of them, go in that green 0.176 of the time; 0 to 5 s, 782, 0.577; 5 to 15 s, 1164, 0.646; and 15 s or more, 1564, 0.701. Between signals: below 0 s, 424, 0.134; 0 to 5 s, 378, 0.323; 5 to 15 s, 2730, 0.416; and 15 s or more, 3049, 0.525. Seed by seed, the share between signals runs 0.361 to 0.479 at 5 to 15 s and 0.490 to 0.547 at 15 s or more; from a gate 0.616 to 0.700 and 0.667 to 0.747. Of the 5779 between signals with a margin of 5 s or more, 0.474 go in that green, and of the 2728 from a gate, 0.678. Those that go spend a mean of 6.61 to 16.34 s on a link between signals by the margin, and those that do not 59.31 to 91.81 s; from a gate 10.96 to 24.38 s and 61.48 to 92.16 s.
