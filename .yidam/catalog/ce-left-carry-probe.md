---
name: city-engine left-carry probe
description: An example that counts each tier's left-bound vehicles on links from a gate and between signals as each part of the left turn's own cycle begins, the arrow, the permissive green, amber and red, with the left-turners each sends on in it and micro's arrow sends from those on the link as the arrow began, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-carry-probe.rs
---

# city-engine left-carry probe

`crates/game/examples/left-carry-probe.rs`, in its own words: "What each tier's left-turners carry from one part of their own line's cycle to the next, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn's parts are as the left-when probe has them: the arrow while its own line is green and no line of the movements it gives way to, by meso's, is green or amber; permissive while its own line is green and one of them is; amber while its own line is amber; and red while it is red. As each part begins, micro's vehicles on the link bound for the link the left turn goes to, as its route has it, are counted, all of them and those standing, below 0.1 m/s as the residual-queue probe has it, on the lens's step the part begins; and meso's vehicles of the left movement on the link and in its last cell as meso steps into it. Over each part each tier counts its left-turners sent on, micro's as they cross on to the link they go to and meso's from its log; micro also counts its left-bound vehicles coming on to the link, its left-bound vehicles leaving it on to another, missing the turn, and of those it sends in the arrow, those on the link as the arrow began. It prints, for each seed and on the mean over them, by the kind of link and the part, each tier's left-bound vehicles as the part begins and its left-turners sent on in it, each green, and micro's coming on, missing the turn, and in the arrow sent from those on the link as it began. A probe; output is evidence about the engine, never about cities."

At 7b9be6c, over 60 minutes and route seeds 1 to 8, means over the seeds; each part begins 0.988 times a green in both tiers, the first part of a run having no beginning. Left-bound vehicles on the link as each part begins, micro's all and standing and meso's on the link and in its last cell, and the left-turners each tier sends on in the part, per green:

| link kind | part | micro as it begins | standing | meso as it begins | last cell | sent on, micro | sent on, meso |
|---|---|---|---|---|---|---|---|
| from a gate (486 greens) | arrow | 2.249 | 1.747 | 1.815 | 1.418 | 1.971 | 1.808 |
| from a gate | permissive | 0.631 | 0.055 | 0.356 | 0.067 | 0.637 | 0.635 |
| from a gate | amber | 0.777 | 0.242 | 0.472 | 0.189 | 0.111 | 0.249 |
| from a gate | red | 0.826 | 0.299 | 0.395 | 0.111 | 0.000 | 0.029 |
| between signals (972 greens) | arrow | 2.331 | 1.726 | 1.888 | 1.263 | 1.876 | 1.764 |
| between signals | permissive | 0.404 | 0.134 | 0.090 | 0.023 | 0.431 | 0.529 |
| between signals | amber | 0.766 | 0.493 | 0.339 | 0.198 | 0.051 | 0.186 |
| between signals | red | 0.736 | 0.566 | 0.246 | 0.115 | 0.000 | 0.012 |

Of micro's left-turners sent on in the arrow, those on the link as it began number 1.968 a green from a gate and 1.876 between signals. Micro's left-bound vehicles coming on to the link, by part: from a gate 0.406 in the arrow, 0.784 permissive, 0.156 on amber and 1.412 on red; between signals 0.000, 0.862, 0.019 and 1.585, with 0.072 missing the turn in the permissive part and none in another.

Seed ranges for micro's left-bound vehicles as each part begins, and micro's less meso's: from a gate arrow 2.096–2.425 (0.281–0.610 more), permissive 0.546–0.742 (0.190–0.386), amber 0.648–0.883 (0.176–0.411), red 0.692–0.950 (0.297–0.555); between signals arrow 2.215–2.450 (0.327–0.562), permissive 0.306–0.458 (0.216–0.368), amber 0.699–0.884 (0.360–0.545), red 0.674–0.854 (0.428–0.608). Micro's arrow sends from those on the link as it began range 1.879–2.056 from a gate and 1.832–1.947 between signals. Meso's figures are the same on every seed.

Its output is evidence about the engine, never about cities.
