---
name: city-engine reds-waited probe
description: An example that counts the reds of their movement's line micro's vehicles wait through on links from a gate and between signals, by turn, over lens route seeds, and each tier's vehicles left bound for a movement when its line turns red.
type: report
location:
  - kind: file
    value: crates/game/examples/reds-waited-probe.rs
---

# city-engine reds-waited probe

`crates/game/examples/reds-waited-probe.rs`, in its own words: "How many reds of their movement's line micro's vehicles wait through on a link from a gate to a signal or between signals, by the way the movement turns, over route seeds, and how many vehicles each tier still has bound for a movement when its line turns red, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. As the greens-waited probe counts it, a vehicle waits through a red when its movement's line, green or amber, turns red while the vehicle is on the link bound for it, the movement it is bound for being the one to the next leg its route took when it came on; it is counted when it leaves the link by that movement. At each such turn to red, micro's vehicles on the link bound for the movement are counted, and meso's held in the link's cells for it. It prints, for each seed and on the mean over them, by the kind of link and turn, the shares of micro's vehicles that waited through none, one, two, and three or more reds, their mean seconds on the link, and each tier's vehicles left bound for the movement at each red, in all and on each of its lanes. A probe; output is evidence about the engine, never about cities."

At eee7cab, over 60 minutes and route seeds 1 to 8, means over the seeds; micro's vehicles leaving by the movement they came on bound for, by the reds they waited through, and each tier's vehicles left bound for the movement at each red, for a movement and on each of its lanes:

| | micro's left | none | one | two | three or more | s on the link | micro at a red | meso at a red | micro a lane | meso a lane |
|---|---|---|---|---|---|---|---|---|---|---|
| from a gate, left | 1321.5 | 0.724 | 0.264 | 0.011 | 0.002 | 39.81 | 0.83 | 0.39 | 0.83 | 0.39 |
| from a gate, straight on | 1431.6 | 0.797 | 0.157 | 0.024 | 0.022 | 50.15 | 0.89 | 0.47 | 0.45 | 0.24 |
| from a gate, right | 1018.5 | 0.618 | 0.258 | 0.064 | 0.060 | 86.41 | 1.35 | 0.51 | 1.35 | 0.51 |
| between signals, left | 2291.5 | 0.745 | 0.229 | 0.016 | 0.010 | 43.87 | 0.74 | 0.25 | 0.74 | 0.25 |
| between signals, straight on | 2716.6 | 0.937 | 0.042 | 0.011 | 0.010 | 39.59 | 0.31 | 0.37 | 0.15 | 0.18 |
| between signals, right | 2509.1 | 0.647 | 0.249 | 0.061 | 0.043 | 85.80 | 1.46 | 0.87 | 1.46 | 0.87 |

Seed ranges of the share that waited through none, and of micro's vehicles left at a red: from a gate, left 0.694–0.756 and 0.69–0.95, straight on 0.783–0.808 and 0.76–0.95; between signals, left 0.703–0.766 and 0.67–0.85, straight on 0.928–0.955 and 0.22–0.37, right 0.615–0.686 and 1.26–1.68. Meso's figures are the same each seed.

Its output is evidence about the engine, never about cities.
