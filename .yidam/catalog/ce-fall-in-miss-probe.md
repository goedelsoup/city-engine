---
name: city-engine fall-in-miss probe
description: How micro's vehicles bound right between signals still miss with letting in and falling in, by lanes off as they came on, the queue in the lane they need, how they leave and whether they fell in
type: report
location:
  - kind: file
    value: crates/game/examples/fall-in-miss-probe.rs
---

# city-engine fall-in-miss probe

`crates/game/examples/fall-in-miss-probe.rs`, in its own words: "How micro's vehicles bound right between signals miss their turn with letting in and falling in, an off-by-default trial, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8), the lens with walkers, as the level has it, letting in as the game has it, falling in on, and the whole city in view. A vehicle is watched on each link between signals whose signalled movement to the link its route goes to next is a right turn, as the link probe numbers them; it misses if it goes on to another link. As it comes on to the link the probe notes how many lanes it is from the nearest lane of the link that leads to that next link, and in that lane the queue: whether a vehicle of it overlaps or lies behind the watched vehicle's front, and how far back from the lane's end its rearmost vehicle's rear lies. As it leaves, it notes whether it stood, below 0.1 m/s, in its last 10 s on the link, its speed, and whether it changed lane on the link, and whether it fell in on the link, micro slowing it to fall in behind a vehicle in a lane nearer its course. It prints, for each seed and on the mean over them, for the vehicles sent and missed: their count by lanes off as they came on, and for those off course the share with the queue reaching back to them, the queue's mean length, the share that stood in their last 10 s, their mean speed leaving, the share that changed lane and the share that fell in. A probe; output is evidence about the engine, never about cities."

At 9301c6a, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   sent: on course 1633.38, a lane off 898.12, two off 0.00; off course, the queue reaching back to them 0.000, its length 51.0 m, stood in their last 10 s 0.959, speed leaving 8.49 m/s, changed lane 1.000, fell in 0.192
   missed: on course 0.00, a lane off 62.62, two off 0.00; off course, the queue reaching back to them 0.080, its length 104.5 m, stood in their last 10 s 0.729, speed leaving 9.32 m/s, changed lane 0.000, fell in 0.026
```

With walkers, letting in and falling in, on the mean of eight seeds over the hour, every one of the 62.62 vehicles bound right between signals that missed came on a lane off course, and none changed lane on the link. As they came on, the queue in the lane they needed reached back 104.5 m from the lane's end, between 102.3 and 107.6 m by seed, against 51.0 m for the 898.12 off course that made the turn; 0.026 of those that missed fell in on the link, against 0.192 of those that made it. 0.729 of those that missed stood in their last 10 s on the link, and they left at 9.32 m/s.
