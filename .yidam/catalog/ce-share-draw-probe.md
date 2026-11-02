---
name: city-engine share-draw probe
description: An example that counts micro's vehicles by the next link their route draws as they come on to and leave links from a gate or between signals, over lens route seeds, against meso's turning shares, with the hops drawn against those owed.
type: report
location:
  - kind: file
    value: crates/game/examples/share-draw-probe.rs
---

# city-engine share-draw probe

`crates/game/examples/share-draw-probe.rs`, in its own words: "Whether the lens's route draws give meso's turning shares, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, stepped a frame at a time. Each micro vehicle coming on to a link from a gate to a signal or between signals is counted by the next link its route takes as it comes on, if it has drawn one, against what meso's turning shares at the start give for the same vehicles; and again by the next link its route takes as it leaves, those whose plan changed on the link counted apart. A link is worth the hops on to links between signals a vehicle on it makes from there on, on the mean, drawn link by link from meso's turning shares, as in the miss-route probe; the hops drawn are each next link's worth, with one for coming on to it if between signals, against what the shares give. It prints, for each seed and on the mean over them, by the kind of link come on to: vehicles come on, those with a next link drawn, drawn and owed by the shares by the way they turn, and the hops drawn and owed; and the plans changed on the link. A probe; output is evidence about the engine, never about cities."

At 929d54f, over 60 minutes and route seeds 1 to 8. Shares are drawn/owed as a share of vehicles with a next link; every vehicle had one, and no plan changed on a link in any seed.

| | vehicles | left | straight on | right | hops drawn/owed | hops drawn less owed, seed range |
|---|---|---|---|---|---|---|
| coming on from a gate, mean | 3849.0 | 0.348/0.347 | 0.378/0.380 | 0.274/0.273 | 8169.2/8163.0 | −75.1 to +48.9 |
| coming on between signals, mean | 7815.9 | 0.307/0.308 | 0.352/0.350 | 0.341/0.343 | 7856.7/7885.2 | −119.1 to +97.5 |
| leaving from a gate, mean | 3780.4 | 0.350/0.348 | 0.379/0.379 | 0.272/0.272 | 8024.7/8017.9 | −62.6 to +53.5 |
| leaving between signals, mean | 7677.1 | 0.308/0.308 | 0.354/0.349 | 0.339/0.342 | 7721.0/7743.8 | −107.1 to +87.2 |

Micro's vehicles came on to links from a gate 3849 times in every seed.

Its output is evidence about the engine, never about cities.
