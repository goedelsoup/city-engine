---
name: city-engine meso-share probe
description: An example that sets meso's vehicles bound for each movement, sent and left at the end, against its turning shares by kind of link and turn, with each tier's vehicles entered at the gates.
type: report
location:
  - kind: file
    value: crates/game/examples/meso-share-probe.rs
---

# city-engine meso-share probe

`crates/game/examples/meso-share-probe.rs`, in its own words: "Whether meso's movements send its vehicles in its turning shares, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. For each link from a gate to a signal or between signals, meso's vehicles bound for each movement, those it sent and those left in the link's cells for it at the end, are set against their sum over the link's movements in the link's shares, by the way the movement turns; and its vehicles sent and bound on to links between signals against what the shares give. Beside them, each tier's vehicles entered at the gates and come on to links from a gate: meso's from its log and its sends, micro's from its log and as they come on. A probe; output is evidence about the engine, never about cities."

At 0c24e64, over 60 minutes:

| meso | sent | left at end | bound | owed by shares |
|---|---|---|---|---|
| from a gate, left | 1322.6 | 14.7 | 1337.3 | 1337.3 |
| from a gate, straight on | 1443.7 | 18.9 | 1462.6 | 1462.6 |
| from a gate, right | 1031.4 | 18.7 | 1050.1 | 1050.1 |
| from a gate, on to links between signals | 3567.3 | — | 3617.5 | 3617.5 |
| between signals, left | 2420.7 | 21.5 | 2442.2 | 2442.2 |
| between signals, straight on | 2750.7 | 28.3 | 2779.0 | 2779.0 |
| between signals, right | 2678.6 | 50.1 | 2728.7 | 2728.7 |
| between signals, on to links between signals | 4384.0 | — | 4435.1 | 4435.1 |

Entered at the gates: meso 3850.0, micro 3849. On links from a gate, meso sent on 3797.7 and holds 52.3, 3850.0 in all; micro's vehicles came on 3849 times.

Its output is evidence about the engine, never about cities.
