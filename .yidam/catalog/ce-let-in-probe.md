---
name: city-engine let-in probe
description: What letting micro's vehicles in as they change toward their route does, alone and with waiting for course, to each tier's sends by turn and kind of link.
type: report
location:
  - kind: file
    value: crates/game/examples/let-in-probe.rs
---

# city-engine let-in probe

`crates/game/examples/let-in-probe.rs`, in its own words: "What letting micro's vehicles in, as they change toward their route, does to each tier's sends over the hour by turn, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. The plans are the trials off; letting in, an off-by-default trial in which the nearest vehicle wholly behind one refused a lane nearer its course holds back from its rear while it comfortably can; waiting for course, an off-by-default trial in which a vehicle off course stops at its lane's end, if it can, until it can change toward its route; and both. Each signalled movement is a left turn, straight on or a right turn as the link probe numbers them. Micro sends on a movement when a vehicle goes from its link on to the link it goes to; meso's sends are its movement's log. Micro's log gives its missed turns, its vehicles gone out of the city, its conflicts under 1 s of post-encroachment time and its crossings of a line on red. It prints, for each seed and on the mean over them, by plan, those counts and, by the kind of link and turn, the movements watched and each tier's sends a movement over the run. A probe; output is evidence about the engine, never about cities."

At fd3d0b8, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off: micro missed 168.6, gone out 3633.6, conflicts under 1 s 0.1, crossings on red 0.0
    from a gate, left: 12 movements, sends a movement micro 110.12, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.03, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 84.88, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.48, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 119.85, meso 114.61
    between signals, right: 24 movements, sends a movement micro 104.55, meso 111.61
   letting in: micro missed 127.6, gone out 3625.4, conflicts under 1 s 0.2, crossings on red 0.0
    from a gate, left: 12 movements, sends a movement micro 108.89, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.97, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 85.20, meso 85.95
    between signals, left: 24 movements, sends a movement micro 97.35, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 117.40, meso 114.61
    between signals, right: 24 movements, sends a movement micro 104.85, meso 111.61
   waiting for course: micro missed 0.0, gone out 2750.0, conflicts under 1 s 0.0, crossings on red 0.0
    from a gate, left: 12 movements, sends a movement micro 89.39, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 96.50, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 67.07, meso 85.95
    between signals, left: 24 movements, sends a movement micro 73.65, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 81.36, meso 114.61
    between signals, right: 24 movements, sends a movement micro 80.04, meso 111.61
   both: micro missed 0.0, gone out 3342.0, conflicts under 1 s 0.8, crossings on red 0.0
    from a gate, left: 12 movements, sends a movement micro 104.18, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 112.57, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 79.12, meso 85.95
    between signals, left: 24 movements, sends a movement micro 90.42, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 104.42, meso 114.61
    between signals, right: 24 movements, sends a movement micro 99.82, meso 111.61
```

Letting in alone cuts micro's missed turns from 168.6 a run to 127.6, fewer on seven of the eight seeds and as many on the eighth (by 0 to 93), and the vehicles gone out of the city stay at 3625.4 against 3633.6 (30 fewer to 19 more by seed); left turns between signals send 97.35 a movement against 95.48 with the trials off and meso's 100.86, and no movement's sends a movement change by more than 5.30 on any seed. Conflicts under 1 s are 0.2 against 0.1. Waiting for course with letting in misses none, like waiting alone, and sends out 3342.0 (2736 to 3563), more than waiting alone on every seed (by 97 to 752) and fewer than the trials off on every seed (by 67 to 897), with 0.8 conflicts under 1 s (0 to 4). Every movement still sends fewer than meso's on the mean, between signals left turns 90.42 a movement and straight on 104.42.
