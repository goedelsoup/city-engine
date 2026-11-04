---
name: city-engine seen-leader probe
description: Keeping clear and keeping clear by rest once a leader still over the junction is never hidden, by route seed, at the busiest hour
type: report
location:
  - kind: file
    value: crates/game/examples/seen-leader-probe.rs
---

# city-engine seen-leader probe

`crates/game/examples/seen-leader-probe.rs`, in its own words: "What keeping a junction clear does with any-lane turns, judged as the lane stands and by where the lane's rearmost vehicle would come to rest, now that the hold never hides a leader whose rear is still over the junction: to micro's conflicts, misses and smallest gap and to each tier's sends over the hour by turn, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. The plans are the trials off; any-lane turns, an off-by-default trial in which a turn may enter any through lane of the street it turns onto, not only the nearest; any-lane turns with keeping clear, an off-by-default trial in which a vehicle that can still stop comfortably holds at its line while the lane past it has no room at its start, its rearmost vehicle's rear near the start and that vehicle all but standing; and any-lane turns with keeping clear by rest, an off-by-default refinement in which the room is judged by where that rear would come to rest braking at the vehicle's own b. Each signalled movement is a left turn, straight on or a right turn as the link probe numbers them. Micro sends on a movement when a vehicle goes from its link on to the link it goes to; meso's sends are its movement's log. Micro's log gives its missed turns, its vehicles gone out of the city, its lane changes, its conflicts under 1 s of post-encroachment time, its crossings of a line on red and its smallest gap; a vehicle's braking in a step is its loss of speed over the step; a vehicle-step on a junction is one with its rear still short of the start of a lane off an inner junction and its speed under 1 m/s. It prints, for each seed and on the mean over them, by plan, those counts, the hardest braking and, by the kind of link and turn, the movements watched and each tier's sends a movement over the run. A probe; output is evidence about the engine, never about cities."

At 511789a, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off: micro missed 168.6, gone out 3633.6, lane changes 6517.2, conflicts under 1 s 0.1, crossings on red 0.0, smallest gap 2.14 m, hardest braking 19.40 m/s², vehicle-steps standing on a junction 806.4
    from a gate, left: 12 movements, sends a movement micro 110.12, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.03, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 84.88, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.48, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 119.85, meso 114.61
    between signals, right: 24 movements, sends a movement micro 104.55, meso 111.61
   any-lane turns: micro missed 118.8, gone out 3623.1, lane changes 6528.0, conflicts under 1 s 1.0, crossings on red 0.0, smallest gap 1.93 m, hardest braking 18.78 m/s², vehicle-steps standing on a junction 1174.1
    from a gate, left: 12 movements, sends a movement micro 110.57, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.12, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 83.76, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.52, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 118.01, meso 114.61
    between signals, right: 24 movements, sends a movement micro 107.53, meso 111.61
   keeping clear: micro missed 116.5, gone out 3621.2, lane changes 6519.6, conflicts under 1 s 0.4, crossings on red 0.0, smallest gap 2.14 m, hardest braking 19.09 m/s², vehicle-steps standing on a junction 958.5
    from a gate, left: 12 movements, sends a movement micro 110.80, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 119.44, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 84.01, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.15, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 118.08, meso 114.61
    between signals, right: 24 movements, sends a movement micro 107.40, meso 111.61
   keeping clear by rest: micro missed 119.2, gone out 3618.4, lane changes 6521.0, conflicts under 1 s 0.2, crossings on red 0.0, smallest gap 0.76 m, hardest braking 56.31 m/s², vehicle-steps standing on a junction 778.1
    from a gate, left: 12 movements, sends a movement micro 110.47, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 119.96, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 83.68, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.34, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 117.88, meso 114.61
    between signals, right: 24 movements, sends a movement micro 107.64, meso 111.61
```

With the fix at f697456, so that keeping clear never counts a lane as without room while its rearmost vehicle's rear is still short of its start, keeping clear judged as the lane stands gives the same means as before the fix on every count: micro missed 116.5, conflicts under 1 s 0.4 (3 over the seeds, against 8 with any-lane turns alone), smallest gap 2.14 m and no seed under 2.13 m, and 958.5 vehicle-steps standing on a junction, fewer than any-lane turns alone on every seed. Keeping clear judged by rest no longer overlaps on seeds 3 and 5 (2.14 m and 2.17 m) but now overlaps on seeds 2 and 8, at -3.03 m and -3.76 m, with hardest braking 107.75 m/s² and 220.90 m/s² on those seeds; it has 2 conflicts under 1 s, both on seed 8, misses 119.2 on the mean, and 778.1 vehicle-steps standing on a junction, against 806.4 with every trial off.
