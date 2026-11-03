---
name: city-engine wait-course probe
description: What letting micro's vehicles off course wait at their lane's end does to each tier's sends by turn and kind of link.
type: report
location:
  - kind: file
    value: crates/game/examples/wait-course-probe.rs
---

# city-engine wait-course probe

`crates/game/examples/wait-course-probe.rs`, in its own words: "What letting micro's vehicles off course wait at their lane's end does to each tier's sends over the hour by turn, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. The plans are the trials off, and waiting for course, an off-by-default trial in which a vehicle off course stops at its lane's end, if it can, until it can change toward its route. Each signalled movement is a left turn, straight on or a right turn as the link probe numbers them. Micro sends on a movement when a vehicle goes from its link on to the link it goes to; meso's sends are its movement's log. Micro's log gives its missed turns, its vehicles gone out of the city, its conflicts under 1 s of post-encroachment time and its crossings of a line on red. It prints, for each seed and on the mean over them, by plan, those counts and, by the kind of link and turn, the movements watched and each tier's sends a movement over the run. A probe; output is evidence about the engine, never about cities."

At f7f8dcf, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off: micro missed 168.6, gone out 3633.6, conflicts under 1 s 0.1, crossings on red 0.0
    from a gate, left: 12 movements, sends a movement micro 110.12, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 120.03, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 84.88, meso 85.95
    between signals, left: 24 movements, sends a movement micro 95.48, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 119.85, meso 114.61
    between signals, right: 24 movements, sends a movement micro 104.55, meso 111.61
   waiting for course: micro missed 0.0, gone out 2750.0, conflicts under 1 s 0.0, crossings on red 0.0
    from a gate, left: 12 movements, sends a movement micro 89.39, meso 110.22
    from a gate, straight on: 12 movements, sends a movement micro 96.50, meso 120.31
    from a gate, right: 12 movements, sends a movement micro 67.07, meso 85.95
    between signals, left: 24 movements, sends a movement micro 73.65, meso 100.86
    between signals, straight on: 24 movements, sends a movement micro 81.36, meso 114.61
    between signals, right: 24 movements, sends a movement micro 80.04, meso 111.61
```

With the trials off, micro misses 168.6 turns a run (135 to 215 over the seeds), 3633.6 of its vehicles go out of the city (3618 to 3649), and its sends a movement are within 3.8 of meso's from a gate on every seed and turn, while between signals its left turns send 3.07 to 7.24 fewer than meso's, its right turns 4.69 to 9.32 fewer, and its straight-on movements 3.01 to 8.06 more. Waiting for course misses none on any seed, but only 2750.0 go out (2612 to 2986), and every movement sends fewer than meso's on every seed: from a gate 14.03 to 30.06 fewer, between signals 22.53 to 42.82 fewer. Left turns between signals send 73.65 a movement against 95.48 with the trials off and meso's 100.86, and straight-on movements between signals 81.36 against 119.85. Neither plan has a crossing on red; conflicts under 1 s are 0.1 with the trials off and 0 waiting.
