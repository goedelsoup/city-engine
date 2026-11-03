---
name: city-engine left-loss-probe probe
description: Where on the link to their left turn micro's left-turners lose time moving, by distance from the line and whether the pocket's line is green.
type: report
location:
  - kind: file
    value: crates/game/examples/left-loss-probe.rs
---

# city-engine left-loss-probe probe

`crates/game/examples/left-loss-probe.rs`, in its own words: "Where on the link to their left turn micro's left-turners lose time moving, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and their sends are the left-trials probe's, moving at 0.1 m/s or more and losing 1 - v/v0 of each step against its own v0, as the left-move probe has it. Each step, each moving left-turner's seconds and loss are summed by how far its front is from the end of its lane, 60 m or more, 20 to 60 m or under 20 m, and by whether the line of the link's pocket is green. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched and sends, and the seconds a send moving and lost moving by distance and line. A probe; output is evidence about the engine, never about cities."

At 6a580a9, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate, 12 left turns: sent 1321.5; seconds a send lost moving 9.79
      line green, 60 m or more from the line: seconds a send moving 3.81, lost 0.79
      line green, 20 to 60 m: seconds a send moving 2.40, lost 1.42
      line green, under 20 m: seconds a send moving 3.46, lost 2.73
      line not green, 60 m or more from the line: seconds a send moving 5.02, lost 0.96
      line not green, 20 to 60 m: seconds a send moving 2.81, lost 1.76
      line not green, under 20 m: seconds a send moving 2.40, lost 2.13
    between signals, 24 left turns: sent 2291.5; seconds a send lost moving 12.39
      line green, 60 m or more from the line: seconds a send moving 2.26, lost 1.17
      line green, 20 to 60 m: seconds a send moving 3.36, lost 2.41
      line green, under 20 m: seconds a send moving 4.13, lost 3.33
      line not green, 60 m or more from the line: seconds a send moving 3.47, lost 1.42
      line not green, 20 to 60 m: seconds a send moving 3.25, lost 2.12
      line not green, under 20 m: seconds a send moving 2.18, lost 1.94
```

As the level has it, a send of micro's left-turners loses 9.79 s moving on the link from a gate and 12.39 s between signals, as the left-move probe has it. From a gate, with the pocket's line green, it loses 0.79 s 60 m or more from the line, 1.42 s from 20 to 60 m and 2.73 s under 20 m, and with it not green 0.96, 1.76 and 2.13 s; between signals with it green 1.17, 2.41 and 3.33 s, and not green 1.42, 2.12 and 1.94 s. Seed by seed, under 20 m with the line green it loses 2.56 to 2.86 s from a gate and 3.25 to 3.51 s between signals, and under 20 m with it not green 2.06 to 2.20 and 1.82 to 2.04 s. In all, 8.04 of the 9.79 s from a gate and 9.80 of the 12.39 s between signals are lost within 60 m of the line, and 4.94 and 6.91 s with the line green.
