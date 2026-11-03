---
name: city-engine left-gone probe
description: Where micro's left-turners that leave their link some other way go, by the kind of link
type: report
location:
  - kind: file
    value: crates/game/examples/left-gone-probe.rs
---

# city-engine left-gone probe

`crates/game/examples/left-gone-probe.rs`, in its own words: "Where micro's left-turners that leave their link some other way go, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them, with micro's yield-on-amber trials off. Left turns and left-turners are the left-hour-account probe's. A left-turner is followed until it leaves the link: sent if on to the left turn's link; else, if on to another link, by the turn it took instead and whether the lane it crossed from leads on to the left turn's link; else gone from the run. A left-turner whose next leg changes while still on the link is counted as planned afresh there. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched and, a left turn, the left-turners come on, sent, held at the end bound for it or for another, taken straight on or right from a lane leading left or not, gone from the run, and planned afresh on the link. A probe; output is evidence about the engine, never about cities."

At aea913e, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns
      came on 111.72, sent 110.12, held at the end bound for it 1.59, for another 0.00, gone from the run 0.00
      taken instead straight on from a lane leading left 0.00, not 0.00; right from a lane leading left 0.00, not 0.00
      planned afresh on the link 0.00
    between signals: 24 left turns
      came on 99.80, sent 95.39, held at the end bound for it 1.49, for another 0.00, gone from the run 0.00
      taken instead straight on from a lane leading left 0.00, not 2.91; right from a lane leading left 0.00, not 0.00
      planned afresh on the link 0.00
```

Between signals, of the 99.80 left-turners a left turn that came on, 95.39 are sent, 1.49 are held at the end still bound for it, and 2.91 (1.88 to 3.71 over the seeds) are taken straight on, every one from a lane that does not lead on to the left turn's link. None is taken right, none is taken from a lane that leads left, none leaves the run and none is planned afresh on the link. From a gate none is taken some other way. The sends here are 0.09 below the left-hour-account probe's 95.48, which counts any vehicle crossing on to the left turn's link, so a few left turns are made by vehicles not counted as bound for them.
