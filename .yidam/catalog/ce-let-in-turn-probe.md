---
name: city-engine let-in-turn probe
description: Micro's time between signals with walkers over the busiest hour by the turn next made, stood, moving and giving way, and the turns made, with letting in off and on
type: report
location:
  - kind: file
    value: crates/game/examples/let-in-turn-probe.rs
---

# city-engine let-in-turn probe

`crates/game/examples/let-in-turn-probe.rs`, in its own words: "Which turns letting in's time between signals goes to, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8) and each plan, the lens with walkers, as the level has it, and the whole city in view. The plans are letting in off, a trial, and on, the game's default. Each step it adds each micro vehicle's step on a link between signals to the turn it next makes, a left turn, straight on or a right turn as the link probe numbers them, as stood, below 0.1 m/s, or moving, and the step of each vehicle there waiting at its lane's end to give way; and it counts the vehicles leaving such a link onto the next by the turn they make, missed or not. It prints, for each seed and on the mean over them, by plan, the vehicle-seconds a vehicle entered by turn, stood and moving, those giving way, and the turns made. A probe; output is evidence about the engine, never about cities."

At 217adf9, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   letting in off: s a vehicle entered between signals, left stood 16.099, moving 11.104, giving way 2.294, made 2291.5; straight on stood 17.387, moving 11.081, giving way 0.120, made 2876.5; right stood 43.649, moving 14.532, giving way 0.000, made 2509.1
   letting in: s a vehicle entered between signals, left stood 21.117, moving 12.539, giving way 2.393, made 2336.5; straight on stood 18.429, moving 11.380, giving way 0.119, made 2817.6; right stood 44.476, moving 14.704, giving way 0.000, made 2516.5
```

Between signals, with walkers over the busiest hour, micro's vehicle-seconds a vehicle entered by the turn next made sum to the let-in-cost probe's: standing 77.135 off and 84.022 with letting in, moving 36.717 and 38.623. Of the 8.794 s letting in adds there, the vehicles about to turn left take 6.453: standing from 16.099 to 21.117, higher on every seed, and moving from 11.104 to 12.539. Those going straight on take 1.341, standing from 17.387 to 18.429 and moving from 11.081 to 11.380, and those turning right 0.999, standing from 43.649 to 44.476 and moving from 14.532 to 14.704. Waiting at a lane's end to give way hardly changes, from 2.294 to 2.393 for left turns, 0.120 to 0.119 straight on and none for right turns. The turns made off links between signals, missed or not, go from 2291.5 to 2336.5 left, from 2876.5 to 2817.6 straight on and from 2509.1 to 2516.5 right.
