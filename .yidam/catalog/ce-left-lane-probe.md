---
name: city-engine left-lane-probe probe
description: Which lane micro's left-turners spend their time on the link to their left turn in, kerb, inner or pocket, and the lane each came on in.
type: report
location:
  - kind: file
    value: crates/game/examples/left-lane-probe.rs
---

# city-engine left-lane-probe probe

`crates/game/examples/left-lane-probe.rs`, in its own words: "Which lane micro's left-turners spend their time on the link to their left turn in, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and their sends are the left-trials probe's. A link into a signal has a kerb lane, an inner lane and the pocket, the lane the left turn leaves from; a vehicle carries on to it from the inner lane of the link before, straight on, and comes on to the link's kerb or inner lane by a turn or from a gate. Each step, each left-turner's vehicle-seconds are summed by the lane it is in, standing below 0.1 m/s and moving otherwise; and each send is counted by the lane its left-turner was first seen in on the link, with, for those first seen outside the pocket, the seconds from then to its first step in the pocket. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched and sends, the seconds a send standing and moving in each lane, the sends by the lane each came on in, and the mean seconds those that came on outside the pocket took to reach it. A probe; output is evidence about the engine, never about cities."

At 51094a2, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate, 12 left turns: sent 1321.5
      kerb lane: seconds a send standing 0.00, moving 0.00; sends that came on in it 0.0
      inner lane: seconds a send standing 0.00, moving 0.00; sends that came on in it 0.0
      pocket: seconds a send standing 20.56, moving 19.90; sends that came on in it 1321.5
      mean seconds from coming on outside the pocket to reaching it 0.00
    between signals, 24 left turns: sent 2291.5
      kerb lane: seconds a send standing 0.01, moving 0.10; sends that came on in it 832.0
      inner lane: seconds a send standing 0.74, moving 0.77; sends that came on in it 631.4
      pocket: seconds a send standing 26.29, moving 17.79; sends that came on in it 828.1
      mean seconds from coming on outside the pocket to reaching it 0.84
```

As the level has it, micro's left-turners spend 40.46 s a send on the link from a gate and 45.70 s between signals, as the left-time probe has it. From a gate every send came on in the pocket, and all 40.46 s are spent there, 20.56 standing and 19.90 moving; seed by seed 18.12 to 23.00 standing and 19.15 to 20.71 moving. Between signals 832.0 of 2291.5 sends came on in the kerb lane, 631.4 in the inner lane and 828.1 in the pocket; a send spends 0.11 s in the kerb lane and 1.51 s in the inner lane, 0.75 of it standing, and 44.08 s in the pocket, 26.29 standing and 17.79 moving; seed by seed 24.30 to 28.82 standing and 17.29 to 18.08 moving. Those that came on outside the pocket reach it 0.84 s later on the mean, 0.69 to 1.08 s seed by seed.
