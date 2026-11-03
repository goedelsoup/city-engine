---
name: city-engine left-time probe
description: An example that sums each tier's left-turners on the link to their left turn in the starter city, standing and moving, over time, and divides by the tier's left sends, giving by Little's law the mean seconds a left-turner spends on the link standing and moving, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-time-probe.rs
---

# city-engine left-time probe

`crates/game/examples/left-time-probe.rs`, in its own words: "How long each tier's left-turners spend on the link to their left turn, standing and moving, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn is a movement with a signal from a link whose end is not at the city's edge on to the link to its left. Micro's left-turners are the vehicles on the link bound for the link the left turn goes to, as their routes have them, standing below 0.1 m/s and moving otherwise, summed over each of its steps times the step, and counted sent as they cross on to that link; meso's are the left movement's vehicles in the link's cells, standing in the cells back from the line while each is past the critical density and moving in the rest, summed over each of its steps times the step, and sent from its log. Over the run, a tier's vehicle-seconds of left-turners over its sends is, by Little's law, the mean time a left-turner spends on the link, less what the stock on the link at the end leaves uncounted. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched and, for each tier, its sends, its left-turners on a link on the mean over time standing and moving, and the seconds each send spent standing and moving. A probe; output is evidence about the engine, never about cities."

At 056dc6a, over 60 minutes and route seeds 1 to 8. The walkers and meso take no route seed, so meso's figures are the same on every seed. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns
      micro: sent 1321.5; on a link on the mean standing 0.629, moving 0.609; seconds a send standing 20.56, moving 19.90, both 40.46
      meso: sent 1322.6; on a link on the mean standing 0.348, moving 0.496; seconds a send standing 11.37, moving 16.19, both 27.56
    between signals: 24 left turns
      micro: sent 2291.5; on a link on the mean standing 0.717, moving 0.495; seconds a send standing 27.05, moving 18.66, both 45.70
      meso: sent 2420.7; on a link on the mean standing 0.365, moving 0.337; seconds a send standing 13.04, moving 12.04, both 25.08
```

From a gate the tiers send within 1.1 left-turners of each other over the hour on the mean, and micro's left-turners on a link on the mean, 1.238, exceed meso's, 0.844, by 0.394; between signals by 1.212 against 0.702. Micro's left-turners spend 40.46 s on the link a send from a gate against meso's 27.56, and 45.70 s between signals against 25.08; standing 20.56 against 11.37 and 27.05 against 13.04, moving 19.90 against 16.19 and 18.66 against 12.04. Over the seeds micro's time a send runs 37.27 to 43.72 s from a gate and 43.00 to 48.52 s between signals.
