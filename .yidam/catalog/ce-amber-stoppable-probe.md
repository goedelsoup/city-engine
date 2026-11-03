---
name: city-engine amber-stoppable probe
description: An example that measures how long micro's left-turners spend on the link to their left turn in the starter city as the level has it, with micro's yield-on-amber trial and with it kept stoppable, with the lens's vehicle-hours, vehicles out, conflicts under 1 s and crossings on amber and red, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/amber-stoppable-probe.rs
---

# city-engine amber-stoppable probe

`crates/game/examples/amber-stoppable-probe.rs`, in its own words: "How long micro's left-turners spend on the link to their left turn as the level has it, with yield on amber (`Game::set_yield_on_amber`), and with yield on amber kept stoppable (`Game::set_yield_on_amber_stoppable`), judging its gap in the amber only while it could still stop at the line when its time to judge is up, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers. Left turns, left-turners and their seconds a send are the left-trials probe's. For the lens as a whole it also counts the vehicle-seconds of every vehicle on it, the vehicles that left it, its conflicts, arrivals at a conflict point by the other stream, with a post-encroachment time under 1 s, and, from micro's log of crossings, the vehicles that crossed a line on amber and on red. It prints, for each seed and on the mean over them, by plan, by the kind of link, the left turns watched, the left sends and the seconds a send standing, moving and in all, and the lens's vehicle-hours, vehicles out, conflicts under 1 s and crossings on amber and on red. A probe; output is evidence about the engine, never about cities."

At 3ba29f9, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    as the level has it: lens vehicle-hours 194.4, out 3633.6, conflicts under 1 s 0.1, crossings on amber 676.2, on red 0.0
      from a gate, 12 left turns: sent 1321.5; seconds a send standing 20.56, moving 19.90, all 40.46
      between signals, 24 left turns: sent 2291.5; seconds a send standing 27.05, moving 18.66, all 45.70
    yield on amber: lens vehicle-hours 186.8, out 3648.5, conflicts under 1 s 34.2, crossings on amber 850.9, on red 53.5
      from a gate, 12 left turns: sent 1318.6; seconds a send standing 17.03, moving 19.09, all 36.12
      between signals, 24 left turns: sent 2325.8; seconds a send standing 21.25, moving 17.86, all 39.10
    yield on amber kept stoppable: lens vehicle-hours 193.1, out 3637.5, conflicts under 1 s 0.2, crossings on amber 682.2, on red 0.0
      from a gate, 12 left turns: sent 1314.9; seconds a send standing 20.29, moving 19.84, all 40.14
      between signals, 24 left turns: sent 2300.9; seconds a send standing 26.46, moving 18.67, all 45.13
```

As the level has it, micro's left-turners spend 40.46 s a send on the link from a gate and 45.70 s between signals; with yield on amber 36.12 and 39.10 s; and with yield on amber kept stoppable 40.14 and 45.13 s, 0.32 and 0.57 s less than the level, where yield on amber alone is 4.34 and 6.60 s less. Seed by seed, kept stoppable cuts the time a send from a gate by -1.48 to 3.86 s and between signals by -1.99 to 1.04 s. Vehicles cross a line on red 53.5 times an hour with yield on amber, 50 to 60 seed by seed, and never as the level has it or kept stoppable; on amber 676.2 times as the level has it, 850.9 with yield on amber and 682.2 kept stoppable. Conflicts under 1 s run 0.1 an hour as the level has it, 34.2 with yield on amber and 0.2 kept stoppable, 0 to 1 seed by seed; the lens holds 194.4 vehicle-hours, 186.8 and 193.1.
