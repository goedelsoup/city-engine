---
name: city-engine amber-reach-red probe
description: Why micro's vehicles cross their line on red when judging to reach
type: report
location:
  - kind: file
    value: crates/game/examples/amber-reach-red-probe.rs
---

# city-engine amber-reach-red probe

`crates/game/examples/amber-reach-red-probe.rs`, in its own words: "Why micro's vehicles cross their line on red with the reach trial, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers, stepped a frame at a time, with yield on amber off or judging to reach. Each crossing of a line on red is counted by whether its lane gives way, the seconds after the amber's end, its speed, and, on a lane that gives way, its reach window as the probe reads it each frame from the vehicle's speed and distance to the line: what it would have left of the amber at the line at the soonest it could arrive. A crossing either never had that window in the amber, or had it close with the line within its stopping distance, or close with the line beyond it. It prints, for each seed and on the mean over them, by plan, the crossings on red on lanes that give way and not, those after the all-red, their mean speed and seconds after the amber, and, on lanes that give way, by how the window closed, the crossings and the mean distance and speed when it closed. A probe; output is evidence about the engine, never about cities."

At bb30021, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    trials off:
      giving way: crossings on red 0.00, after the all-red 0.00, mean speed 0.00 m/s, mean 0.00 s after the amber
      not giving way: crossings on red 0.00, after the all-red 0.00, mean speed 0.00 m/s, mean 0.00 s after the amber
      never had a window: 0.00, when it closed 0.00 m out at 0.00 m/s
      closed within its stopping distance: 0.00, when it closed 0.00 m out at 0.00 m/s
      closed beyond it: 0.00, when it closed 0.00 m out at 0.00 m/s
    yield on amber, to reach:
      giving way: crossings on red 6.62, after the all-red 0.00, mean speed 13.78 m/s, mean 0.14 s after the amber
      not giving way: crossings on red 0.00, after the all-red 0.00, mean speed 0.00 m/s, mean 0.00 s after the amber
      never had a window: 0.00, when it closed 0.00 m out at 0.00 m/s
      closed within its stopping distance: 6.62, when it closed 23.03 m out at 13.35 m/s
      closed beyond it: 0.00, when it closed 0.00 m out at 0.00 m/s
```

With trials off micro crosses no line on red. Judging to reach, it crosses 6.62 an hour (1 to 11 over the seeds), every one on a lane that gives way and none after the all-red: 0.14 s after the amber on the mean (0.08 to 0.18 over the seeds) at 13.78 m/s. Every one had its reach window in the amber and had it close with the line within its stopping distance, 23.03 m out at 13.35 m/s on the mean; none never had a window, and none had it close with the line beyond its stopping distance. The window is read each frame by the probe from the vehicle's speed and distance, as micro reads it.
