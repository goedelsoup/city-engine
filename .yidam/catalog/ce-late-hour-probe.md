---
name: city-engine late-hour probe
description: Micro's time in the city with walkers over the busiest hour, by mark, with letting in off and on, by route seed
type: report
location:
  - kind: file
    value: crates/game/examples/late-hour-probe.rs
---

# city-engine late-hour probe

`crates/game/examples/late-hour-probe.rs`, in its own words: "What letting in does to micro's late hour with walkers, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8) and each plan, the lens with walkers, as the level has it, and the whole city in view. The plans are letting in off, a trial, and on, the game's default. At each `mark` minutes (default 20) it reads the lens's vehicle-seconds in the city, the vehicles entered, gone out and in the city, and those due at the edge not yet entered. It prints, for each seed and on the mean over them, by plan, at each mark: the vehicle-seconds over the vehicles entered so far, the vehicle-seconds added since the last mark over the vehicles entered since it, and the counts. A probe; output is evidence about the engine, never about cities."

At 8206339, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   letting in off, 20 min: 141.504 s a vehicle entered, 141.504 s since the last mark; entered 1283.3, gone out 1053.9, in the city 229.5, waiting at the edge 0.0
   letting in off, 40 min: 173.888 s a vehicle entered, 206.271 s since the last mark; entered 2566.7, gone out 2346.5, in the city 220.2, waiting at the edge 0.0
   letting in off, 60 min: 181.810 s a vehicle entered, 197.653 s since the last mark; entered 3850.0, gone out 3633.6, in the city 216.4, waiting at the edge 0.0
   letting in, 20 min: 143.126 s a vehicle entered, 143.126 s since the last mark; entered 1283.3, gone out 1044.2, in the city 239.1, waiting at the edge 0.0
   letting in, 40 min: 180.316 s a vehicle entered, 217.507 s since the last mark; entered 2566.7, gone out 2333.1, in the city 233.6, waiting at the edge 0.0
   letting in, 60 min: 190.172 s a vehicle entered, 209.884 s since the last mark; entered 3850.0, gone out 3625.4, in the city 224.6, waiting at the edge 0.0
```

With walkers, letting in raises micro's vehicle-seconds in the city a vehicle entered over the hour from 181.810 to 190.172 on the mean, higher on every seed (by 1.479 to 14.553 s); over minutes 40 to 60, the vehicle-seconds added over the vehicles entering, from 197.653 to 209.884, higher on seven seeds and lower on seed 4 (213.617 against 204.344). The vehicles gone out at 60 minutes stay at 3625.4 against 3633.6, and none wait at the edge under either plan; the vehicles in the city at 60 minutes are 224.6 against 216.4. On seed 1, the game's, the minutes 40 to 60 give 207.386 with letting in and 183.103 without, as the link probe gave.
