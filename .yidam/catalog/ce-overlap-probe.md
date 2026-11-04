---
name: city-engine overlap probe
description: Where micro's overlapping vehicles come from when keeping a junction clear over route seeds
type: report
location:
  - kind: file
    value: crates/game/examples/overlap-probe.rs
---

# city-engine overlap probe

`crates/game/examples/overlap-probe.rs`, in its own words: "Where micro's overlapping vehicles come from when keeping a junction clear, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers, as the level has it, and any-lane turns, an off-by-default trial in which a turn may enter any through lane of the street it turns onto. The plans are keeping clear, an off-by-default trial in which a vehicle that can still stop comfortably holds at its line while the lane past it has no room at its start, its rearmost vehicle's rear near the start and that vehicle all but standing; and keeping clear by rest, an off-by-default refinement in which the room is judged by where that rear would come to rest braking at the vehicle's own b. Each step, each vehicle micro finds behind the vehicle ahead of it by a gap under zero is counted; for the first step of each such pair, the probe names, for the vehicle behind, the lane across its link it is on, how far short of its lane's end, its speed, how long it has stood under 1 m/s, how it came onto its link, and its last lane change within 10 s, from which lane across its link and how long before; and for the vehicle ahead, whether it is on the same lane, the lane across its link it is on, where its rear is along that lane, its speed, and how it came onto its link and how long before. It prints, for each seed and on the mean over them, by plan, the vehicle-steps and pairs with a gap under zero and the least gap; and each pair, by seed. A probe; output is evidence about the engine, never about cities."

At 0b32d6c, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean (least gap over every seed):
   keeping clear: vehicle-steps with a gap under zero 0.0, pairs 0.0, least gap none
   keeping clear by rest: vehicle-steps with a gap under zero 1.2, pairs 0.2, least gap -1.27 m
  each pair with a gap under zero:
  seed 3, keeping clear by rest: at 3151.5 s, gap -1.27 m; behind on the pocket of link 10, 3.0 m short of its end at 0.0 m/s, stood 30.2 s, came on left from link 37 42.8 s before, changed lane from the inner lane 0.10 s before; ahead on another lane, on the kerb lane of link 42, rear -4.0 m along at 5.5 m/s, came on left from link 10 0.2 s before
  seed 5, keeping clear by rest: at 361.5 s, gap -1.27 m; behind on the pocket of link 13, 3.0 m short of its end at 0.0 m/s, stood 4.1 s, came on right from link 45 16.4 s before, changed lane from the inner lane 0.10 s before; ahead on another lane, on the kerb lane of link 38, rear -4.0 m along at 5.5 m/s, came on left from link 13 0.2 s before
```

With any-lane turns, keeping clear judged as the lane stands finds no vehicle behind another by a gap under zero on any seed. Keeping clear judged by rest finds one pair on each of seeds 3 and 5, each for 5 vehicle-steps, at -1.27 m, and the two are alike. The vehicle behind had stood 3.0 m short of its line on the inner lane, 30.2 s on seed 3 and 4.1 s on seed 5, and changed lane into the pocket 0.10 s before; the vehicle ahead had turned left out of that pocket into the kerb lane of the street to its left 0.2 s before, at 5.5 m/s, its rear 4.0 m short of that lane's start.
