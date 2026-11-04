---
name: city-engine right-miss probe
description: How micro's vehicles bound right between signals with walkers and letting in miss, by lanes off as they came on, the queue in the lane they need and how they leave
type: report
location:
  - kind: file
    value: crates/game/examples/right-miss-probe.rs
---

# city-engine right-miss probe

`crates/game/examples/right-miss-probe.rs`, in its own words: "How micro's vehicles bound right between signals miss their turn with letting in, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8), the lens with walkers, as the level has it, letting in as the game has it, and the whole city in view. A vehicle is watched on each link between signals whose signalled movement to the link its route goes to next is a right turn, as the link probe numbers them; it misses if it goes on to another link. As it comes on to the link the probe notes how many lanes it is from the nearest lane of the link that leads to that next link, and in that lane the queue: whether a vehicle of it overlaps or lies behind the watched vehicle's front, and how far back from the lane's end its rearmost vehicle's rear lies. As it leaves, it notes whether it stood, below 0.1 m/s, in its last 10 s on the link, its speed, and whether it changed lane on the link. It prints, for each seed and on the mean over them, for the vehicles sent and missed: their count by lanes off as they came on, and for those off course the share with the queue reaching back to them, the queue's mean length, the share that stood in their last 10 s, their mean speed leaving, and the share that changed lane. A probe; output is evidence about the engine, never about cities."

At 13ac648, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   sent: on course 1635.12, a lane off 881.38, two off 0.00; off course, the queue reaching back to them 0.000, its length 50.1 m, stood in their last 10 s 0.959, speed leaving 8.46 m/s, changed lane 1.000
   missed: on course 0.00, a lane off 82.75, two off 0.00; off course, the queue reaching back to them 0.063, its length 89.9 m, stood in their last 10 s 0.613, speed leaving 11.15 m/s, changed lane 0.000
```

With walkers and letting in as the game has it, of the vehicles bound right between signals over the hour on the mean of eight seeds, 1635.12 came on in a lane leading to the turn and 881.38 a lane off, none two lanes off, and every one of the 82.75 that missed came on a lane off. None of those that missed changed lane on the link, against all of those off course that made the turn. As those that missed came on, the queue in the lane they needed reached back 89.9 m from the lane's end on the mean, against 50.1 m for those off course that made the turn, and reached back past their own front for 0.063 of them; 0.613 of them stood in their last 10 s on the link, against 0.959, and they left at 11.15 m/s, against 8.46.
