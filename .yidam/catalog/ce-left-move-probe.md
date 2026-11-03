---
name: city-engine left-move-probe probe
description: How micro's left-turners spend their moving time on the link to their left turn: by speed against v0, at v0 and lost, and their stops.
type: report
location:
  - kind: file
    value: crates/game/examples/left-move-probe.rs
---

# city-engine left-move-probe probe

`crates/game/examples/left-move-probe.rs`, in its own words: "How micro's left-turners spend their moving time on the link to their left turn, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and their sends are the left-trials probe's. Each step, each left-turner's seconds are summed standing below 0.1 m/s and moving otherwise; its moving seconds are split by its speed against its own v0, below a quarter of it, a quarter to three quarters, and three quarters or more, and into what it would take at v0 to drive as far, v/v0 over the step, and the rest, its loss moving; and each time it stands after moving on the link is counted a stop. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched and sends, and the seconds a send standing, moving in each band, moving at v0 and lost moving, and its stops. A probe; output is evidence about the engine, never about cities."

At 6dede28, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate, 12 left turns: sent 1321.5; seconds a send standing 20.56, stops a send 0.804
      moving below a quarter of v0: seconds a send 6.36
      moving a quarter to three quarters: seconds a send 6.52
      moving three quarters or more: seconds a send 7.02
      moving all: seconds a send 19.90, at v0 10.10, lost 9.79
    between signals, 24 left turns: sent 2291.5; seconds a send standing 27.05, stops a send 0.868
      moving below a quarter of v0: seconds a send 8.04
      moving a quarter to three quarters: seconds a send 10.04
      moving three quarters or more: seconds a send 0.58
      moving all: seconds a send 18.66, at v0 6.26, lost 12.39
```

As the level has it, a send of micro's left-turners stands 20.56 s on the link from a gate and 27.05 s between signals, and moves 19.90 and 18.66 s. From a gate it moves 6.36 s below a quarter of its v0, 6.52 s from a quarter to three quarters and 7.02 s at three quarters or more; between signals 8.04, 10.04 and 0.58 s, 0.56 to 0.61 s seed by seed at three quarters or more. Of its moving time, what it would take at v0 to drive as far is 10.10 s from a gate and 6.26 s between signals, 10.08 to 10.13 and 6.20 to 6.32 seed by seed, and the rest, lost moving, 9.79 and 12.39 s, 9.03 to 10.63 and 11.81 to 12.79 seed by seed. A send stops 0.804 times from a gate and 0.868 between signals after moving on the link, 0.735 to 0.882 and 0.821 to 0.902 seed by seed.
