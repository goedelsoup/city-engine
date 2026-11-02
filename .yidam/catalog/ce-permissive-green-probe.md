---
name: city-engine permissive-green probe
description: An example that follows each tier's left turn through its green in the starter city, by 3 s bins of the seconds since its arrow began, counting oncoming vehicles, the gap-acceptance capacity at their flow, left-turners sent on and waiting, and the share of the time the crossing the turn goes over is in use, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/permissive-green-probe.rs
---

# city-engine permissive-green probe

`crates/game/examples/permissive-green-probe.rs`, in its own words: "Through each left turn's green, by the seconds since its arrow began, what each tier's left turn faces and sends, on a link from a gate to a signal or between signals, over route seeds, in the starter city as the level has it, from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn is a movement with a signal from a link whose end is not at the city's edge on to the link to its left that gives way, by meso's; its arrow begins each time its line's green begins, and the seconds since are read off its line's cycle and put in bins of 3 s up to 45 and one beyond. In each bin each tier counts the vehicles of the movements the left turn gives way to sent on, micro's as they cross on to the link they go to and meso's from its log, put by the seconds since at the start of meso's step, and its own left-turners sent on, as the protected-only probe counts them; and, held over time, its left-turners waiting, micro's the vehicles on the link bound for the link the left turn goes to and meso's the left movement's vehicles on the link, and the share of the time the crossing over the start of that link is in use, as micro's walkers set it, sampled at each meso step. The capacity meso's gap acceptance for the movement gives a stream is taken at each tier's mean oncoming flow in the bin, times the movement's lanes and the bin's seconds. It prints the cycle, the arrow, amber and all-red, meso's step and the gap acceptance, and, for each seed and on the mean over them, by the kind of link, each bin's oncoming vehicles, the capacity at them and left-turners sent on, each tier's, a cycle for each left turn, the mean left-turners waiting, each tier's, and the share of the time the crossing is in use. A probe; output is evidence about the engine, never about cities."

At e2f6a16, over 60 minutes and route seeds 1 to 8, the cycle is 90 s, the left arrow 8 s, the amber 5 s and the all-red 1 s, meso's step 1.00 s, and the gap acceptance's critical gap 4.50 s and turn headway 2.50 s. In the level's plan a left line is green from 0 to 39 s since its arrow began, its oncoming through line from 14 to 39 s, and both are amber from 39 to 44 s. The means over the seeds, as the probe prints them, each figure a left turn a cycle in a bin of 3 s, the last bin 45 s and on; "waiting" is the mean left-turners waiting over the bin's seconds, and "crossing in use" the share of them:

```
  mean:
    from a gate: 12 left turns; each a cycle, by seconds since the arrow began:
      micro oncoming: 0.000 0.000 0.000 0.000 0.000 1.146 0.901 0.268 0.720 0.434 0.578 0.581 0.558 0.328 0.027 0.000
      micro capacity at that: 1.200 1.200 1.200 1.200 1.200 0.357 0.486 0.918 0.553 0.754 0.647 0.657 0.690 0.862 1.166 18.000
      micro sent on: 0.729 0.850 0.369 0.042 0.007 0.011 0.026 0.018 0.031 0.088 0.100 0.171 0.199 0.093 0.018 0.000
      micro waiting: 1.882 1.132 0.713 0.572 0.631 0.739 0.816 0.869 0.920 0.999 0.988 0.927 0.832 0.801 0.828 1.565
      meso oncoming: 0.000 0.000 0.000 0.000 0.545 1.116 0.397 0.279 0.494 0.546 0.565 0.722 0.670 0.414 0.059 0.000
      meso capacity at that: 1.200 1.200 1.200 1.200 0.674 0.388 0.809 0.907 0.718 0.665 0.669 0.577 0.628 0.787 1.126 18.000
      meso sent on: 0.878 0.569 0.233 0.116 0.073 0.018 0.022 0.038 0.052 0.083 0.123 0.155 0.164 0.158 0.073 0.000
      meso waiting: 1.497 0.829 0.455 0.378 0.360 0.410 0.482 0.549 0.599 0.634 0.625 0.589 0.516 0.452 0.398 1.103
      crossing in use: 0.002 0.002 0.002 0.002 0.276 0.825 0.842 0.774 0.692 0.565 0.402 0.200 0.103 0.056 0.024 0.004
    between signals: 24 left turns; each a cycle, by seconds since the arrow began:
      micro oncoming: 0.000 0.000 0.000 0.000 0.000 1.334 0.550 0.257 0.524 0.413 0.482 0.568 0.663 0.381 0.052 0.000
      micro capacity at that: 1.200 1.200 1.200 1.200 1.200 0.283 0.692 0.925 0.702 0.786 0.724 0.663 0.610 0.809 1.135 18.000
      micro sent on: 0.721 0.662 0.454 0.060 0.002 0.001 0.004 0.004 0.027 0.071 0.093 0.116 0.118 0.049 0.002 0.000
      micro waiting: 1.953 1.188 0.647 0.419 0.404 0.630 0.872 0.951 0.990 1.036 0.980 0.898 0.807 0.736 0.734 1.541
      meso oncoming: 0.000 0.000 0.000 0.000 0.630 1.184 0.401 0.316 0.398 0.451 0.491 0.542 0.502 0.325 0.091 0.000
      meso capacity at that: 1.200 1.200 1.200 1.200 0.603 0.341 0.815 0.862 0.795 0.763 0.719 0.689 0.718 0.857 1.089 18.000
      meso sent on: 0.925 0.514 0.258 0.078 0.019 0.000 0.001 0.019 0.062 0.097 0.116 0.137 0.142 0.117 0.038 0.000
      meso waiting: 1.530 0.769 0.332 0.154 0.099 0.109 0.226 0.553 0.642 0.637 0.582 0.502 0.405 0.310 0.251 0.932
      crossing in use: 0.005 0.005 0.005 0.005 0.269 0.803 0.819 0.759 0.678 0.563 0.401 0.225 0.097 0.048 0.024 0.008
```

Left-turners sent on, summed over the bins of each span, each left turn a cycle, micro / meso, with micro's range by seed (meso has no route seed):

| span, s since the arrow began | from a gate | micro by seed | between signals | micro by seed |
|---|---|---|---|---|
| 0 to 12 | 1.990 / 1.796 | 1.899 to 2.081 | 1.897 / 1.775 | 1.854 to 1.968 |
| 12 to 21 | 0.044 / 0.113 | 0.035 to 0.053 | 0.007 / 0.020 | 0.003 to 0.013 |
| 15 to 21 | 0.037 / 0.040 | 0.031 to 0.042 | 0.005 / 0.001 | 0.000 to 0.008 |
| 21 to 36 | 0.408 / 0.451 | 0.376 to 0.432 | 0.311 / 0.431 | 0.286 to 0.337 |
| 36 to 39 | 0.199 / 0.164 | 0.188 to 0.212 | 0.118 / 0.142 | 0.106 to 0.127 |
| 39 to 45 | 0.111 / 0.231 | 0.102 to 0.133 | 0.051 / 0.155 | 0.047 to 0.055 |
| 12 and on | 0.762 / 0.959 | 0.728 to 0.806 | 0.487 / 0.748 | 0.452 to 0.515 |

The capacity at the mean oncoming flow, summed over the bins from 21 to 36 s, is 3.529 / 3.536 from a gate and 3.800 / 3.828 between signals. A bin's capacity is taken at the mean flow, whether the line is open or not, so it means nothing where the left line is red.

Output is evidence about the engine, never about cities.
