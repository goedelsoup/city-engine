---
name: city-engine let-in-miss probe
description: Why micro's vehicles still miss their turn when let in: misses by turn, and for those kept from a lane nearer their course, where and why they were last kept and whether the lane beside stood.
type: report
location:
  - kind: file
    value: crates/game/examples/let-in-miss-probe.rs
---

# city-engine let-in-miss probe

`crates/game/examples/let-in-miss-probe.rs`, in its own words: "Why micro's vehicles still miss their turn when they are let in, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers, as the level has it. The plans are the trials off, and letting in, an off-by-default trial in which the nearest vehicle wholly behind one refused a lane nearer its course holds back from its rear while it comfortably can. A vehicle is watched on each link whose movement to the link its route goes to next is signalled, a left turn, straight on or a right turn as the link probe numbers them. It misses if it goes on to another link. Each step micro keeps it, by a reason other than incentive, from a lane of its link nearer one that leads to that next link than its own, the probe notes the reason, its distance to its lane's end, and whether the vehicles in that lane beside it, any overlapping it, all stand. For each vehicle that missed or was sent after being kept so, it notes its distance when first kept and, at the last step kept, the reason and whether the lane beside stood. It prints, for each seed and on the mean over them, by plan and kind of link, by turn the misses, and for the kept that missed and were sent, their count, mean distance when first and last kept, the share last kept beside a standing lane, and the share last kept by each reason. A probe; output is evidence about the engine, never about cities."

At eee66d6, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off:
    from a gate: missed left 0.00, straight on 0.00, right 8.75
      kept and sent: 0.12, first kept 198.0 m out, last 0.4 m out, last beside a standing lane 0.000; last kept by busy 0.000, no room 0.000, own braking 0.000, follower 1.000, across 0.000
      kept and missed: 8.75, first kept 198.0 m out, last 0.3 m out, last beside a standing lane 0.514; last kept by busy 0.000, no room 0.771, own braking 0.229, follower 0.000, across 0.000
    between signals: missed left 69.88, straight on 0.00, right 90.00
      kept and sent: 1038.12, first kept 119.2 m out, last 112.8 m out, last beside a standing lane 0.000; last kept by busy 0.006, no room 0.776, own braking 0.030, follower 0.003, across 0.185
      kept and missed: 159.88, first kept 118.9 m out, last 0.2 m out, last beside a standing lane 0.747; last kept by busy 0.000, no room 0.922, own braking 0.070, follower 0.009, across 0.000
   letting in:
    from a gate: missed left 0.00, straight on 0.00, right 5.62
      kept and sent: 0.12, first kept 198.0 m out, last 0.4 m out, last beside a standing lane 0.000; last kept by busy 0.000, no room 0.000, own braking 0.000, follower 1.000, across 0.000
      kept and missed: 5.62, first kept 198.0 m out, last 0.3 m out, last beside a standing lane 0.489; last kept by busy 0.000, no room 0.800, own braking 0.178, follower 0.022, across 0.000
    between signals: missed left 39.25, straight on 0.00, right 82.75
      kept and sent: 1096.50, first kept 119.2 m out, last 105.0 m out, last beside a standing lane 0.000; last kept by busy 0.005, no room 0.724, own braking 0.098, follower 0.002, across 0.171
      kept and missed: 122.00, first kept 118.9 m out, last 0.2 m out, last beside a standing lane 0.764; last kept by busy 0.000, no room 0.900, own braking 0.091, follower 0.009, across 0.000
```

No vehicle misses a straight-on movement under either plan. From a gate only right turns miss, 8.75 a run with the trials off and 5.62 letting in. Between signals, with the trials off, left turns miss 69.88 and right turns 90.00; letting in, left turns 39.25, fewer on every seed (by 3 to 57), and right turns 82.75, between 15 fewer and 7 more by seed. Every vehicle that misses between signals was first kept from a lane nearer its course 118.9 m out, as it came on to the 120 m link, and last kept 0.2 m out under both plans; at the last step kept the lane beside it stood in 0.747 of them with the trials off (0.689 to 0.819 over the seeds) and 0.764 letting in (0.709 to 0.802), and the reason was want of room in 0.922 (0.884 to 0.955) and 0.900 (0.868 to 0.938). Those kept and sent between signals, 1038.12 with the trials off and 1096.50 letting in, were last kept 112.8 and 105.0 m out.
