---
name: city-engine permissive-gap probe
description: An example that counts, in each green's permissive part of a left turn on links from a gate and between signals, the oncoming vehicles each tier sends, the capacity meso's gap acceptance gives that stream, each tier's left-turners sent on, and micro's gaps and seconds with a left-turner giving way, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/permissive-gap-probe.rs
---

# city-engine permissive-gap probe

`crates/game/examples/permissive-gap-probe.rs`, in its own words: "What oncoming stream each tier's left-turners face in the permissive part of their green, on a link from a gate to a signal or between signals, and what gaps micro's leaves them, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn is permissive while its own line and any line of the movements it gives way to, by meso's, are green or amber, as the left-at-red probe has it. Over that time each tier counts the vehicles of the movements it gives way to sent on, micro's as they cross on to the link they go to and meso's from its log, and its own left-turners sent on. Micro's gaps are the times between successive such vehicles within one permissive spell, its start and end bounding the first and last; each gap at or above the critical gap of meso's gap acceptance for the movement could pass one left-turner and one more for every turn headway beyond it. The capacity meso's gap acceptance gives a stream is taken at each tier's mean oncoming flow over the permissive time, times the movement's lanes and that time, and for meso also step by step at the flow its log sent that step, which stands in for the flow offered that meso's intake reads. Micro's seconds with a left-turner named by its log as waiting to give way are counted too. It prints, for each seed and on the mean over them, by the kind of link, each green's permissive seconds and, for each tier, oncoming vehicles, their mean flow, the capacity at it, left-turners sent on, and for micro its gaps, those at or above the critical gap, the left-turners they could pass and its seconds with one giving way, and for meso the capacity step by step. A probe; output is evidence about the engine, never about cities."

At 5ed56bf, over 60 minutes and route seeds 1 to 8, means over the seeds, in each green of a left turn's line; every green's permissive part lasts 29.63 s in both tiers:

| | greens | oncoming | veh/s | capacity at that | sent on |
|---|---|---|---|---|---|
| from a gate, micro | 486 | 5.473 | 0.1847 | 6.445 | 0.748 |
| from a gate, meso | 486 | 5.716 | 0.1929 | 6.270 | 0.884 |
| between signals, micro | 972 | 5.161 | 0.1742 | 6.676 | 0.482 |
| between signals, meso | 972 | 5.226 | 0.1764 | 6.627 | 0.715 |

Meso's capacity step by step, at the flow its log sent each step: 7.970 per green from a gate and 8.124 between signals. Micro's gaps in each green's permissive part:

| | gaps | at or above the critical gap | left-turners they could pass | seconds with one giving way |
|---|---|---|---|---|
| from a gate | 6.460 | 1.858 | 6.077 | 9.87 |
| between signals | 6.148 | 1.861 | 6.325 | 8.48 |

Seed ranges between signals, micro: oncoming 5.101–5.228, sent on 0.447–0.508, gaps at or above the critical gap 1.844–1.884, could pass 6.272–6.365, seconds giving way 8.10–9.22. From a gate, micro's seconds giving way 8.92–10.41. Meso's figures are the same each seed. A spell still permissive at the run's close is not ended, so its last gap is not counted.

Its output is evidence about the engine, never about cities.
