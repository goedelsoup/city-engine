---
name: city-engine mid-green stock probe
description: An example that puts each tier's left-turners on the link in the starter city by what they were doing, in 3 s bins of the seconds since the arrow from 12 to 39 s, with each tier's sends, micro's crossing use, and meso's vehicles on the link and in its last cell, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/mid-green-stock-probe.rs
---

# city-engine mid-green stock probe

`crates/game/examples/mid-green-stock-probe.rs`, in its own words: "Where each tier's left-turners are through the permissive green, by the seconds since the arrow began, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn is a movement with a signal from a link whose end is not at the city's edge on to the link to its left; its arrow begins each time its line's green begins, and the seconds since are read off its line's cycle, put in 3 s bins from 12 to 39 s. Each micro step, each vehicle on the link bound for the link the left turn goes to, as its route has it, is named by the first of: on a lane that does not lead on to it; named by micro's log as held for walkers; named by it as waiting to give way; moving, at or above 0.1 m/s, within 20 m of its lane's end or farther; or standing behind a vehicle bound elsewhere, behind one bound for the left turn, or with none ahead on its lane. Micro's sends are counted as its left-turners cross on to the link they go to, and its crossings of the left turn, the one over its link's end and the one over the start of the link it goes to, are read in use or free each step. Meso's left movement's vehicles on the link and in its last cell are read as it steps, its sends from its log, both put by the seconds since at the start of the step, as meso reads its lines then. It prints, for each seed and on the mean over them, by the kind of link and bin, a left turn's sends a cycle in each tier, the share of the bin a crossing of it is in use on micro, micro's left-bound vehicles on the link on the mean by what they were doing, and meso's on the link and in its last cell. A probe; output is evidence about the engine, never about cities."

At 66f055e, over 60 minutes and route seeds 1 to 8, the cycle is 90 s, the left arrow 8 s, the amber 5 s and the all-red 1 s. A left line is green from 0 to 39 s since its arrow began. The means over the seeds, as the probe prints them, sends a left turn a cycle and vehicles on the link on the mean over the bin:

```
  mean:
    from a gate: 12 left turns
      12-15 s: sent on micro 0.007, meso 0.073; a crossing in use on micro 0.269; micro's left-bound on the link 0.631: on a lane not leading on 0.000, held for walkers 0.001, giving way 0.393, moving within 20 m 0.034, moving farther 0.169, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.034, standing with none ahead 0.000; meso's 0.367, 0.077 in its last cell
      15-18 s: sent on micro 0.011, meso 0.018; a crossing in use on micro 0.834; micro's left-bound on the link 0.739: on a lane not leading on 0.000, held for walkers 0.017, giving way 0.431, moving within 20 m 0.044, moving farther 0.203, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.043, standing with none ahead 0.000; meso's 0.435, 0.148 in its last cell
      18-21 s: sent on micro 0.026, meso 0.022; a crossing in use on micro 0.841; micro's left-bound on the link 0.816: on a lane not leading on 0.000, held for walkers 0.042, giving way 0.435, moving within 20 m 0.024, moving farther 0.234, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.081, standing with none ahead 0.000; meso's 0.506, 0.219 in its last cell
      21-24 s: sent on micro 0.018, meso 0.038; a crossing in use on micro 0.768; micro's left-bound on the link 0.869: on a lane not leading on 0.000, held for walkers 0.045, giving way 0.447, moving within 20 m 0.024, moving farther 0.240, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.113, standing with none ahead 0.000; meso's 0.567, 0.282 in its last cell
      24-27 s: sent on micro 0.031, meso 0.052; a crossing in use on micro 0.684; micro's left-bound on the link 0.920: on a lane not leading on 0.000, held for walkers 0.043, giving way 0.448, moving within 20 m 0.055, moving farther 0.243, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.132, standing with none ahead 0.000; meso's 0.612, 0.327 in its last cell
      27-30 s: sent on micro 0.088, meso 0.083; a crossing in use on micro 0.548; micro's left-bound on the link 0.999: on a lane not leading on 0.000, held for walkers 0.044, giving way 0.424, moving within 20 m 0.097, moving farther 0.298, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.136, standing with none ahead 0.000; meso's 0.637, 0.351 in its last cell
      30-33 s: sent on micro 0.100, meso 0.123; a crossing in use on micro 0.382; micro's left-bound on the link 0.988: on a lane not leading on 0.000, held for walkers 0.032, giving way 0.401, moving within 20 m 0.112, moving farther 0.306, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.138, standing with none ahead 0.000; meso's 0.615, 0.329 in its last cell
      33-36 s: sent on micro 0.171, meso 0.155; a crossing in use on micro 0.188; micro's left-bound on the link 0.927: on a lane not leading on 0.000, held for walkers 0.014, giving way 0.329, moving within 20 m 0.126, moving farther 0.330, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.129, standing with none ahead 0.000; meso's 0.568, 0.284 in its last cell
      36-39 s: sent on micro 0.199, meso 0.164; a crossing in use on micro 0.105; micro's left-bound on the link 0.832: on a lane not leading on 0.000, held for walkers 0.005, giving way 0.279, moving within 20 m 0.120, moving farther 0.322, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.105, standing with none ahead 0.000; meso's 0.492, 0.209 in its last cell
    between signals: 24 left turns
      12-15 s: sent on micro 0.002, meso 0.019; a crossing in use on micro 0.253; micro's left-bound on the link 0.404: on a lane not leading on 0.076, held for walkers 0.000, giving way 0.118, moving within 20 m 0.061, moving farther 0.107, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.043, standing with none ahead 0.000; meso's 0.093, 0.026 in its last cell
      15-18 s: sent on micro 0.001, meso 0.000; a crossing in use on micro 0.806; micro's left-bound on the link 0.630: on a lane not leading on 0.051, held for walkers 0.013, giving way 0.299, moving within 20 m 0.064, moving farther 0.133, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.070, standing with none ahead 0.000; meso's 0.137, 0.031 in its last cell
      18-21 s: sent on micro 0.004, meso 0.001; a crossing in use on micro 0.816; micro's left-bound on the link 0.872: on a lane not leading on 0.023, held for walkers 0.039, giving way 0.397, moving within 20 m 0.013, moving farther 0.256, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.143, standing with none ahead 0.000; meso's 0.325, 0.036 in its last cell
      21-24 s: sent on micro 0.004, meso 0.019; a crossing in use on micro 0.745; micro's left-bound on the link 0.951: on a lane not leading on 0.007, held for walkers 0.044, giving way 0.395, moving within 20 m 0.003, moving farther 0.323, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.180, standing with none ahead 0.000; meso's 0.607, 0.101 in its last cell
      24-27 s: sent on micro 0.027, meso 0.062; a crossing in use on micro 0.668; micro's left-bound on the link 0.990: on a lane not leading on 0.002, held for walkers 0.045, giving way 0.391, moving within 20 m 0.019, moving farther 0.335, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.197, standing with none ahead 0.000; meso's 0.645, 0.280 in its last cell
      27-30 s: sent on micro 0.071, meso 0.097; a crossing in use on micro 0.540; micro's left-bound on the link 1.036: on a lane not leading on 0.001, held for walkers 0.048, giving way 0.376, moving within 20 m 0.081, moving farther 0.323, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.207, standing with none ahead 0.000; meso's 0.623, 0.436 in its last cell
      30-33 s: sent on micro 0.093, meso 0.116; a crossing in use on micro 0.379; micro's left-bound on the link 0.980: on a lane not leading on 0.001, held for walkers 0.033, giving way 0.353, moving within 20 m 0.163, moving farther 0.197, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.233, standing with none ahead 0.000; meso's 0.557, 0.402 in its last cell
      33-36 s: sent on micro 0.116, meso 0.137; a crossing in use on micro 0.202; micro's left-bound on the link 0.898: on a lane not leading on 0.000, held for walkers 0.018, giving way 0.323, moving within 20 m 0.144, moving farther 0.135, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.277, standing with none ahead 0.000; meso's 0.471, 0.327 in its last cell
      36-39 s: sent on micro 0.118, meso 0.142; a crossing in use on micro 0.086; micro's left-bound on the link 0.807: on a lane not leading on 0.000, held for walkers 0.009, giving way 0.283, moving within 20 m 0.112, moving farther 0.101, standing behind one bound elsewhere 0.000, standing behind one bound for it 0.303, standing with none ahead 0.000; meso's 0.372, 0.229 in its last cell
```

Over the five bins from 21 to 36 s, on the mean over them, with micro's range by seed where it has one (the walkers and meso take no route seed, so a crossing's use and meso's figures are the same on every seed):

| | from a gate | between signals |
|---|---|---|
| sent, 21 to 36 s, micro / meso | 0.408 (0.376 to 0.432) / 0.451 | 0.311 (0.286 to 0.337) / 0.431 |
| sent, 21 to 30 s, micro / meso | 0.137 (0.117 to 0.167) / 0.173 | 0.102 (0.092 to 0.110) / 0.178 |
| sent, 30 to 36 s, micro / meso | 0.271 / 0.278 | 0.209 / 0.253 |
| a crossing of the left turn in use on micro | 0.514 | 0.507 |
| micro's left-bound on the link | 0.941 (0.823 to 1.059) | 0.971 (0.898 to 1.075) |
| of them on a lane not leading on | 0.000 | 0.002 |
| held for walkers | 0.036 | 0.038 |
| giving way | 0.410 (0.374 to 0.435) | 0.368 (0.350 to 0.401) |
| moving within 20 m | 0.083 | 0.082 |
| moving farther | 0.283 | 0.263 |
| standing behind one bound elsewhere | 0.000 | 0.000 |
| standing behind one bound for it | 0.130 (0.082 to 0.191) | 0.219 (0.164 to 0.258) |
| standing with none ahead | 0.000 | 0.000 |
| meso's on the link | 0.600 | 0.581 |
| meso's in its last cell | 0.315 | 0.309 |

In every bin from 12 to 39 s, on every seed, micro has no more than 0.001 left-bound vehicles standing with none ahead and none standing behind a vehicle bound elsewhere.

Output is evidence about the engine, never about cities.
