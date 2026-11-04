---
name: city-engine left-miss probe
description: How micro's vehicles bound left between signals miss their turn with walkers, letting in and falling in as the game has them, by lanes off, the queue in the lane they need, and whether they were let in or fell in
type: report
location:
  - kind: file
    value: crates/game/examples/left-miss-probe.rs
---

# city-engine left-miss probe

`crates/game/examples/left-miss-probe.rs`, in its own words: "How micro's vehicles bound left between signals miss their turn on the game as it stands, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8), the lens with walkers, as the level has it, letting in and falling in as the game has them, and the whole city in view. A vehicle is watched on each link between signals whose signalled movement to the link its route goes to next is a left turn, as the link probe numbers them; it misses if it goes on to another link. As it comes on to the link the probe notes how many lanes it is from the nearest lane of the link that leads to that next link, and in that lane the queue: whether a vehicle of it overlaps or lies behind the watched vehicle's front, and how far back from the lane's end its rearmost vehicle's rear lies. As it leaves, it notes whether it stood, below 0.1 m/s, in its last 10 s on the link, its speed, whether it changed lane on the link, whether it fell in on the link, micro slowing it to fall in behind a vehicle in a lane nearer its course, and whether a vehicle held back on the link to let it in. It prints, for each seed and on the mean over them, for the vehicles sent and missed: their count by lanes off as they came on, and for those off course the share with the queue reaching back to them, the queue's mean length, the share that stood in their last 10 s, their mean speed leaving, the share that changed lane, the share that fell in and the share let in for. A probe; output is evidence about the engine, never about cities."

At 7f2b6fc, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   sent: on course 829.38, a lane off 654.75, two off 869.62; off course, the queue reaching back to them 0.003, its length 44.4 m, stood in their last 10 s 0.717, speed leaving 8.30 m/s, changed lane 1.000, fell in 0.124, let in for 0.071
   missed: on course 0.00, a lane off 10.75, two off 23.50; off course, the queue reaching back to them 0.252, its length 112.5 m, stood in their last 10 s 0.529, speed leaving 7.61 m/s, changed lane 0.653, fell in 0.102, let in for 0.745
```

With walkers, letting in and falling in as the game has them, on the mean of eight seeds over the hour, the vehicles bound left between signals that missed numbered 34.25, all off course as they came on, 10.75 a lane off and 23.50 two off. For those off course that missed, the queue in the nearest lane leading to the turn lay 112.5 m back from the lane's end, against 44.4 m for those sent; 0.745 had a vehicle hold back to let them in, against 0.071; 0.653 changed lane, against 1.000; 0.102 fell in, against 0.124; and 0.529 stood in their last 10 s, against 0.717.
