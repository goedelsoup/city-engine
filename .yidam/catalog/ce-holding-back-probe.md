---
name: city-engine holding-back probe
description: Who micro holds back to let a vehicle in with walkers over the busiest hour, by state and distance to the lane's end, and whether the vehicle let in gets in
type: report
location:
  - kind: file
    value: crates/game/examples/holding-back-probe.rs
---

# city-engine holding-back probe

`crates/game/examples/holding-back-probe.rs`, in its own words: "Who holds back to let a vehicle in, and whether it gets in, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8), the lens with walkers, as the level has it, letting in as the game has it, and the whole city in view. Each step it reads the vehicles micro held back and the one each let in, and adds the step to the holder, by whether it stands, below 0.1 m/s, by whether the one let in stands, and by how far that one's front is short of its lane's end, under 20 m, 20 to 60 m or farther. It follows each vehicle let in from the first step one holds back for it: it gets in if it changes lane on its link, and goes on if it leaves that link in the lane it had, and the holding for it, in vehicle-seconds, is counted to that outcome. It prints, for each seed and on the mean over them, the holders' vehicle-seconds by kind, the vehicles let in by outcome, and the holding each outcome took. A probe; output is evidence about the engine, never about cities."

At b99b23e, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   holder standing, the one let in standing: under 20 m 239.7, 20 to 60 m 54.2, farther 0.1
   holder standing, the one let in moving: under 20 m 64.5, 20 to 60 m 29.4, farther 6.9
   holder moving, the one let in standing: under 20 m 41.6, 20 to 60 m 6.2, farther 0.0
   holder moving, the one let in moving: under 20 m 121.3, 20 to 60 m 52.1, farther 30.8
   let in: got in 130.4 with holding 396.1; went on 293.6 with holding 248.3; still beside at the end 3.4 with holding 2.3
```

With walkers and letting in as the game has it, the vehicles micro holds back to let one in take 646.8 vehicle-seconds over the hour on the mean of eight seeds, against the 8.364 s a vehicle entered, some 32 thousand vehicle-seconds over the 3850 vehicles entered, that the let-in-cost probe found letting in adds. Most of the holding is behind a vehicle within 20 m of its lane's end: 239.7 with both standing, 121.3 with both moving, 64.5 with the holder standing and the other moving and 41.6 the other way. Of the vehicles held back for, 130.4 get in, with 396.1 vehicle-seconds of holding, and 293.6 go on in the lane they had, with 248.3; 3.4 are still beside at the end. More go on than get in on every seed.
