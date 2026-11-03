---
name: city-engine left-cell probe
description: An example that counts each tier's left-turners in the first cell back from the line on the link to their left turn in the starter city, all of them and those counted standing, by the left turn's signal state, per left send, and meso's time with left-turners in a last cell not past the critical density, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-cell-probe.rs
---

# city-engine left-cell probe

`crates/game/examples/left-cell-probe.rs`, in its own words: "How many of each tier's left-turners are in the first cell back from the line on the link to their left turn, standing or not, by the state of the left turn's signal, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Left turns, left-turners and the left turn's states are the left-head probe's. Micro's left-turners within the first cell's length of the end of their lane, all of them and those standing below 0.1 m/s, and meso's left movement's vehicles in its last cell, all of them and those while the cell is past the critical density, are summed over each step times the step by state, and divided by the tier's sends; meso also sums, by state, the seconds its last cell holds half a left-turner or more and is not past the critical density. Meso's vehicles in the last cell are as the left-head probe counts them standing only while it is past the critical density, so the two counts bound how much of meso's standing at the head that test leaves out. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched, the seconds of each state a left turn on the mean, and, for each tier, its sends and the seconds a send spent in the first cell in each state and in all, and meso's seconds of each state a left turn with left-turners in a cell not past the critical density. A probe; output is evidence about the engine, never about cities."

At e21a189, over 60 minutes and route seeds 1 to 8. The walkers and meso take no route seed, so meso's figures are the same on every seed. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns; seconds a left turn 1840 red, 560 arrow, 562 permissive in use, 638 permissive free
      micro sent 1321.5, meso sent 1322.6
      micro in the first cell, all: seconds a send red: 16.71, arrow: 2.23, permissive, crossing in use: 2.28, permissive, crossings free: 2.22, all 23.45
      micro in the first cell, standing: seconds a send red: 14.56, arrow: 0.42, permissive, crossing in use: 1.46, permissive, crossings free: 1.15, all 17.59
      meso in its last cell, all: seconds a send red: 13.54, arrow: 1.54, permissive, crossing in use: 1.82, permissive, crossings free: 0.80, all 17.71
      meso in its last cell, past critical: seconds a send red: 9.30, arrow: 1.41, permissive, crossing in use: 0.45, permissive, crossings free: 0.09, all 11.26
      meso's seconds a left turn with left-turners in a last cell not past critical: 367 red, 4 arrow, 111 permissive in use, 45 permissive free
    between signals: 24 left turns; seconds a left turn 1840 red, 560 arrow, 546 permissive in use, 654 permissive free
      micro sent 2291.5, meso sent 2420.7
      micro in the first cell, all: seconds a send red: 18.23, arrow: 3.11, permissive, crossing in use: 2.62, permissive, crossings free: 2.73, all 26.69
      micro in the first cell, standing: seconds a send red: 16.27, arrow: 0.73, permissive, crossing in use: 1.78, permissive, crossings free: 1.60, all 20.38
      meso in its last cell, all: seconds a send red: 11.89, arrow: 1.47, permissive, crossing in use: 1.62, permissive, crossings free: 0.85, all 15.82
      meso in its last cell, past critical: seconds a send red: 8.52, arrow: 1.42, permissive, crossing in use: 0.77, permissive, crossings free: 0.20, all 10.92
      meso's seconds a left turn with left-turners in a last cell not past critical: 278 red, 2 arrow, 65 permissive in use, 41 permissive free
```

At red, all of micro's left-turners in the first cell come to 16.71 s a send from a gate against meso's 13.54, and 18.23 s against 11.89 between signals; meso's counted past the critical density are 9.30 and 8.52 s of those, and its last cell holds half a left-turner or more without being past it for 367 s of the 1,840 s at red a left turn from a gate and 278 s between signals. Over all states, micro's come to 23.45 s a send in the first cell from a gate against meso's 17.71, and 26.69 s against 15.82 between signals. Over the seeds micro's at red run 15.73 to 17.54 s a send from a gate and 17.52 to 19.13 s between signals.
