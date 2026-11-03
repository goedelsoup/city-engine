---
name: city-engine let-in-hour probe
description: How each tier's left turn accounts for its left-turners over the hour when micro's vehicles are let in, with micro's missed turns, lane changes, close conflicts, smallest gap and hardest braking.
type: report
location:
  - kind: file
    value: crates/game/examples/let-in-hour-probe.rs
---

# city-engine let-in-hour probe

`crates/game/examples/let-in-hour-probe.rs`, in its own words: "How each tier's left turn accounts for its left-turners over the hour when micro's vehicles are let in, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6) and each plan, the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. The plans are the trials off, and letting in, an off-by-default trial in which the nearest vehicle wholly behind one refused a lane nearer its course holds back from its rear while it comfortably can. Left turns are the left-amber-sends probe's. Micro's left-turners come on when first seen on the link with their next leg on to the left turn's link, are sent when they go on to it, and are held if still on the link so bound at the end; the rest came on bound for it and left the link some other way. Meso's are sent as its movement's log has it and held as its vehicles on the link bound for the movement at the end; it comes on to what it sends and holds, as the link starts empty, less any still reaching speed and bound for none. Micro's log gives its missed turns, lane changes, conflicts under 1 s of post-encroachment time, smallest gap and hardest braking. It prints, for each seed and on the mean over them, by plan, those, and by the kind of link, the left turns watched and, for each tier, a left turn's left-turners come on, sent, held at the end and, for micro, gone otherwise. A probe; output is evidence about the engine, never about cities."

At 77c5ce4, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
   trials off: micro missed 168.6, lane changes 6517.2, conflicts under 1 s 0.1, smallest gap 2.14 m, hardest braking 20.72 m/s²
    from a gate: 12 left turns
      micro: came on 111.72, sent 110.12, held at the end 1.59, gone otherwise 0.00
      meso: came on 111.44, sent 110.22, held at the end 1.22
    between signals: 24 left turns
      micro: came on 99.80, sent 95.48, held at the end 1.49, gone otherwise 2.82
      meso: came on 101.76, sent 100.86, held at the end 0.89
   letting in: micro missed 127.6, lane changes 6673.9, conflicts under 1 s 0.2, smallest gap 2.12 m, hardest braking 24.07 m/s²
    from a gate: 12 left turns
      micro: came on 110.69, sent 108.89, held at the end 1.80, gone otherwise 0.00
      meso: came on 111.44, sent 110.22, held at the end 1.22
    between signals: 24 left turns
      micro: came on 100.74, sent 97.35, held at the end 1.86, gone otherwise 1.53
      meso: came on 101.76, sent 100.86, held at the end 0.89
```

Between signals, letting in, micro's left turn sends 97.35 a left turn against 95.48 with the trials off and meso's 100.86, more on seven of the eight seeds; its left-turners gone otherwise fall from 2.82 to 1.53, fewer on every seed, and those held at the end rise from 1.49 to 1.86. From a gate its left turn sends 108.89 against 110.12 and meso's 110.22, fewer on seven seeds, and 110.69 come on against 111.72; none go otherwise under either plan. Missed turns fall from 168.6 to 127.6 and lane changes rise from 6517.2 to 6673.9. Conflicts under 1 s are 0.1 and 0.2, and the smallest gap 2.14 and 2.12 m on the mean (2.08 to 2.16 m over every run). The hardest braking on the mean is 20.72 m/s² with the trials off (15.17 to 29.64) and 24.07 letting in (17.88 to 41.04): within 0.4 of the trials off on six seeds, but 19.17 against 15.17 on seed 7 and 41.04 against 18.07 on seed 8.
