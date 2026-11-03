---
name: city-engine left-lane-miss probe
description: How micro's left-turners that come on outside the pocket reach it or miss the turn, by how they came on
type: report
location:
  - kind: file
    value: crates/game/examples/left-lane-miss-probe.rs
---

# city-engine left-lane-miss probe

`crates/game/examples/left-lane-miss-probe.rs`, in its own words: "How micro's left-turners that come on to their link outside the pocket reach it or miss the turn, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and lanes are the left-lane probe's. Each left-turner is counted by the lane it was first seen in on the link and how it came on: by a left turn, straight on or by a right turn from the link before, or from outside the lens. It is sent if it goes on to the left turn's link, misses if it goes on to another, and is held if still on the link at the end. For each one that came on outside the pocket, the probe notes its distance to the line when first seen, whether it reached the pocket, whether it stood outside it, and the steps micro kept it from a lane nearer its course, by why. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched and, a left turn, the left-turners by how and where they came on, sent, missed and held; and, for those that came on outside the pocket and were sent or missed, the mean distance when first seen, the share that stood outside the pocket, and the steps kept a left-turner by why. A probe; output is evidence about the engine, never about cities."

At 465651e, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns
      from outside, pocket: came on 111.72, sent 110.12, missed 0.00, held 1.59
      came on outside the pocket and sent: 0.00, first seen 0.0 m out, reached the pocket 0.000, stood outside it 0.000; steps kept busy 0.0, no room 0.0, own braking 0.0, follower 0.0, across 0.0, incentive 0.0
      came on outside the pocket and missed: 0.00, first seen 0.0 m out, reached the pocket 0.000, stood outside it 0.000; steps kept busy 0.0, no room 0.0, own braking 0.0, follower 0.0, across 0.0, incentive 0.0
    between signals: 24 left turns
      by a left turn, inner lane: came on 27.01, sent 25.80, missed 0.79, held 0.42
      straight on, kerb lane: came on 0.04, sent 0.01, missed 0.03, held 0.00
      straight on, inner lane: came on 0.59, sent 0.51, missed 0.08, held 0.01
      straight on, pocket: came on 35.07, sent 34.51, missed 0.00, held 0.56
      by a right turn, kerb lane: came on 37.18, sent 34.66, missed 2.02, held 0.51
      came on outside the pocket and sent: 60.97, first seen 119.8 m out, reached the pocket 1.000, stood outside it 0.022; steps kept busy 0.0, no room 10.1, own braking 3.2, follower 0.7, across 1.2, incentive 0.0
      came on outside the pocket and missed: 2.91, first seen 119.7 m out, reached the pocket 0.000, stood outside it 0.966; steps kept busy 0.1, no room 573.1, own braking 87.0, follower 46.4, across 0.7, incentive 0.0
```

From a gate every left-turner comes on in the pocket and none misses. Between signals, a left turn's left-turners come on straight on in the pocket 35.07 and miss none; by a left turn in the inner lane 27.01 (25.33 to 28.88 over the seeds) and miss 0.79 (0.50 to 1.00); by a right turn in the kerb lane 37.18 (35.79 to 39.21) and miss 2.02 (1.25 to 2.46); and straight on in the inner or kerb lane 0.63, missing 0.11. Of those that came on outside the pocket, the 60.97 sent all reached it, 0.022 of them stood outside it, and micro kept each from a lane nearer its course for 10.1 steps for want of room, 3.2 for its own braking, 0.7 for its follower and 1.2 for a vehicle across. The 2.91 that missed (1.88 to 3.71) never reached the pocket, 0.966 (0.933 to 1.000) stood outside it, and each was kept 573.1 steps (543.8 to 610.2) for want of room, 87.0 for its own braking and 46.4 for its follower. A step is 0.05 s, so 573.1 steps is 28.7 s.
