---
name: city-engine close-call probe
description: Which movements meet in micro's conflicts under 1 s and where its gaps under 2 m lie, with and without any-lane turns
type: report
location:
  - kind: file
    value: crates/game/examples/close-call-probe.rs
---

# city-engine close-call probe

`crates/game/examples/close-call-probe.rs`, in its own words: "Where micro's close conflicts and smallest gaps come from, with and without any-lane turns, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers, as the level has it. The plans are the trials off, and any-lane turns, an off-by-default trial in which a left turn may enter any through lane of the street to its left and a right turn any of the street to its right. For each conflict micro logs under 1 s of post-encroachment time, the probe names, for each of its two vehicles, the lane across its approach it came from (the kerb lane, the inner lane or the pocket), its turn as the link probe numbers them and the lane across the link it entered, and, as the conflict is logged, where the first stands: the lane across its link it is on, how far along it, and its speed. Each step, each vehicle micro finds less than 2 m behind the vehicle ahead of it is counted by what had happened: the one ahead came onto the link by a turn in the last 3 s; or the vehicle did; or either changed lane in the last 2 s; or the one ahead is on another lane, across a junction; or none of these. It prints, for each seed and on the mean over them, by plan, the conflicts under 1 s and the vehicle-steps less than 2 m behind by what had happened, with the smallest gap seen by each; and each conflict, by seed. A probe; output is evidence about the engine, never about cities."

At 5008397, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean (smallest gaps over every seed):
   trials off: conflicts under 1 s 0.1; vehicle-steps less than 2 m behind: behind one just turned in 0.0, just turned in 0.0, lane change 0.0, across a junction 0.0, none of these 0.0
   any-lane turns: conflicts under 1 s 1.0; vehicle-steps less than 2 m behind: behind one just turned in 0.0, just turned in 0.0, lane change 0.0, across a junction 12.1 (least 1.56 m), none of these 0.0
  each conflict under 1 s:
  seed 1, any-lane turns: at 1320.8 s, pet 0.00 s; first left from the pocket into lane 0, standing on lane 0 of its link, 4.9 m along, 0.2 m/s; second straight on from the inner lane into lane 1
  seed 2, any-lane turns: at 3035.0 s, pet 0.90 s; first straight on from the inner lane into lane 1, standing on lane 1 of its link, 14.2 m along, 11.9 m/s; second left from the pocket into lane 0
  seed 3, any-lane turns: at 2715.8 s, pet 0.00 s; first left from the pocket into lane 0, standing on lane 0 of its link, 4.6 m along, 0.3 m/s; second straight on from the inner lane into lane 1
  seed 4, any-lane turns: at 2715.8 s, pet 0.00 s; first left from the pocket into lane 0, standing on lane 0 of its link, 4.6 m along, 0.3 m/s; second straight on from the inner lane into lane 1
  seed 4, any-lane turns: at 2717.8 s, pet 0.55 s; first left from the pocket into lane 0, standing on lane 0 of its link, 5.1 m along, 0.1 m/s; second straight on from the inner lane into lane 2
  seed 5, trials off: at 970.1 s, pet 0.00 s; first left from the pocket into lane 1, standing on lane 1 of its link, 1.9 m along, 19.8 m/s; second straight on from the inner lane into lane 1
  seed 5, any-lane turns: at 2715.8 s, pet 0.00 s; first left from the pocket into lane 0, standing on lane 0 of its link, 4.8 m along, 0.3 m/s; second straight on from the inner lane into lane 1
  seed 6, any-lane turns: at 1320.8 s, pet 0.00 s; first left from the pocket into lane 0, standing on lane 0 of its link, 4.9 m along, 0.2 m/s; second straight on from the inner lane into lane 1
  seed 6, any-lane turns: at 2202.3 s, pet 0.75 s; first left from the pocket into lane 0, standing on lane 0 of its link, 5.2 m along, 0.1 m/s; second straight on from the inner lane into lane 1
```

Over the eight seeds micro logs one conflict under 1 s with the trials off and eight with any-lane turns. Of those eight, seven have a left turn from the pocket into the kerb lane as one vehicle and a straight-on vehicle from the inner lane of the cross street as the other; in six the left-turner is first, logged 4.6 to 5.2 m along its new link at 0.1 to 0.3 m/s, with post-encroachment times of 0.00 s in four and 0.55 and 0.75 s in two. The eighth is a straight-on vehicle first, at 11.9 m/s, with such a left-turner second. With the trials off the one conflict is a left turn into the inner lane, first and at 19.8 m/s, against a straight-on vehicle. No vehicle is less than 2 m behind the one ahead in its own lane under either plan; with any-lane turns 12.1 vehicle-steps on the mean are less than 2 m behind one on another lane, across a junction, the smallest 1.56 m, and none with the trials off.
