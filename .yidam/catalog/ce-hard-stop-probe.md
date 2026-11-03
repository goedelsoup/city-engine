---
name: city-engine hard-stop probe
description: How hard micro's vehicles brake by speed lost, with and without letting in, and what those braking past 8 m/s² were doing
type: report
location:
  - kind: file
    value: crates/game/examples/hard-stop-probe.rs
---

# city-engine hard-stop probe

`crates/game/examples/hard-stop-probe.rs`, in its own words: "How hard micro's vehicles brake, and for what, with and without letting in, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers, as the level has it. The plans are the trials off, and letting in, an off-by-default trial in which the nearest vehicle wholly behind one refused a lane nearer its course holds back from its rear while it comfortably can. A vehicle's braking in a step is its loss of speed over the step; one that comes to a stand in it braked at least that. Each step a vehicle brakes harder than 8 m/s² is counted by what it was doing: it changed lane in the last 2 s; or the vehicle ahead of it in its lane changed into that lane in the last 2 s; or it was stopping for a line; or none of these. It prints, for each seed and on the mean over them, by plan, the vehicle-steps braking harder than 4, 8 and 15 m/s², the hardest braking seen and the hardest micro's log holds, and the steps over 8 m/s² by what the vehicle was doing. A probe; output is evidence about the engine, never about cities."

At 86b4723, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off: vehicle-steps braking over 4 m/s² 528.9, over 8 m/s² 21.2, over 15 m/s² 2.2; hardest seen 19.40 m/s², logged 20.72 m/s²
    over 8 m/s², by what it was doing: changed lane 0.0, cut in on 0.0, stopping for a line 11.6, none of these 9.6
   letting in: vehicle-steps braking over 4 m/s² 535.2, over 8 m/s² 20.9, over 15 m/s² 2.8; hardest seen 20.36 m/s², logged 24.07 m/s²
    over 8 m/s², by what it was doing: changed lane 0.0, cut in on 0.0, stopping for a line 10.2, none of these 10.6
```

A vehicle's braking in a step is its loss of speed over the step; micro's log holds the deceleration it asked, which a vehicle at a stand or coming to one does not all realise. On the mean, the vehicle-steps braking harder than 4 m/s² are 528.9 with the trials off and 535.2 letting in (more on six of the eight seeds), harder than 8 m/s² 21.2 and 20.9 (more on four seeds, fewer on four), and harder than 15 m/s² 2.2 and 2.8. Of the steps past 8 m/s², none, under either plan on any seed, came from a vehicle that changed lane in the last 2 s or one whose leader had changed into its lane in the last 2 s; 11.6 and 10.2 were stopping for a line and 9.6 and 10.6 none of these. The hardest braking seen is 19.40 m/s² on the mean with the trials off (15.17 to 26.67) and 20.36 letting in (17.88 to 26.67): 19.17 against 15.17 on seed 7 and 21.75 against 18.07 on seed 8, within 0.4 elsewhere. On seed 8 letting in the log holds 41.04 m/s² where no vehicle lost speed faster than 21.75 m/s², and on seeds 3 and 4 it holds 29.64 and 26.62 under both plans against 26.67 and at most 19.17 seen.
