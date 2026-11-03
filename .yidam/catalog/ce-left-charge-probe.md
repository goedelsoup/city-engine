---
name: city-engine left-charge probe
description: An example that adds to the left-time probe's account of each tier's left-turners on the link to their left turn the time meso charges them beyond the line, reaching speed on the link turned on to, giving by Little's law the mean seconds a left-turner spends standing, moving and charged, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-charge-probe.rs
---

# city-engine left-charge probe

`crates/game/examples/left-charge-probe.rs`, in its own words: "How long each tier's left-turners spend on the link to their left turn, standing and moving, and for meso also charged beyond the line on the link they turn on to, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn is a movement with a signal from a link whose end is not at the city's edge on to the link to its left. Micro's left-turners are the vehicles on the link bound for the link the left turn goes to, as their routes have them, standing below 0.1 m/s and moving otherwise, summed over each of its steps times the step, and counted sent as they cross on to that link; meso's are the left movement's vehicles in the link's cells, standing in the cells back from the line while each is past the critical density and moving in the rest, summed over each of its steps times the step, and sent from its log; meso's charged are those it holds reaching speed on the link turned on to, not yet in its cells, that crossed on to it from the left turn's link, summed the same way: the time it charges for a start, slowing or giving way taken beyond the line. Over the run, a tier's vehicle-seconds of left-turners over its sends is, by Little's law, the mean time a left-turner spends on the link, less what the stock on the link at the end leaves uncounted. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched and, for each tier, its sends, its left-turners on a link on the mean over time standing, moving and charged, and the seconds each send spent standing, moving and charged. A probe; output is evidence about the engine, never about cities."

At 8b4ec47, over 60 minutes and route seeds 1 to 8. The walkers and meso take no route seed, so meso's figures are the same on every seed. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns
      micro: sent 1321.5; on a link on the mean standing 0.629, moving 0.609, charged 0.000; seconds a send standing 20.56, moving 19.90, charged 0.00, all 40.46
      meso: sent 1322.6; on a link on the mean standing 0.348, moving 0.496, charged 0.080; seconds a send standing 11.37, moving 16.19, charged 2.61, all 30.17
    between signals: 24 left turns
      micro: sent 2291.5; on a link on the mean standing 0.717, moving 0.495, charged 0.000; seconds a send standing 27.05, moving 18.66, charged 0.00, all 45.70
      meso: sent 2420.7; on a link on the mean standing 0.365, moving 0.337, charged 0.069; seconds a send standing 13.04, moving 12.04, charged 2.46, all 27.54
```

Micro charges nothing beyond the line, so its figures are the left-time probe's. Meso's left-turners are charged 2.61 s a send beyond the line from a gate and 2.46 s between signals, 0.080 and 0.069 on a link on the mean, which takes meso's time a send to 30.17 s against micro's 40.46 from a gate, and 27.54 s against 45.70 between signals. Of the gap without the charge, 12.90 s and 20.62 s, the charge holds 2.61 and 2.46 s, and 10.29 and 18.16 s are left.
