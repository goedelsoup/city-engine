---
name: city-engine since-clear probe
description: An example that counts each tier's left-turners sent in the starter city, and the sends of the movements a left turn gives way to straight on and right, by whole seconds since the left turn's crossings cleared in the permissive part of its green, with micro's seconds giving way and meso's capacity and last cell, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/since-clear-probe.rs
---

# city-engine since-clear probe

`crates/game/examples/since-clear-probe.rs`, in its own words: "What each tier's left turn and the movements it gives way to send on by the seconds since the left turn's crossings last cleared in the permissive part of its green, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn is permissive while its own line and any line of the movements it gives way to, by meso's, are green or amber, as the left-at-red probe has it; its crossings are the one over its link's end and the one over the start of the link it goes to, and they clear on the first step in the permissive part with both free after one with either in use, each tier by its own state on its step, meso's handed from micro's before it steps. From a clear to the next step with a crossing in use or out of the permissive part, each tier counts by whole seconds since the clear, up to 12 and beyond: its seconds watched; the left turn's sends; the sends of the movements it gives way to, by whether they go straight on or turn right, micro's as they cross on to the link they go to and meso's from its log; micro its seconds with a left-turner named by its log as waiting to give way; and meso the capacity its gap acceptance gives step by step at the flow its log sent that step on those movements, times the movement's lanes and the step, and its left movement's vehicles in its last cell. As each clear begins micro counts whether a left-turner is named waiting to give way and meso its vehicles in its last cell. It prints, for each seed and on the mean over them, by the kind of link, each tier's clears, those figures as each began, and, by the seconds since, each a clear. A probe; output is evidence about the engine, never about cities."

At 940893e, over 60 minutes and route seeds 1 to 8. The walkers and meso take no route seed, so the clears and meso's figures are the same on every seed; meso, reading the crossings at its 1 s step, sees fewer clears than micro. The means over the seeds, as the probe prints them, each a clear:

```
  mean:
    from a gate: clears micro 442.0, meso 413.0; as one began, micro's share with a left-turner giving way 0.460, meso's in its last cell 0.529
      0-1 s: seconds micro 0.964, meso 1.000; left sent micro 0.000, meso 0.069; opposed straight micro 0.061, meso 0.058; opposed right micro 0.006, meso 0.469; micro giving way 0.432 s; meso capacity 0.084, in its last cell 0.489
      1-2 s: seconds micro 0.893, meso 0.939; left sent micro 0.076, meso 0.098; opposed straight micro 0.057, meso 0.049; opposed right micro 0.661, meso 0.369; micro giving way 0.421 s; meso capacity 0.114, in its last cell 0.418
      2-3 s: seconds micro 0.875, meso 0.930; left sent micro 0.010, meso 0.109; opposed straight micro 0.047, meso 0.053; opposed right micro 0.006, meso 0.331; micro giving way 0.375 s; meso capacity 0.138, in its last cell 0.331
      3-4 s: seconds micro 0.861, meso 0.918; left sent micro 0.057, meso 0.097; opposed straight micro 0.042, meso 0.059; opposed right micro 0.186, meso 0.309; micro giving way 0.322 s; meso capacity 0.145, in its last cell 0.260
      4-5 s: seconds micro 0.853, meso 0.903; left sent micro 0.054, meso 0.079; opposed straight micro 0.044, meso 0.064; opposed right micro 0.322, meso 0.288; micro giving way 0.304 s; meso capacity 0.149, in its last cell 0.203
      5-6 s: seconds micro 0.832, meso 0.884; left sent micro 0.042, meso 0.064; opposed straight micro 0.041, meso 0.064; opposed right micro 0.183, meso 0.260; micro giving way 0.242 s; meso capacity 0.154, in its last cell 0.167
      6-7 s: seconds micro 0.817, meso 0.869; left sent micro 0.062, meso 0.055; opposed straight micro 0.028, meso 0.055; opposed right micro 0.238, meso 0.199; micro giving way 0.201 s; meso capacity 0.185, in its last cell 0.140
      7-8 s: seconds micro 0.795, meso 0.835; left sent micro 0.044, meso 0.045; opposed straight micro 0.018, meso 0.045; opposed right micro 0.137, meso 0.140; micro giving way 0.164 s; meso capacity 0.216, in its last cell 0.114
      8-9 s: seconds micro 0.768, meso 0.806; left sent micro 0.040, meso 0.043; opposed straight micro 0.014, meso 0.040; opposed right micro 0.151, meso 0.095; micro giving way 0.128 s; meso capacity 0.236, in its last cell 0.086
      9-10 s: seconds micro 0.729, meso 0.763; left sent micro 0.045, meso 0.031; opposed straight micro 0.014, meso 0.039; opposed right micro 0.126, meso 0.073; micro giving way 0.105 s; meso capacity 0.233, in its last cell 0.069
      10-11 s: seconds micro 0.679, meso 0.690; left sent micro 0.034, meso 0.027; opposed straight micro 0.015, meso 0.033; opposed right micro 0.060, meso 0.055; micro giving way 0.087 s; meso capacity 0.219, in its last cell 0.064
      11-12 s: seconds micro 0.589, meso 0.591; left sent micro 0.026, meso 0.022; opposed straight micro 0.012, meso 0.029; opposed right micro 0.072, meso 0.043; micro giving way 0.068 s; meso capacity 0.189, in its last cell 0.061
      12 or more s: seconds micro 2.839, meso 2.792; left sent micro 0.126, meso 0.107; opposed straight micro 0.028, meso 0.093; opposed right micro 0.146, meso 0.109; micro giving way 0.154 s; meso capacity 0.964, in its last cell 0.050
    between signals: clears micro 810.0, meso 787.0; as one began, micro's share with a left-turner giving way 0.412, meso's in its last cell 0.547
      0-1 s: seconds micro 0.984, meso 1.000; left sent micro 0.000, meso 0.055; opposed straight micro 0.031, meso 0.042; opposed right micro 0.000, meso 0.504; micro giving way 0.410 s; meso capacity 0.070, in its last cell 0.523
      1-2 s: seconds micro 0.962, meso 0.983; left sent micro 0.058, meso 0.080; opposed straight micro 0.029, meso 0.045; opposed right micro 0.764, meso 0.423; micro giving way 0.414 s; meso capacity 0.103, in its last cell 0.473
      2-3 s: seconds micro 0.950, meso 0.973; left sent micro 0.007, meso 0.095; opposed straight micro 0.031, meso 0.047; opposed right micro 0.005, meso 0.385; micro giving way 0.382 s; meso capacity 0.127, in its last cell 0.412
      3-4 s: seconds micro 0.936, meso 0.957; left sent micro 0.037, meso 0.096; opposed straight micro 0.186, meso 0.045; opposed right micro 0.238, meso 0.326; micro giving way 0.318 s; meso capacity 0.148, in its last cell 0.338
      4-5 s: seconds micro 0.925, meso 0.945; left sent micro 0.046, meso 0.117; opposed straight micro 0.036, meso 0.045; opposed right micro 0.209, meso 0.209; micro giving way 0.300 s; meso capacity 0.212, in its last cell 0.246
      5-6 s: seconds micro 0.914, meso 0.939; left sent micro 0.031, meso 0.086; opposed straight micro 0.129, meso 0.042; opposed right micro 0.257, meso 0.162; micro giving way 0.245 s; meso capacity 0.242, in its last cell 0.182
      6-7 s: seconds micro 0.890, meso 0.898; left sent micro 0.047, meso 0.064; opposed straight micro 0.060, meso 0.036; opposed right micro 0.123, meso 0.123; micro giving way 0.199 s; meso capacity 0.249, in its last cell 0.113
      7-8 s: seconds micro 0.852, meso 0.859; left sent micro 0.038, meso 0.050; opposed straight micro 0.081, meso 0.030; opposed right micro 0.169, meso 0.081; micro giving way 0.159 s; meso capacity 0.259, in its last cell 0.067
      8-9 s: seconds micro 0.808, meso 0.811; left sent micro 0.037, meso 0.030; opposed straight micro 0.049, meso 0.027; opposed right micro 0.085, meso 0.044; micro giving way 0.120 s; meso capacity 0.263, in its last cell 0.040
      9-10 s: seconds micro 0.755, meso 0.748; left sent micro 0.034, meso 0.018; opposed straight micro 0.045, meso 0.025; opposed right micro 0.090, meso 0.033; micro giving way 0.100 s; meso capacity 0.249, in its last cell 0.029
      10-11 s: seconds micro 0.683, meso 0.667; left sent micro 0.022, meso 0.013; opposed straight micro 0.039, meso 0.022; opposed right micro 0.079, meso 0.027; micro giving way 0.071 s; meso capacity 0.223, in its last cell 0.022
      11-12 s: seconds micro 0.606, meso 0.596; left sent micro 0.024, meso 0.010; opposed straight micro 0.021, meso 0.020; opposed right micro 0.041, meso 0.023; micro giving way 0.051 s; meso capacity 0.200, in its last cell 0.023
      12 or more s: seconds micro 2.980, meso 2.825; left sent micro 0.065, meso 0.039; opposed straight micro 0.083, meso 0.080; opposed right micro 0.163, meso 0.079; micro giving way 0.116 s; meso capacity 0.966, in its last cell 0.019
```

Summed over spans of the seconds since a clear, each a clear, micro / meso, with micro's range by seed for its left sends:

| | from a gate | between signals |
|---|---|---|
| left sent, 0 to 3 s | 0.086 (0.066 to 0.102) / 0.276 | 0.065 (0.053 to 0.070) / 0.230 |
| left sent, 0 to 6 s | 0.239 (0.211 to 0.259) / 0.516 | 0.179 (0.159 to 0.194) / 0.529 |
| left sent, 6 to 12 s | 0.251 (0.219 to 0.282) / 0.223 | 0.202 (0.180 to 0.224) / 0.185 |
| left sent, 12 s and on | 0.126 / 0.107 | 0.065 / 0.039 |
| left sent, all | 0.616 (0.578 to 0.651) / 0.846 | 0.446 (0.411 to 0.465) / 0.753 |
| opposed right, 0 to 3 s | 0.673 / 1.169 | 0.769 / 1.312 |
| opposed right, 0 to 6 s | 1.364 / 2.026 | 1.473 / 2.009 |
| opposed straight, 0 to 6 s | 0.292 / 0.347 | 0.442 / 0.266 |
| opposed straight, all | 0.421 / 0.681 | 0.820 / 0.506 |
| meso's capacity step by step, 0 to 3 s | 0.336 | 0.300 |
| micro's seconds giving way, 0 to 3 s | 1.228 | 1.206 |

Micro's left sends from 0 to 6 s are below meso's, and from 6 to 12 s within 0.005 of them or above, on every seed.

Output is evidence about the engine, never about cities.
