---
name: city-engine amber-conflict probe
description: An example that sorts micro's close conflicts in the starter city, as the level has it and with micro's yield-on-amber trial, by the turns of the two vehicles that meet, and those with one left-turner by its place, the line states, post-encroachment time and speeds, with left-turners crossing on amber, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/amber-conflict-probe.rs
---

# city-engine amber-conflict probe

`crates/game/examples/amber-conflict-probe.rs`, in its own words: "Which vehicles meet in micro's close conflicts, as the level has it and with yield on amber (`Game::set_yield_on_amber`), in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers. A close conflict is an arrival at a conflict point by the other stream with a post-encroachment time under 1 s, from micro's log. Each vehicle's turn at the junction, left, straight on or right as the link probe numbers them, is noted as it goes from one link on to the next. Each close conflict is sorted by the turns of the first vehicle to use the point and the second; and those with one left-turner, by whether it was first or second, and, by micro's log of crossings, by the state of the left-turner's line and of the other's as each crossed it, green, amber or red, with their speeds then, and by post-encroachment time, 0 (the first still on the point), under 0.5 s, or 0.5 to 1 s. It also counts left-turners that crossed their line on amber. It prints, for each seed and on the mean over them, by plan, the close conflicts, those by the two turns, those with one left-turner by its place and the line states of it and the other, by post-encroachment time, the mean speed of each as it crossed, and the left-turners crossing on amber. A probe; output is evidence about the engine, never about cities."

At 82cc708, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    as the level has it: close conflicts 0.1; left-turners crossing on amber 99.5
      first left: second left 0.0, straight on 0.1, right 0.0, unknown 0.0
      first straight on: second left 0.0, straight on 0.0, right 0.0, unknown 0.0
      first right: second left 0.0, straight on 0.0, right 0.0, unknown 0.0
      first unknown: second left 0.0, straight on 0.0, right 0.0, unknown 0.0
      with one left-turner, 0.1: it first 0.1
        by post-encroachment time: 0 s 0.1, under 0.5 s 0.0, 0.5 to 1 s 0.0; mean speed crossing, the left-turner 19.8 m/s, the other 19.9 m/s
        the left-turner on green: the other on green 0.1, amber 0.0, red 0.0
        the left-turner on amber: the other on green 0.0, amber 0.0, red 0.0
        the left-turner on red: the other on green 0.0, amber 0.0, red 0.0
    yield on amber: close conflicts 34.2; left-turners crossing on amber 279.2
      first left: second left 33.9, straight on 0.2, right 0.0, unknown 0.0
      first straight on: second left 0.1, straight on 0.0, right 0.0, unknown 0.0
      first right: second left 0.0, straight on 0.0, right 0.0, unknown 0.0
      first unknown: second left 0.0, straight on 0.0, right 0.0, unknown 0.0
      with one left-turner, 0.4: it first 0.2
        by post-encroachment time: 0 s 0.2, under 0.5 s 0.0, 0.5 to 1 s 0.1; mean speed crossing, the left-turner 19.8 m/s, the other 18.8 m/s
        the left-turner on green: the other on green 0.4, amber 0.0, red 0.0
        the left-turner on amber: the other on green 0.0, amber 0.0, red 0.0
        the left-turner on red: the other on green 0.0, amber 0.0, red 0.0
```

As the level has it, micro has 0.1 close conflicts an hour, 0 to 1 seed by seed, a left-turner first and a vehicle going straight on second. With yield on amber it has 34.2, 28 to 44 seed by seed, and 33.9 of them are a left-turner first and a left-turner second, 28 to 41 seed by seed; a left-turner and a vehicle going straight on meet in 0.3, 0 to 3 seed by seed, and no close conflict has a vehicle turning right or a turn the probe did not see. Left-turners cross their line on amber 99.5 times an hour as the level has it, 91 to 107 seed by seed, and 279.2 times with yield on amber, 261 to 300. The line states, speeds and post-encroachment times are sorted only for close conflicts with one left-turner, 0.1 and 0.4 an hour, and so say nothing of those between two left-turners.
