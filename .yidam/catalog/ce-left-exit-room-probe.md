---
name: city-engine left-exit-room probe
description: What room micro's head left-turner finds on the link it goes to when held with its gap clear, with sends and slow shares, by route seed, from the city-engine left-exit-room probe
type: report
location:
  - kind: file
    value: crates/game/examples/left-exit-room-probe.rs
---

# city-engine left-exit-room probe

`crates/game/examples/left-exit-room-probe.rs`, in its own words: "What room micro's left-turner finds on the link it goes to when held at the head of its left turn with its gap clear, in the permissive part of its green with both crossings free, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers. Left turns, their states, a left turn held at its head and what holds its head are the left-head-hold probe's. Where neither its gap nor its headway is short, each step is put by the room at the start of the link the left turn goes to as the step begins: the least distance from that link's start to the rear of a vehicle on it, under 10 m, 10 m to 40 m, or 40 m or more or none on it. It prints, for each seed and on the mean over them, by the kind of link, the seconds a left turn spends so held, the share in each class, its left-turners sent on a minute in each, and the share of each with the head below 2 m/s. A probe; output is evidence about the engine, never about cities."

At efb3edd, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns; seconds a left turn held at its head 185.5
      gap short: share 0.560; sends a minute 0.01; share below 2 m/s 0.847
      headway short: share 0.043; sends a minute 0.16; share below 2 m/s 0.102
      neither, room under 10 m: share 0.084; sends a minute 1.37; share below 2 m/s 0.454
      neither, room 10 to 40 m: share 0.159; sends a minute 32.27; share below 2 m/s 0.476
      neither, room 40 m or more: share 0.154; sends a minute 28.90; share below 2 m/s 0.482
      lane does not give way: share 0.000; sends a minute 0.00; share below 2 m/s 0.000
    between signals: 24 left turns; seconds a left turn held at its head 169.3
      gap short: share 0.542; sends a minute 0.03; share below 2 m/s 0.827
      headway short: share 0.047; sends a minute 0.16; share below 2 m/s 0.086
      neither, room under 10 m: share 0.079; sends a minute 1.72; share below 2 m/s 0.520
      neither, room 10 to 40 m: share 0.169; sends a minute 24.46; share below 2 m/s 0.566
      neither, room 40 m or more: share 0.161; sends a minute 16.01; share below 2 m/s 0.714
      lane does not give way: share 0.001; sends a minute 0.00; share below 2 m/s 0.622
```

Where neither the gap nor the headway is short, the shares of the time held at the head by room on the link the left turn goes to are alike by link. Under 10 m is 0.084 of it from a gate and 0.079 between signals, 10 to 40 m is 0.159 and 0.169, and 40 m or more is 0.154 and 0.161. Under 10 m almost nothing is sent: 1.37 and 1.72 a minute. With 10 to 40 m, 32.27 a minute are sent from a gate and 24.46 between signals. With 40 m or more, 28.90 and 16.01 are sent, 25.42 to 32.40 and 15.33 to 19.21 seed by seed, with the head below 2 m/s for 0.482 and 0.714 of that time.

Room is measured from the link's start to the nearest rear on any of its lanes, with every vehicle taken at micro's one vehicle length.
