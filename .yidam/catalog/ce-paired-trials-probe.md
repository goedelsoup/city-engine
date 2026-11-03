---
name: city-engine paired-trials probe
description: An example that counts each tier's left-turners waiting as their arrow begins and sent on by the seconds since it began in the starter city, with micro's yield-on-amber trial off and on, each beside meso as it is and meso with the queue clearing first, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/paired-trials-probe.rs
---

# city-engine paired-trials probe

`crates/game/examples/paired-trials-probe.rs`, in its own words: "Each tier's left-turners waiting as their arrow begins and sent on by the seconds since it began, with micro's yield-on-amber trial off and on, and beside each lens two mesos, one as the level has it and one with the queue clearing first, so all four pairings of the two trials are watched, on a link from a gate to a signal or between signals, over route seeds, from empty at the busiest hour over `minutes` of game time (default 60): for each plan and each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and both mesos held for the crossings it has in use, each stepped as the link probe steps them, all built from the level, micro's trial set on the lens alone and meso's on the second meso alone. Left turns, arrows, left-turners and their sends are counted as the amber-yield probe counts them, each meso as that probe counts its one. It prints the cycle, the arrow, amber and all-red, and meso's step, and, for each plan, for each seed and on the mean over them, by the kind of link, the left turns watched, each tier's left-turners waiting as an arrow began and sent on a cycle for each left turn, and each tier's sends a cycle for each left turn in each 3 s since the arrow began up to 45 and beyond. A probe; output is evidence about the engine, never about cities."

At 461c24d, over 60 minutes and route seeds 1 to 8. The walkers and both mesos take no route seed, so the mesos' figures are the same on every seed and under both of micro's plans. The means over the seeds, as the probe prints them:

```
60 min; cycle 90 s, left arrow 8 s, amber 5 s, all-red 1 s; meso's step 1.00 s; each left turn's left-turners waiting as its arrow began and sent on a cycle:
micro as the level has it:
  mean:
    from a gate: 12 left turns; each a cycle, waiting as its arrow began micro 2.249, meso 1.815, clearing first 1.852; sent on micro 2.753, meso 2.755, clearing first 2.755
      micro sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.729 0.850 0.369 0.042 0.007 0.011 0.026 0.018 0.031 0.088 0.100 0.171 0.199 0.093 0.018 0.000
      meso sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.878 0.569 0.233 0.116 0.073 0.018 0.022 0.038 0.052 0.083 0.123 0.155 0.164 0.158 0.073 0.000
      meso clearing first sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.880 0.592 0.241 0.119 0.071 0.013 0.021 0.035 0.043 0.073 0.108 0.135 0.156 0.185 0.084 0.000
    between signals: 24 left turns; each a cycle, waiting as its arrow began micro 2.331, meso 1.888, clearing first 1.902; sent on micro 2.387, meso 2.522, clearing first 2.521
      micro sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.721 0.662 0.454 0.060 0.002 0.001 0.004 0.004 0.027 0.071 0.093 0.116 0.118 0.049 0.002 0.000
      meso sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.925 0.514 0.258 0.078 0.019 0.000 0.001 0.019 0.062 0.097 0.116 0.137 0.142 0.117 0.038 0.000
      meso clearing first sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.929 0.520 0.258 0.080 0.019 0.000 0.001 0.017 0.056 0.088 0.105 0.127 0.140 0.132 0.050 0.000
micro with yield on amber:
  mean:
    from a gate: 12 left turns; each a cycle, waiting as its arrow began micro 2.025, meso 1.815, clearing first 1.852; sent on micro 2.747, meso 2.755, clearing first 2.755
      micro sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.695 0.764 0.313 0.037 0.006 0.011 0.027 0.017 0.031 0.085 0.095 0.157 0.194 0.192 0.077 0.046
      meso sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.878 0.569 0.233 0.116 0.073 0.018 0.022 0.038 0.052 0.083 0.123 0.155 0.164 0.158 0.073 0.000
      meso clearing first sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.880 0.592 0.241 0.119 0.071 0.013 0.021 0.035 0.043 0.073 0.108 0.135 0.156 0.185 0.084 0.000
    between signals: 24 left turns; each a cycle, waiting as its arrow began micro 2.141, meso 1.888, clearing first 1.902; sent on micro 2.423, meso 2.522, clearing first 2.521
      micro sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.696 0.637 0.422 0.054 0.001 0.000 0.003 0.003 0.030 0.068 0.087 0.112 0.117 0.156 0.025 0.012
      meso sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.925 0.514 0.258 0.078 0.019 0.000 0.001 0.019 0.062 0.097 0.116 0.137 0.142 0.117 0.038 0.000
      meso clearing first sent on by seconds since the arrow began, 0-3 to 42-45 and 45 or more: 0.929 0.520 0.258 0.080 0.019 0.000 0.001 0.017 0.056 0.088 0.105 0.127 0.140 0.132 0.050 0.000
```

Micro's left-turners waiting as an arrow begins less meso's, each left turn a cycle, from the means:

| | from a gate | between signals |
|---|---|---|
| neither trial | 2.249 − 1.815 = 0.434 | 2.331 − 1.888 = 0.443 |
| meso clearing first alone | 2.249 − 1.852 = 0.397 | 2.331 − 1.902 = 0.429 |
| micro yield on amber alone | 2.025 − 1.815 = 0.210 | 2.141 − 1.888 = 0.253 |
| both | 2.025 − 1.852 = 0.173 | 2.141 − 1.902 = 0.239 |

Left-turners sent on a cycle, each left turn, from a gate micro 2.753 and 2.747 under its two plans against meso's 2.755 either way; between signals micro 2.387 and 2.423 against meso's 2.522 and 2.521.
