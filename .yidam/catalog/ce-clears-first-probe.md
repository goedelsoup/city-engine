---
name: city-engine clears-first probe
description: An example that counts the left-turners sent by micro, by meso as it is and by meso with the queue clearing first, in the starter city, by the seconds since a left turn's permissive part began and since its crossings cleared, with whole-run left and opposed sends and each meso's network totals, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/clears-first-probe.rs
---

# city-engine clears-first probe

`crates/game/examples/clears-first-probe.rs`, in its own words: "What meso's left turns send with and without the queue clearing first, beside micro's, by the seconds since the permissive part of a left turn's green began and since its crossings last cleared in it, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and two mesos held for the crossings it has in use, one as it is and one with [`MesoSim::set_queue_clears_first`], each stepped as the link probe steps them. A left turn is permissive while its own line and any line of the movements it gives way to, by meso's, are green or amber, as the left-at-red probe has it, and its part begins on the first step that is; its crossings clear as the since-clear probe has them. Each tier counts its left turn's sends, micro's as they cross on to the link they go to and meso's from its log, by 3 s bins since the part began up to 39 s and beyond, and by whole seconds since a clear up to 12 and beyond; and over the whole run each tier's left sends and the sends of the movements they give way to, and each meso's vehicles exited and vehicle seconds. It prints, for each seed and on the mean over them, by the kind of link, each tier's parts and clears and those sends, each a part or a clear. A probe; output is evidence about the engine, never about cities."

The trial it switches on, `MesoSim::set_queue_clears_first` (cd65d8a, off by default), "Gives a movement that gives way no capacity while any movement it gives way to sends on with its group in the last cell past the critical density: while a queue, standing at a red line or held for a crossing, discharges across it."

At ff65eb6, over 60 minutes and route seeds 1 to 8. The walkers and both mesos take no route seed, so the parts, clears and both mesos' figures are the same on every seed. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate:
      micro: parts 480.0, clears 442.0; left sent 1321.5, 2.753 a part; opposed sent 2659.8
      meso: parts 480.0, clears 413.0; left sent 1322.6, 2.755 a part; opposed sent 2787.3
      meso clearing first: parts 480.0, clears 413.0; left sent 1322.6, 2.755 a part; opposed sent 2787.0
      0-3 s since the part began: left sent a part micro 0.013, meso 0.014, clearing first 0.007
      3-6 s since the part began: left sent a part micro 0.022, meso 0.022, clearing first 0.021
      6-9 s since the part began: left sent a part micro 0.016, meso 0.031, clearing first 0.029
      9-12 s since the part began: left sent a part micro 0.023, meso 0.049, clearing first 0.042
      12-15 s since the part began: left sent a part micro 0.076, meso 0.064, clearing first 0.055
      15-18 s since the part began: left sent a part micro 0.086, meso 0.118, clearing first 0.106
      18-21 s since the part began: left sent a part micro 0.149, meso 0.138, clearing first 0.118
      21-24 s since the part began: left sent a part micro 0.186, meso 0.173, clearing first 0.159
      24-27 s since the part began: left sent a part micro 0.153, meso 0.151, clearing first 0.149
      27-30 s since the part began: left sent a part micro 0.033, meso 0.130, clearing first 0.168
      30-33 s since the part began: left sent a part micro 0.000, meso 0.000, clearing first 0.000
      33-36 s since the part began: left sent a part micro 0.000, meso 0.000, clearing first 0.000
      36-39 s since the part began: left sent a part micro 0.000, meso 0.000, clearing first 0.000
      39 or more s since the part began: left sent a part micro 0.000, meso 0.000, clearing first 0.000
      0-1 s since a clear: left sent a clear micro 0.000, meso 0.069, clearing first 0.028
      1-2 s since a clear: left sent a clear micro 0.076, meso 0.098, clearing first 0.066
      2-3 s since a clear: left sent a clear micro 0.010, meso 0.109, clearing first 0.085
      3-4 s since a clear: left sent a clear micro 0.057, meso 0.097, clearing first 0.089
      4-5 s since a clear: left sent a clear micro 0.054, meso 0.079, clearing first 0.077
      5-6 s since a clear: left sent a clear micro 0.042, meso 0.064, clearing first 0.064
      6-7 s since a clear: left sent a clear micro 0.062, meso 0.055, clearing first 0.067
      7-8 s since a clear: left sent a clear micro 0.044, meso 0.045, clearing first 0.056
      8-9 s since a clear: left sent a clear micro 0.040, meso 0.043, clearing first 0.052
      9-10 s since a clear: left sent a clear micro 0.045, meso 0.031, clearing first 0.045
      10-11 s since a clear: left sent a clear micro 0.034, meso 0.027, clearing first 0.034
      11-12 s since a clear: left sent a clear micro 0.026, meso 0.022, clearing first 0.028
      12 or more s since a clear: left sent a clear micro 0.126, meso 0.107, clearing first 0.115
    between signals:
      micro: parts 960.0, clears 810.0; left sent 2291.5, 2.387 a part; opposed sent 5016.1
      meso: parts 960.0, clears 787.0; left sent 2420.7, 2.522 a part; opposed sent 5117.1
      meso clearing first: parts 960.0, clears 787.0; left sent 2420.2, 2.521 a part; opposed sent 5117.1
      0-3 s since the part began: left sent a part micro 0.001, meso 0.000, clearing first 0.000
      3-6 s since the part began: left sent a part micro 0.003, meso 0.000, clearing first 0.000
      6-9 s since the part began: left sent a part micro 0.002, meso 0.010, clearing first 0.009
      9-12 s since the part began: left sent a part micro 0.013, meso 0.046, clearing first 0.042
      12-15 s since the part began: left sent a part micro 0.058, meso 0.087, clearing first 0.079
      15-18 s since the part began: left sent a part micro 0.091, meso 0.111, clearing first 0.100
      18-21 s since the part began: left sent a part micro 0.108, meso 0.132, clearing first 0.120
      21-24 s since the part began: left sent a part micro 0.117, meso 0.142, clearing first 0.137
      24-27 s since the part began: left sent a part micro 0.089, meso 0.129, clearing first 0.136
      27-30 s since the part began: left sent a part micro 0.005, meso 0.071, clearing first 0.093
      30-33 s since the part began: left sent a part micro 0.000, meso 0.000, clearing first 0.000
      33-36 s since the part began: left sent a part micro 0.000, meso 0.000, clearing first 0.000
      36-39 s since the part began: left sent a part micro 0.000, meso 0.000, clearing first 0.000
      39 or more s since the part began: left sent a part micro 0.000, meso 0.000, clearing first 0.000
      0-1 s since a clear: left sent a clear micro 0.000, meso 0.055, clearing first 0.019
      1-2 s since a clear: left sent a clear micro 0.058, meso 0.080, clearing first 0.057
      2-3 s since a clear: left sent a clear micro 0.007, meso 0.095, clearing first 0.080
      3-4 s since a clear: left sent a clear micro 0.037, meso 0.096, clearing first 0.086
      4-5 s since a clear: left sent a clear micro 0.046, meso 0.117, clearing first 0.116
      5-6 s since a clear: left sent a clear micro 0.031, meso 0.086, clearing first 0.097
      6-7 s since a clear: left sent a clear micro 0.047, meso 0.064, clearing first 0.073
      7-8 s since a clear: left sent a clear micro 0.038, meso 0.050, clearing first 0.063
      8-9 s since a clear: left sent a clear micro 0.037, meso 0.030, clearing first 0.049
      9-10 s since a clear: left sent a clear micro 0.034, meso 0.018, clearing first 0.024
      10-11 s since a clear: left sent a clear micro 0.022, meso 0.013, clearing first 0.016
      11-12 s since a clear: left sent a clear micro 0.024, meso 0.010, clearing first 0.011
      12 or more s since a clear: left sent a clear micro 0.065, meso 0.039, clearing first 0.045
  meso network: exited 3687.3, clearing first 3686.6; vehicle-hours 154.6, clearing first 155.2
```

Left-turners sent a clear, summed over its first seconds, from the means:

| | from a gate, 0-3 s | 0-6 s | between signals, 0-3 s | 0-6 s |
|---|---|---|---|---|
| micro | 0.086 | 0.239 | 0.065 | 0.179 |
| meso | 0.276 | 0.516 | 0.230 | 0.529 |
| meso clearing first | 0.179 | 0.409 | 0.156 | 0.455 |

Over the whole run, the trial changes meso's left sends by less than 0.1 from a gate (1,322.6 either way) and by 0.5 between signals (2,420.7 to 2,420.2), against micro's 1,321.5 and 2,291.5 on the mean; what it holds back in the first seconds after a clear meso sends later in the part, at 27-30 s since it began 0.168 a part from a gate against 0.130 without, and 0.093 between signals against 0.071, where micro sends 0.033 and 0.005. Meso's network exits 3,686.6 vehicles against 3,687.3 and spends 155.2 vehicle-hours against 154.6.
