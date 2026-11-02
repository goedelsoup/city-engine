---
name: city-engine left-when probe
description: An example that counts each tier's left-turners sent on, on links from a gate and between signals, by the part of their own line's cycle they go in, the arrow, the permissive green, amber and red, with micro's left-bound vehicles coming on to the link and missing the turn, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-when-probe.rs
---

# city-engine left-when probe

`crates/game/examples/left-when-probe.rs`, in its own words: "When each tier's left-turners go, by the part of their own line's cycle, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left-turner goes in the arrow while its own line is green and no line of the movements it gives way to, by meso's, is green or amber; permissive while its own line is green and one of them is; on amber while its own line is amber; and on red while it is red. Each tier counts its left-turners sent on in each part, micro's as they cross on to the link they go to and meso's from its log, and the seconds of each part; micro also counts the vehicles that come on to the link bound for the link the left turn goes to, as its route has it, and those of them that leave the link on to another, missing the turn. It prints, for each seed and on the mean over them, by the kind of link, each green's seconds in each part and each tier's left-turners sent on in it, and their sum; and micro's left-bound vehicles coming on and missing the turn, each green. A probe; output is evidence about the engine, never about cities."

At c049a48, over 60 minutes and route seeds 1 to 8, means over the seeds, per green; each part lasts 13.83 s in the arrow, 24.69 s permissive, 4.94 s on amber and 45.43 s on red in both tiers:

| left-turners sent on | arrow | permissive | amber | red | all |
|---|---|---|---|---|---|
| between signals (972 greens), micro | 1.876 | 0.431 | 0.051 | 0.000 | 2.358 |
| between signals, meso | 1.764 | 0.529 | 0.186 | 0.012 | 2.490 |
| from a gate (486 greens), micro | 1.971 | 0.637 | 0.111 | 0.000 | 2.719 |
| from a gate, meso | 1.808 | 0.635 | 0.249 | 0.029 | 2.721 |

Micro's left-bound vehicles coming on to the link each green: 2.466 between signals, of which 0.072 miss the turn, and 2.758 from a gate, of which none do. Seed ranges for micro: between signals arrow 1.832–1.947, permissive 0.397–0.459, amber 0.046–0.055, all 2.312–2.415, coming on 2.419–2.532, missing 0.046–0.092; from a gate arrow 1.885–2.058, permissive 0.611–0.660, amber 0.101–0.132, all 2.628–2.807. Meso's figures are the same on every seed.

Its output is evidence about the engine, never about cities.
