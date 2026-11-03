---
name: city-engine left-hour-account probe
description: How each tier's left turn accounts for its left-turners over the hour, by the kind of link
type: report
location:
  - kind: file
    value: crates/game/examples/left-hour-account-probe.rs
---

# city-engine left-hour-account probe

`crates/game/examples/left-hour-account-probe.rs`, in its own words: "How each tier's left turn accounts for its left-turners over the hour, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them, with micro's yield-on-amber trials off. Left turns are the left-amber-sends probe's. Micro's left-turners come on when first seen on the link with their next leg on to the left turn's link, are sent when they go on to it, and are held if still on the link so bound at the end; the rest came on bound for it and left the link some other way. Meso's are sent as its movement's log has it and held as its vehicles on the link bound for the movement at the end; it comes on to what it sends and holds, as the link starts empty, less any still reaching speed and bound for none. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched and, for each tier, a left turn's left-turners come on, sent, held at the end and, for micro, gone otherwise. A probe; output is evidence about the engine, never about cities."

At 3d07c58, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns
      micro: came on 111.72, sent 110.12, held at the end 1.59, gone otherwise 0.00
      meso: came on 111.44, sent 110.22, held at the end 1.22
    between signals: 24 left turns
      micro: came on 99.80, sent 95.48, held at the end 1.49, gone otherwise 2.82
      meso: came on 101.76, sent 100.86, held at the end 0.89
```

From a gate the tiers account alike: micro's left-turners come on 111.72 a left turn (108.17 to 115.17 over the seeds) against meso's 111.44, and none leaves the link some other way. Between signals micro's come on 99.80 (97.67 to 102.46) against meso's 101.76, send 95.48 against 100.86, hold 1.49 (1.00 to 1.83) at the end against 0.89, and 2.82 (1.58 to 3.71) leave the link some other way. So of the 5.38 a left turn that micro's left turn between signals sends short of meso's in the hour, 1.96 never come on bound for it, 0.60 are still on the link at the end, and 2.82 came on bound for it and went some other way. Meso is the same on every seed, as its routes do not take the lens seed.
