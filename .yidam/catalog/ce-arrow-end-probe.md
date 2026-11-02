---
name: city-engine arrow-end probe
description: An example that names what micro's first left-turner is doing each step of its arrow, on links from a gate and between signals, and counts each tier's left-turners sent on, both by the seconds left in the arrow, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/arrow-end-probe.rs
---

# city-engine arrow-end probe

`crates/game/examples/arrow-end-probe.rs`, in its own words: "What micro's first left-turner is doing through the last seconds of its arrow, and each tier's left-turners sent on by the seconds left in it, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn's parts are as the left-when probe has them: the arrow while its own line is green and no line of the movements it gives way to, by meso's, is green or amber; permissive while its own line is green and one of them is; amber while its own line is amber; and red while it is red. Each step of micro's arrow the first left-turner is the vehicle bound for the link the left turn goes to, as its route has it, on a lane of the link that leads on to it, nearest its lane's end; it is named, as micro's log has it, giving way or held for walkers; or else moving, at or above 0.1 m/s, and able to reach its lane's end before the arrow ends, at the soonest by the run's IDM set as micro's drivers reckon it, or not; or standing; or there is none. Each tier's left-turners sent on in the arrow are counted, micro's as they cross on to the link they go to, one crossing on the step the arrow ends counted as going in it, and meso's from its log. Each step's count is put by the seconds then left in the arrow, found when it ends, in whole seconds up to 6 and beyond; only arrows followed from their start to their end are counted. It prints the left turn's critical gap and meso's step, and, for each seed and on the mean over them, by the kind of link, each arrow's seconds in each span of seconds left, the share of them the first left-turner was in each state and its mean distance from its lane's end in each, and each tier's left-turners sent on in the span. A probe; output is evidence about the engine, never about cities."

At fb13fd5, over 60 minutes and route seeds 1 to 8, the left turn's critical gap is 4.50 s and its turn headway 2.50 s, and meso's step is 1.00 s. Means over the seeds, each arrow followed (474 from a gate, 948 between signals, on each tier), left-turners sent on in it: from a gate micro 2.021, meso 1.887; between signals micro 1.923, meso 1.817.

By the seconds left in the arrow, the share of its seconds micro's first left-turner was giving way, with its mean distance from its lane's end then; moving and able to reach the line before the arrow ends; or absent; and each tier's left-turners sent on in the span, each arrow (micro / meso). Held for walkers, moving but not in time, and standing are each 0.03 or less in every span:

| link kind | seconds left | giving way | at, m | moving in time | none | sent micro / meso |
|---|---|---|---|---|---|---|
| from a gate | 0–1 | 0.40 | 55.6 | 0.00 | 0.59 | 0.001 / 0.034 |
| from a gate | 1–2 | 0.39 | 62.8 | 0.00 | 0.60 | 0.003 / 0.035 |
| from a gate | 2–3 | 0.38 | 72.2 | 0.00 | 0.60 | 0.001 / 0.037 |
| from a gate | 3–4 | 0.37 | 79.8 | 0.01 | 0.62 | 0.003 / 0.038 |
| from a gate | 4–5 | 0.34 | 87.1 | 0.02 | 0.63 | 0.036 / 0.042 |
| from a gate | 5–6 | 0.27 | 102.8 | 0.10 | 0.61 | 0.110 / 0.045 |
| from a gate | 6 or more | 0.07 | 137.4 | 0.47 | 0.43 | 1.867 / 1.656 |
| between signals | 0–1 | 0.12 | 3.7 | 0.00 | 0.88 | 0.000 / 0.008 |
| between signals | 1–2 | 0.12 | 4.8 | 0.00 | 0.88 | 0.002 / 0.011 |
| between signals | 2–3 | 0.12 | 6.7 | 0.00 | 0.88 | 0.003 / 0.017 |
| between signals | 3–4 | 0.12 | 9.8 | 0.00 | 0.88 | 0.002 / 0.027 |
| between signals | 4–5 | 0.10 | 12.4 | 0.03 | 0.87 | 0.057 / 0.036 |
| between signals | 5–6 | 0.06 | 14.4 | 0.09 | 0.85 | 0.061 / 0.050 |
| between signals | 6 or more | 0.00 | 12.4 | 0.42 | 0.56 | 1.800 / 1.668 |

Seed ranges: micro's left-turners sent on with under 4 s left 0.002–0.014 from a gate and 0.002–0.011 between signals, against meso's 0.144 and 0.063 on every seed; with 4 to 6 s left micro 0.114–0.171 and 0.102–0.131, against meso's 0.087 and 0.086; the share of the seconds with a first left-turner that it was giving way, with under 4 s left, 0.92–1.00 from a gate and 0.91–1.00 between signals in every span on every seed. Meso's figures are the same on every seed.

Its output is evidence about the engine, never about cities.
