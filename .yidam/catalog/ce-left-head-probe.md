---
name: city-engine left-head probe
description: An example that splits each tier's left-turners' standing at the head of the link to their left turn in the starter city by the left turn's signal state, red, arrow, permissive with a crossing in use or with both free, per left send, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-head-probe.rs
---

# city-engine left-head probe

`crates/game/examples/left-head-probe.rs`, in its own words: "When each tier's left-turners stand at the head of the link to their left turn, by the state of the left turn's signal, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Left turns and left-turners are the left-stand probe's. The left turn is at red while its own line is neither green nor amber; on an arrow while it is and no line of the movements it gives way to, by meso's, is; and otherwise permissive, as the since-clear probe has it, with either of its crossings in use or with both free, each tier by its own state on its step. Micro's left-turners standing below 0.1 m/s within 8 m of the end of their lane, and within the first cell back from the line, and meso's left movement's vehicles in its last cell while that is past the critical density, are summed over each step times the step by that state, and divided by the tier's sends. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched, the seconds of each state a left turn on the mean, and, for each tier, its sends and the seconds a send stood at the head in each state and in all. A probe; output is evidence about the engine, never about cities."

At e2c0485, over 60 minutes and route seeds 1 to 8. The walkers and meso take no route seed, so meso's figures are the same on every seed. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns; seconds a left turn 1840 red, 560 arrow, 562 permissive in use, 638 permissive free
      micro sent 1321.5, meso sent 1322.6
      micro within 8 m: seconds a send red: 8.72, arrow: 0.12, permissive, crossing in use: 1.06, permissive, crossings free: 0.87, all 10.77
      micro in the first cell: seconds a send red: 14.56, arrow: 0.42, permissive, crossing in use: 1.46, permissive, crossings free: 1.15, all 17.59
      meso in its last cell: seconds a send red: 9.30, arrow: 1.41, permissive, crossing in use: 0.45, permissive, crossings free: 0.09, all 11.26
    between signals: 24 left turns; seconds a left turn 1840 red, 560 arrow, 546 permissive in use, 654 permissive free
      micro sent 2291.5, meso sent 2420.7
      micro within 8 m: seconds a send red: 9.13, arrow: 0.25, permissive, crossing in use: 0.93, permissive, crossings free: 0.97, all 11.28
      micro in the first cell: seconds a send red: 16.27, arrow: 0.73, permissive, crossing in use: 1.78, permissive, crossings free: 1.60, all 20.38
      meso in its last cell: seconds a send red: 8.52, arrow: 1.42, permissive, crossing in use: 0.77, permissive, crossings free: 0.20, all 10.92
```

Each left turn is at red 51% of the hour. In the first cell back from the line, micro's left-turners stand 14.56 s a send at red from a gate against meso's 9.30, and 16.27 s against 8.52 between signals; on the arrow 0.42 s against 1.41 and 0.73 s against 1.42; permissive with a crossing in use 1.46 s against 0.45 and 1.78 s against 0.77; permissive with both free 1.15 s against 0.09 and 1.60 s against 0.20. Micro's stand 8.72 s a send at red within 8 m of the line from a gate and 9.13 s between signals. Over the seeds micro's red standing in the first cell runs 13.56 to 15.32 s a send from a gate and 15.55 to 17.30 s between signals.
