---
name: city-engine any-lane probe
description: What letting a turn enter any through lane of the street it turns onto does to micro's misses, conflicts and sends, with and without letting in
type: report
location:
  - kind: file
    value: crates/game/examples/any-lane-probe.rs
---

# city-engine any-lane probe

`crates/game/examples/any-lane-probe.rs`, in its own words: "What letting a turn enter any through lane of the street it turns onto does to each tier's sends over the hour by turn, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. The plans are the trials off; any-lane turns, an off-by-default trial in which a left turn may enter any through lane of the street to its left and a right turn any of the street to its right, not only the nearest; letting in, an off-by-default trial in which the nearest vehicle wholly behind one refused a lane nearer its course holds back from its rear while it comfortably can; and both. Each signalled movement is a left turn, straight on or a right turn as the link probe numbers them. Micro sends on a movement when a vehicle goes from its link on to the link it goes to; meso's sends are its movement's log. Micro's log gives its missed turns, its vehicles gone out of the city, its lane changes, its conflicts under 1 s of post-encroachment time, its crossings of a line on red and its smallest gap; a vehicle's braking in a step is its loss of speed over the step. It prints, for each seed and on the mean over them, by plan, those counts, the hardest braking and, by the kind of link and turn, the movements watched and each tier's sends a movement over the run. A probe; output is evidence about the engine, never about cities."

At 2c743b7, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off: micro missed 168.6, gone out 3633.6, lane changes 6517.2, conflicts under 1 s 0.1, crossings on red 0.0, smallest gap 2.14 m, hardest braking 19.40 m/s²
    from a gate, left: 12 movements, sends a movement micro 110.12, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.03, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 84.88, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.48, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 119.85, meso 114.61
    between signals, right: 24 movements, sends a movement micro 104.55, meso 111.61
   any-lane turns: micro missed 118.8, gone out 3623.1, lane changes 6528.0, conflicts under 1 s 1.0, crossings on red 0.0, smallest gap 1.93 m, hardest braking 18.78 m/s²
    from a gate, left: 12 movements, sends a movement micro 110.57, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.12, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 83.76, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.52, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 118.01, meso 114.61
    between signals, right: 24 movements, sends a movement micro 107.53, meso 111.61
   letting in: micro missed 127.6, gone out 3625.4, lane changes 6673.9, conflicts under 1 s 0.2, crossings on red 0.0, smallest gap 2.12 m, hardest braking 20.36 m/s²
    from a gate, left: 12 movements, sends a movement micro 108.89, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.97, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 85.20, meso 85.95
    between signals, left: 24 movements, sends a movement micro 97.35, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 117.40, meso 114.61
    between signals, right: 24 movements, sends a movement micro 104.85, meso 111.61
   both: micro missed 92.8, gone out 3610.4, lane changes 6689.5, conflicts under 1 s 1.2, crossings on red 0.0, smallest gap 1.95 m, hardest braking 19.41 m/s²
    from a gate, left: 12 movements, sends a movement micro 110.41, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.90, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 83.35, meso 85.95
    between signals, left: 24 movements, sends a movement micro 96.99, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 116.76, meso 114.61
    between signals, right: 24 movements, sends a movement micro 107.48, meso 111.61
```

Meso's sends are the same under every plan, as the trial leaves its movements and their lane counts unchanged. With any-lane turns micro misses 118.8 turns on the mean against 168.6 with the trials off, fewer on every seed, and 92.8 with letting in as well, fewer than letting in alone (127.6) on seven seeds. Between signals its right turn sends 107.53 a movement against 104.55, more on every seed, and meso's 111.61; its left turn 95.52 against 95.48, and straight on 118.01 against 119.85 and meso's 114.61. Gone out is 3623.1 against 3633.6, and 3610.4 with both. Lane changes barely move, 6528.0 against 6517.2. But conflicts under 1 s rise from one over the eight seeds with the trials off to eight with any-lane turns, on six seeds, and ten with both; the smallest gap is 1.93 m on the mean against 2.14 m, 1.56 m on two seeds. The hardest braking by speed lost is 18.78 m/s² against 19.40 m/s².
