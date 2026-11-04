---
name: city-engine fall-in probe
description: What falling in, a trial, does with letting in to micro's time in the city and its missed turns by kind of link and turn
type: report
location:
  - kind: file
    value: crates/game/examples/fall-in-probe.rs
---

# city-engine fall-in probe

`crates/game/examples/fall-in-probe.rs`, in its own words: "What falling in does with letting in, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8) and each plan, the lens with walkers, as the level has it, and the whole city in view. The plans are letting in, the game's default, and letting in with falling in, an off-by-default trial in which a vehicle off course refused a lane nearer its course slows, braking no harder than b_safe, to fall in behind that lane's rearmost vehicle ahead of its rear. A vehicle is watched on each link into a signal whose signalled movement to the link its route goes to next is a left turn, straight on or a right turn, as the link probe numbers them, on a link from a gate or between signals; it misses if it goes on to another link. It prints, for each seed and on the mean over them, by plan: the vehicle-seconds in the city over the vehicles entered, the vehicles entered, gone out and in the city, micro's missed turns, the vehicle-seconds of vehicles falling in and of those holding back to let one in, and by kind of link the watched misses by turn. A probe; output is evidence about the engine, never about cities."

At d5518b1, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   letting in: 190.172 s a vehicle entered; entered 3850.0, gone out 3625.4, in the city 224.6; missed 127.62; falling in 0.0 vehicle-s, letting in 646.8 vehicle-s
    from a gate: missed left 0.00, straight on 0.00, right 5.62
    between signals: missed left 39.25, straight on 0.00, right 82.75
   letting in and falling in: 193.760 s a vehicle entered; entered 3850.0, gone out 3624.6, in the city 225.4; missed 103.75; falling in 208.1 vehicle-s, letting in 540.6 vehicle-s
    from a gate: missed left 0.00, straight on 0.00, right 6.88
    between signals: missed left 34.25, straight on 0.00, right 62.62
```

With walkers, on the mean of eight seeds over the hour, letting in alone gives 190.172 s a vehicle entered and letting in with falling in 193.760 s, higher on six seeds and lower on two, with 3850.0 entered under both and 3625.4 against 3624.6 gone out. Micro's missed turns fall from 127.62 to 103.75. Between signals the right turns missed fall from 82.75 to 62.62, lower on every seed, and the left turns missed from 39.25 to 34.25; from a gate the right turns missed rise from 5.62 to 6.88. Vehicles falling in take 208.1 vehicle-seconds and those holding back to let one in 540.6, against 646.8 with letting in alone.
