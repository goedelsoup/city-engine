---
name: city-engine walker-reckoning trial probe
description: An example that steps two lenses on each route seed, micro's trial of walker holds reckoned off and on, with meso alongside, and counts in each green's permissive part of a left turn, on links from a gate and between signals, the left-turners sent on, micro's seconds giving way, giving way with walkers holding it too, and held for walkers, and each lens's close conflicts on the left turns.
type: report
location:
  - kind: file
    value: crates/game/examples/walker-reckoning-trial-probe.rs
---

# city-engine walker-reckoning trial probe

`crates/game/examples/walker-reckoning-trial-probe.rs`, in its own words: "What reckoning walker holds does to micro's left-turners in the permissive part of their green, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), two lenses with walkers, one with the trial of walker holds reckoned off and one with it on, and meso alone held for the crossings the first has in use, stepped together as the link probe steps them; the walkers see no vehicle, so the crossings in use are the same in both lenses. A left turn is permissive while its own line and any line of the movements it gives way to, by meso's, are green or amber, as the left-at-red probe has it. Over that time each counts its left-turners sent on, micro's as they cross on to the link they go to and meso's from its log, and micro's seconds with a left-turner named by its log as waiting to give way, those of them in which it names walkers as holding it there too, and those with one it names as held for walkers. Over the whole run each lens counts, among the conflicts its log records on the watched left turns, those where a left-turner went first and a vehicle of a lane it gives way to came second, those of them with a post-encroachment time under 1 s and under 2 s, and the least; and the vehicles that left the city. It prints, for each seed and on the mean over them, by the kind of link, each green's permissive seconds and, off, on and for meso, left-turners sent on, and for micro its seconds with one giving way, with walkers holding it too, and held for walkers, and then each lens's conflicts and vehicles out. A probe; output is evidence about the engine, never about cities."

The trial is `MicroSim::set_walker_holds_reckoned`, off by default: a vehicle giving way counts one bound across that a crossing in use holds, if it can still stop short of its lane's end, and every vehicle behind it, as not arriving while the crossing is in use.

At 37bca9e, over 60 minutes and route seeds 1 to 8, means over the seeds, per green's permissive part of a left turn (29.63 s in both tiers):

| | left-turners sent on, off | on | meso | s giving way, off | on | giving way with walkers holding it too, off | on | held for walkers, off | on |
|---|---|---|---|---|---|---|---|---|---|
| from a gate (486 greens) | 0.748 | 0.751 | 0.884 | 9.87 | 7.45 | 6.08 | 3.67 | 0.72 | 3.11 |
| between signals (972 greens) | 0.482 | 0.486 | 0.715 | 8.48 | 5.16 | 5.44 | 2.14 | 0.74 | 4.00 |

Over the whole run, each lens's conflicts with a left-turner first and a vehicle it gives way to second:

| | conflicts | under 1 s | under 2 s | least, over all seeds | vehicles out |
|---|---|---|---|---|---|
| off | 2148.4 | 0.1 | 0.1 | 0.00 | 3633.6 |
| on | 2139.9 | 1.8 | 2.5 | 0.00 | 3637.9 |

Seed ranges, on less off: left-turners sent on from a gate -0.010 to +0.013 and between signals -0.003 to +0.016; seconds giving way -2.68 to -2.26 and -3.70 to -3.02; giving way with walkers holding it too -2.63 to -2.17 and -3.69 to -3.01; held for walkers +2.16 to +2.66 and +3.00 to +3.48. Conflicts under 1 s come in 1 of 8 seeds off (one, at 0.00 s) and 7 of 8 on (up to 3 a seed); the least on is 0.20 s or more in 6 of 8 seeds.

Its output is evidence about the engine, never about cities.
