---
name: city-engine keep-clear probe
description: What keeping a junction clear does to any-lane turns' conflicts, misses and sends over route seeds
type: report
location:
  - kind: file
    value: crates/game/examples/keep-clear-probe.rs
---

# city-engine keep-clear probe

`crates/game/examples/keep-clear-probe.rs`, in its own words: "What keeping a junction clear does, with turns entering the nearest through lane and with any-lane turns, to micro's conflicts, misses and smallest gap and to each tier's sends over the hour by turn, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. The plans are the trials off; keeping clear, an off-by-default trial in which a vehicle that can still stop comfortably holds at its line while the lane past it has no room at its start; any-lane turns, an off-by-default trial in which a turn may enter any through lane of the street it turns onto, not only the nearest; and both. Each signalled movement is a left turn, straight on or a right turn as the link probe numbers them. Micro sends on a movement when a vehicle goes from its link on to the link it goes to; meso's sends are its movement's log. Micro's log gives its missed turns, its vehicles gone out of the city, its lane changes, its conflicts under 1 s of post-encroachment time, its crossings of a line on red and its smallest gap; a vehicle's braking in a step is its loss of speed over the step; a vehicle-step on a junction is one with its rear still short of the start of a lane off an inner junction and its speed under 1 m/s. It prints, for each seed and on the mean over them, by plan, those counts, the hardest braking and, by the kind of link and turn, the movements watched and each tier's sends a movement over the run. A probe; output is evidence about the engine, never about cities."

At 68ca686, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off: micro missed 168.6, gone out 3633.6, lane changes 6517.2, conflicts under 1 s 0.1, crossings on red 0.0, smallest gap 2.14 m, hardest braking 19.40 m/s², vehicle-steps standing on a junction 806.4
    from a gate, left: 12 movements, sends a movement micro 110.12, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.03, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 84.88, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.48, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 119.85, meso 114.61
    between signals, right: 24 movements, sends a movement micro 104.55, meso 111.61
   keeping clear: micro missed 167.9, gone out 3633.0, lane changes 6514.2, conflicts under 1 s 0.1, crossings on red 0.0, smallest gap 2.14 m, hardest braking 19.40 m/s², vehicle-steps standing on a junction 741.6
    from a gate, left: 12 movements, sends a movement micro 110.02, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 119.98, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 85.01, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.38, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 119.78, meso 114.61
    between signals, right: 24 movements, sends a movement micro 104.52, meso 111.61
   any-lane turns: micro missed 118.8, gone out 3623.1, lane changes 6528.0, conflicts under 1 s 1.0, crossings on red 0.0, smallest gap 1.93 m, hardest braking 18.78 m/s², vehicle-steps standing on a junction 1174.1
    from a gate, left: 12 movements, sends a movement micro 110.57, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.12, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 83.76, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.52, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 118.01, meso 114.61
    between signals, right: 24 movements, sends a movement micro 107.53, meso 111.61
   both: micro missed 116.5, gone out 3621.2, lane changes 6519.6, conflicts under 1 s 0.4, crossings on red 0.0, smallest gap 2.14 m, hardest braking 19.09 m/s², vehicle-steps standing on a junction 958.5
    from a gate, left: 12 movements, sends a movement micro 110.80, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 119.44, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 84.01, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.15, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 118.08, meso 114.61
    between signals, right: 24 movements, sends a movement micro 107.40, meso 111.61
```

Meso's sends are the same under every plan, as neither trial changes its movements. Keeping clear alone barely moves micro: misses 167.9 against 168.6, the one conflict under 1 s on seed 5 kept, the smallest gap 2.14 m as before, and vehicle-steps standing on a junction 741.6 against 806.4, fewer on six seeds and more on two. With any-lane turns, keeping clear as well brings conflicts under 1 s from eight over the eight seeds (one, one, one, two, one, two, none, none) to three (one on seed 2, two on seed 6), against one with the trials off; the smallest gap from 1.93 m on the mean to 2.14 m, its least 2.13 m on two seeds against 1.56 m; and vehicle-steps standing on a junction from 1174.1 to 958.5, fewer on every seed, though still above the 806.4 of the trials off. Misses are 116.5 against 118.8, fewer on three seeds, more by one on two and the same on three. Sends barely move: between signals the right turn sends 107.40 a movement against 107.53, the left 95.15 against 95.52, straight on 118.08 against 118.01. Gone out is 3621.2 against 3623.1, and the hardest braking by speed lost 19.09 m/s² against 18.78 m/s².
