---
name: city-engine let-in-cost probe
description: Micro's time with walkers over the busiest hour by kind of link, stood and moving, and its refused vehicles by distance to their lane's end, with letting in off and on
type: report
location:
  - kind: file
    value: crates/game/examples/let-in-cost-probe.rs
---

# city-engine let-in-cost probe

`crates/game/examples/let-in-cost-probe.rs`, in its own words: "Where letting in's time goes, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 8) and each plan, the lens with walkers, as the level has it, and the whole city in view. The plans are letting in off, a trial, and on, the game's default. Each step it adds each micro vehicle's step to its link's kind, from a gate to a signal, between signals or from a signal to a gate, as stood, below 0.1 m/s, or moving; and each vehicle refused a lane of its own link last step for a reason other than its incentive, so one letting in would let it in, by how far its front is short of its lane's end, under 20 m, 20 to 60 m or farther, and whether it stands. It prints, for each seed and on the mean over them, by plan, the vehicle-seconds a vehicle entered on each kind, stood and moving, and the refused vehicle-seconds by distance, standing and moving. A probe; output is evidence about the engine, never about cities."

At b83596b, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   letting in off: s a vehicle entered, from a gate to a signal stood 34.841, moving 21.588; between signals stood 77.135, moving 36.716; from a signal to a gate stood 0.000, moving 11.524
   letting in off: refused vehicle-seconds, under 20 m standing 40892.6, moving 13631.9; 20 to 60 m standing 1957.9, moving 8968.1; farther standing 38.0, moving 14891.7
   letting in: s a vehicle entered, from a gate to a signal stood 34.486, moving 21.536; between signals stood 84.022, moving 38.623; from a signal to a gate stood 0.000, moving 11.501
   letting in: refused vehicle-seconds, under 20 m standing 41106.4, moving 13888.9; 20 to 60 m standing 2453.6, moving 9491.8; farther standing 25.3, moving 14629.3
```

With walkers over the busiest hour, micro's vehicle-seconds a vehicle entered sum by kind of link to 181.804 with letting in off and 190.168 with it, against the late-hour probe's 181.810 and 190.172. Of the 8.364 s letting in adds on the mean, the links between signals take 8.794: standing there rises from 77.135 to 84.022 and moving from 36.716 to 38.623, and standing between signals is higher with letting in on every seed. The links from a gate to a signal fall from 34.841 to 34.486 standing and 21.588 to 21.536 moving, and those from a signal to a gate from 11.524 to 11.501, with no vehicle standing on them. The vehicles refused a lane of their own link for a reason other than their incentive take about the same vehicle-seconds under both plans, most of them standing within 20 m of their lane's end (40892.6 off, 41106.4 with letting in), then moving farther than 60 m (14891.7 and 14629.3), moving within 20 m (13631.9 and 13888.9), moving 20 to 60 m out (8968.1 and 9491.8) and standing 20 to 60 m out (1957.9 and 2453.6).
