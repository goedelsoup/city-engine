---
name: city-engine behind-holder probe
description: The vehicles standing behind those micro holds back to let one in with walkers over the busiest hour, by whether the holder stands and the one ahead of it moves
type: report
location:
  - kind: file
    value: crates/game/examples/behind-holder-probe.rs
---

# city-engine behind-holder probe

`crates/game/examples/behind-holder-probe.rs`, in its own words: "What stands behind the vehicles that hold back to let one in, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8), the lens with walkers, as the level has it, letting in as the game has it, and the whole city in view. Each step it reads the vehicles micro held back, and sorts each by whether it stands, below 0.1 m/s, and if so whether the vehicle ahead of it in its lane moves, stands, or there is none; it adds the step to the holder, and to each vehicle behind it in its lane, nearest first, standing without a break, counting a vehicle once a step behind the nearest holder ahead of it. It prints, for each seed and on the mean over them, the holders' vehicle-seconds and those standing behind them by kind. A probe; output is evidence about the engine, never about cities."

At e7cc13a, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   holder standing, the one ahead moving: holders 143.2, standing behind 808.4
   holder standing, the one ahead standing: holders 221.6, standing behind 582.3
   holder standing, none ahead: holders 29.9, standing behind 249.7
   holder moving: holders 252.0, standing behind 48.8
```

With walkers and letting in as the game has it, the holders' vehicle-seconds over the hour sum on the mean of eight seeds to 646.7, as the holding-back probe found, and the vehicles standing behind them while they hold to 1689.2: 808.4 behind holders standing while the one ahead moves, who hold 143.2; 582.3 behind holders standing behind one standing, who hold 221.6; 249.7 behind holders standing with none ahead, who hold 29.9; and 48.8 behind holders moving, who hold 252.0. The holding and the standing behind it together come to some 2336 vehicle-seconds, against the some 32 thousand letting in adds over the hour and the some 19 thousand the vehicles bound left stand longer between signals.
