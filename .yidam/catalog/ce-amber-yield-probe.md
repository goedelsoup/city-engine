---
name: city-engine amber-yield probe
description: An example that counts each tier's left-turners waiting as an arrow begins in the starter city and sent on by 3 s bins of the seconds since it began, as the level has them and with micro's yield-on-amber trial on, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/amber-yield-probe.rs
---

# city-engine amber-yield probe

`crates/game/examples/amber-yield-probe.rs`, in its own words: "Each tier's left-turners waiting as their arrow begins and sent on by the seconds since it began, with the starter city's left turns as the level has them and with micro's yield-on-amber trial on, so a vehicle giving way judges a line early in its amber by its gap, on a link from a gate to a signal or between signals, over route seeds, from empty at the busiest hour over `minutes` of game time (default 60): for each plan and each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them, both built from the level, the trial set on the lens alone. A left turn is a movement with a signal from a link whose end is not at the city's edge on to the link to its left; its arrow begins each time its line's green begins, and the seconds since are read off its line's cycle. Micro's left-turners are the vehicles on the link bound for the link the left turn goes to, as their routes have them, counted on the lens's step the arrow begins and as they cross on to that link, put by the seconds since at that step; meso's are the left movement's vehicles on the link, read as meso steps into the arrow, and its sends from its log, put by the seconds since at the start of the step that sent them, as meso reads its lines then. It prints the cycle, the arrow, amber and all-red, and meso's step, and, for each plan, for each seed and on the mean over them, by the kind of link, the left turns watched, each tier's left-turners waiting as an arrow began and sent on a cycle for each left turn, and each tier's sends a cycle for each left turn in each 3 s since the arrow began up to 45 and beyond. A probe; output is evidence about the engine, never about cities."

At 787e7ab, over 60 minutes and route seeds 1 to 8, the cycle is 90 s, the left arrow 8 s, the amber 5 s and the all-red 1 s, and meso's step 1.00 s. The trial, `MicroSim::set_yield_on_amber` at 65e01e3, lets a vehicle on a lane that gives way judge a line in its amber by its gap for the first δ + v/(2a) seconds of the amber, on the run's stop decision, δ 1.00 s and a 3.07 m/s²; nothing else changes, and meso is the same in both plans. In the level's plan a left line is green from 0 to 39 s since its arrow began and amber from 39 to 44 s. The means over the seeds, as the probe prints them, each figure a left turn a cycle, the last bin 45 s and on:

```
as the level has them:
  mean:
    from a gate: 12 left turns; each a cycle, waiting as its arrow began micro 2.249, meso 1.815; sent on micro 2.753, meso 2.755
      micro sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.729 0.850 0.369 0.042 0.007 0.011 0.026 0.018 0.031 0.088 0.100 0.171 0.199 0.093 0.018 0.000
      meso sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.878 0.569 0.233 0.116 0.073 0.018 0.022 0.038 0.052 0.083 0.123 0.155 0.164 0.158 0.073 0.000
    between signals: 24 left turns; each a cycle, waiting as its arrow began micro 2.331, meso 1.888; sent on micro 2.387, meso 2.522
      micro sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.721 0.662 0.454 0.060 0.002 0.001 0.004 0.004 0.027 0.071 0.093 0.116 0.118 0.049 0.002 0.000
      meso sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.925 0.514 0.258 0.078 0.019 0.000 0.001 0.019 0.062 0.097 0.116 0.137 0.142 0.117 0.038 0.000
with yield on amber:
  mean:
    from a gate: 12 left turns; each a cycle, waiting as its arrow began micro 2.025, meso 1.815; sent on micro 2.747, meso 2.755
      micro sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.695 0.764 0.313 0.037 0.006 0.011 0.027 0.017 0.031 0.085 0.095 0.157 0.194 0.192 0.077 0.046
      meso sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.878 0.569 0.233 0.116 0.073 0.018 0.022 0.038 0.052 0.083 0.123 0.155 0.164 0.158 0.073 0.000
    between signals: 24 left turns; each a cycle, waiting as its arrow began micro 2.141, meso 1.888; sent on micro 2.423, meso 2.522
      micro sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.696 0.637 0.422 0.054 0.001 0.000 0.003 0.003 0.030 0.068 0.087 0.112 0.117 0.156 0.025 0.012
      meso sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.925 0.514 0.258 0.078 0.019 0.000 0.001 0.019 0.062 0.097 0.116 0.137 0.142 0.117 0.038 0.000
```

Micro's left-turners waiting as an arrow began less meso's, each left turn a cycle, with micro's range by seed (meso has no route seed), and sends summed over the bins of each span, micro / meso:

| | as the level has them, from a gate | with yield on amber, from a gate | as the level has them, between signals | with yield on amber, between signals |
|---|---|---|---|---|
| waiting, micro less meso | 0.434, 0.281 to 0.610 | 0.210, 0.120 to 0.318 | 0.443, 0.327 to 0.562 | 0.253, 0.128 to 0.384 |
| sent, 0 to 12 s | 1.990 / 1.796 | 1.809 / 1.796 | 1.897 / 1.775 | 1.809 / 1.775 |
| sent, 12 to 39 s | 0.651 / 0.728 | 0.623 / 0.728 | 0.436 / 0.593 | 0.421 / 0.593 |
| sent, 39 to 45 s | 0.111 / 0.231 | 0.269 / 0.231 | 0.051 / 0.155 | 0.181 / 0.155 |
| sent, 45 s and on | 0.000 / 0.000 | 0.046 / 0.000 | 0.000 / 0.000 | 0.012 / 0.000 |
| sent, 12 s and on | 0.762 / 0.959 | 0.938 / 0.959 | 0.487 / 0.748 | 0.614 / 0.748 |

With the trial, micro's sends from 45 s on range by seed from 0.037 to 0.052 from a gate and 0.009 to 0.016 between signals; a send is counted as the vehicle crosses on to the link the turn goes to.

Output is evidence about the engine, never about cities.
