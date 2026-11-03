---
name: city-engine left-trials probe
description: An example that measures how long micro's left-turners spend on the link to their left turn in the starter city as the level has it, with micro's yield-on-amber trial, with its walker-holds-reckoned trial and with both, with the lens's vehicle-hours, vehicles out, conflicts under 1 s and drives over walkers, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-trials-probe.rs
---

# city-engine left-trials probe

`crates/game/examples/left-trials-probe.rs`, in its own words: "How long micro's left-turners spend on the link to their left turn under each of micro's left-turn trials, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it, with yield on amber (`Game::set_yield_on_amber`), with walker holds reckoned (`Game::set_walker_holds_reckoned`), and with both. Left turns and left-turners are the left-time probe's: micro's vehicles on the link bound for the link the left turn goes to, standing below 0.1 m/s and moving otherwise, summed over each step times the step, and counted sent as they cross on to that link; their vehicle-seconds over their sends is, by Little's law, the mean time a left-turner spends on the link. Walkers do not see vehicles, so meso, handed micro's crossings, is the same under every plan and is not run; the left-charge probe gives its time counted in. For the lens as a whole it also counts the vehicle-seconds of every vehicle on it, the vehicles that left it, its conflicts, arrivals at a conflict point by the other stream, with a post-encroachment time under 1 s, and its drives over a half with a walker on it. It prints, for each seed and on the mean over them, by plan, by the kind of link, the left turns watched, the left sends and the seconds a send standing, moving and in all, and the lens's vehicle-hours, vehicles out, conflicts under 1 s and drives over walkers. A probe; output is evidence about the engine, never about cities."

At efaf7d5, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    as the level has it: lens vehicle-hours 194.4, out 3633.6, conflicts under 1 s 0.1, over walkers 61.9
      from a gate, 12 left turns: sent 1321.5; seconds a send standing 20.56, moving 19.90, all 40.46
      between signals, 24 left turns: sent 2291.5; seconds a send standing 27.05, moving 18.66, all 45.70
    yield on amber: lens vehicle-hours 186.8, out 3648.5, conflicts under 1 s 34.2, over walkers 60.9
      from a gate, 12 left turns: sent 1318.6; seconds a send standing 17.03, moving 19.09, all 36.12
      between signals, 24 left turns: sent 2325.8; seconds a send standing 21.25, moving 17.86, all 39.10
    walker holds reckoned: lens vehicle-hours 193.1, out 3637.9, conflicts under 1 s 1.9, over walkers 66.2
      from a gate, 12 left turns: sent 1320.4; seconds a send standing 19.80, moving 19.73, all 39.54
      between signals, 24 left turns: sent 2300.2; seconds a send standing 26.68, moving 18.60, all 45.27
    both: lens vehicle-hours 186.1, out 3650.8, conflicts under 1 s 34.9, over walkers 67.5
      from a gate, 12 left turns: sent 1318.4; seconds a send standing 15.98, moving 18.89, all 34.88
      between signals, 24 left turns: sent 2322.1; seconds a send standing 20.67, moving 17.70, all 38.37
```

As the level has it, micro's left-turners spend 40.46 s a send on the link from a gate and 45.70 s between signals. With yield on amber they spend 36.12 and 39.10 s, with walker holds reckoned 39.54 and 45.27 s, and with both 34.88 and 38.37 s. Yield on amber takes the lens from 194.4 vehicle-hours to 186.8 and from 0.1 conflicts under 1 s an hour to 34.2; walker holds reckoned takes it to 1.9 and both to 34.9. Seed by seed, yield on amber cuts the time a send by 1.72 to 7.63 s from a gate and 4.45 to 8.06 s between signals, walker holds reckoned by 0.28 to 2.00 s and by -0.81 to 2.07 s, and both by 2.31 to 8.96 s and 5.05 to 8.99 s; conflicts under 1 s run 0 to 1 as the level has it, 28 to 44 with yield on amber, 0 to 3 with walker holds reckoned and 29 to 42 with both.
