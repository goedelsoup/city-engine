---
name: city-engine arrow-stock probe
description: An example that names micro's left-bound vehicles waiting as each arrow begins, on links from a gate and between signals, by how long they had been on the link, distance from the line and standing, follows them through the arrow, and counts each tier's arrow sends by the seconds since it began, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/arrow-stock-probe.rs
---

# city-engine arrow-stock probe

`crates/game/examples/arrow-stock-probe.rs`, in its own words: "When micro's left-turners waiting as their arrow begins came on to the link, where they are and whether they are standing, and how each tier sends its left-turners through the arrow, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn's parts are as the left-when probe has them: the arrow while its own line is green and no line of the movements it gives way to, by meso's, is green or amber; permissive while its own line is green and one of them is; amber while its own line is amber; and red while it is red. Micro's vehicles on the link bound for the link the left turn goes to, as its route has it, are read on the lens's step the arrow begins, and each is named by how long it had been on the link, within 5 s, 5 to 20 s, 20 to 45 s, or longer; by its distance from its lane's end, within 20 m, 20 to 60 m, 60 to 100 m, or farther; and by whether it is standing, below 0.1 m/s. Each is then followed through the arrow: sent on in it, one crossing on the step the arrow ends counted as going in it, or still on the link bound for it as it ends; only arrows followed to their end are counted. Each tier's left-turners sent on in the arrow are also counted by the seconds since it began, within 4 s, 4 to 8 s, 8 to 12 s, or later, micro's as they cross on to the link they go to and meso's from its log; and meso's vehicles of the left movement on the link and in its last cell are read as meso steps into the arrow. It prints, for each seed and on the mean over them, by the kind of link, each arrow's micro vehicles waiting as it began, by how long they had been on the link and by distance and standing, with those of them sent on in it and left as it ended; and each tier's sends in it by the seconds since it began. A probe; output is evidence about the engine, never about cities."

At 2026af7, over 60 minutes and route seeds 1 to 8, means over the seeds, each arrow followed (474 from a gate, 948 between signals, on each tier): micro's left-bound vehicles waiting as it began, of them sent on in it and left as it ended; and meso's left-movement vehicles on the link and in its last cell as it stepped into the arrow:

| link kind | waiting | sent in it | left | meso on the link | meso last cell |
|---|---|---|---|---|---|
| from a gate | 2.244 | 2.018 | 0.226 | 1.811 | 1.416 |
| between signals | 2.332 | 1.923 | 0.409 | 1.896 | 1.266 |

Micro's waiting, by how long they had been on the link as the arrow began, each arrow (waiting / sent / left):

| link kind | within 5 s | 5–20 s | 20–45 s | longer |
|---|---|---|---|---|
| from a gate | 0.122 / 0.081 / 0.041 | 0.524 / 0.467 / 0.057 | 0.766 / 0.713 / 0.053 | 0.833 / 0.757 / 0.076 |
| between signals | 0.063 / 0.045 / 0.018 | 0.799 / 0.619 / 0.179 | 0.744 / 0.655 / 0.088 | 0.727 / 0.604 / 0.123 |

Micro's waiting, by distance from their lane's end and whether standing (below 0.1 m/s) as the arrow began, each arrow (waiting / sent / left):

| link kind | distance | moving | standing |
|---|---|---|---|
| from a gate | within 20 m | 0.081 / 0.080 / 0.002 | 1.472 / 1.432 / 0.040 |
| from a gate | 20–60 m | 0.139 / 0.124 / 0.015 | 0.234 / 0.164 / 0.070 |
| from a gate | 60–100 m | 0.158 / 0.137 / 0.021 | 0.029 / 0.000 / 0.029 |
| from a gate | farther | 0.125 / 0.081 / 0.044 | 0.005 / 0.000 / 0.005 |
| between signals | within 20 m | 0.175 / 0.157 / 0.018 | 1.300 / 1.240 / 0.060 |
| between signals | 20–60 m | 0.373 / 0.290 / 0.083 | 0.367 / 0.206 / 0.161 |
| between signals | 60–100 m | 0.058 / 0.030 / 0.027 | 0.055 / 0.000 / 0.055 |
| between signals | farther | 0.000 / 0.000 / 0.000 | 0.005 / 0.000 / 0.005 |

Each tier's left-turners sent on in the arrow, by the seconds since it began, each arrow (micro / meso):

| link kind | within 4 s | 4–8 s | 8–12 s | later | all |
|---|---|---|---|---|---|
| from a gate | 1.202 / 1.107 | 0.665 / 0.549 | 0.149 / 0.161 | 0.004 / 0.070 | 2.020 / 1.887 |
| between signals | 0.995 / 1.140 | 0.804 / 0.528 | 0.122 / 0.129 | 0.002 / 0.019 | 1.923 / 1.816 |

Seed ranges: of those left as the arrow ended, the share more than 20 m from their lane's end as it began was 73–88% from a gate and 75–83% between signals; micro's sends within the arrow's first 8 s 1.802–1.964 and 1.774–1.868, above meso's on every seed; micro's sends after 12 s 0.000–0.008 and 0.000–0.004. On no seed was a vehicle standing 60 m or more from the line as the arrow began sent on in it. Meso's figures are the same on every seed.

Its output is evidence about the engine, never about cities.
