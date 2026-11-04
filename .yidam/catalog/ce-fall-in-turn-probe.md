---
name: city-engine fall-in-turn probe
description: Which turns falling in's time between signals goes to, with letting in, by the turn next made, stood, moving and giving way
type: report
location:
  - kind: file
    value: crates/game/examples/fall-in-turn-probe.rs
---

# city-engine fall-in-turn probe

`crates/game/examples/fall-in-turn-probe.rs`, in its own words: "Which turns falling in's time between signals goes to, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8) and each plan, the lens with walkers, as the level has it, and the whole city in view. The plans are letting in, the game's default, and letting in with falling in, an off-by-default trial. Each step it adds each micro vehicle's step on a link between signals to the turn it next makes, a left turn, straight on or a right turn as the link probe numbers them, as stood, below 0.1 m/s, or moving, and the step of each vehicle there waiting at its lane's end to give way; and it counts the vehicles leaving such a link onto the next by the turn they make, missed or not. It prints, for each seed and on the mean over them, by plan, the vehicle-seconds a vehicle entered by turn, stood and moving, those giving way, and the turns made. A probe; output is evidence about the engine, never about cities."

At 018b55c, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   letting in: s a vehicle entered between signals, left stood 21.117, moving 12.539, giving way 2.393, made 2336.5; straight on stood 18.429, moving 11.380, giving way 0.119, made 2817.6; right stood 44.476, moving 14.704, giving way 0.000, made 2516.5
   letting in and falling in: s a vehicle entered between signals, left stood 21.433, moving 12.671, giving way 2.361, made 2353.8; straight on stood 18.795, moving 11.454, giving way 0.113, made 2795.5; right stood 45.947, moving 14.915, giving way 0.000, made 2531.5
```

With walkers, on the mean of eight seeds over the hour, falling in with letting in adds to the vehicle-seconds a vehicle entered spends between signals 1.682 for those next turning right, standing there 44.476 against 45.947 s, higher on seven seeds of eight, and moving 14.704 against 14.915; 0.440 for those going straight on, standing 18.429 against 18.795 and moving 11.380 against 11.454; and 0.448 for those turning left, standing 21.117 against 21.433 and moving 12.539 against 12.671, some 2.570 in all. Right turns made rise from 2516.5 to 2531.5, left turns from 2336.5 to 2353.8, and straight on falls from 2817.6 to 2795.5.
