---
name: city-engine left-surplus probe
description: An example that sets the mean vehicles micro and meso hold on links into a signal against those they send, by turn, for the seconds each spends there, names micro's seconds by what holds each vehicle, and gives each tier's green share by the turn a line serves.
type: report
location:
  - kind: file
    value: crates/game/examples/left-surplus-probe.rs
---

Run with `cargo run --release -p game --example left-surplus-probe -- [minutes]`, read at commit
a7b5344. "Before each of meso's steps, on each link from a gate to a signal and between signals, each
tier's vehicles are summed by the way they turn over its end, micro's by each vehicle's next leg
and meso's by its movements; each tier's vehicles leaving the link by each turn are counted,
micro's as they cross on to the next link and meso's as its movements send them. The mean held
over the sent gives the seconds each spends there." Micro's seconds are named as the
turner-time probe names them, with standing to give way, as micro's log names it, split out.
Meso is held for the crossings micro's walkers have in use. The run starts from empty, so the
seconds each are read over an hour that fills up.

At a7b5344, on the game's defaults with walkers, over 60 minutes, 3600 samples; micro against meso:

| link kind | turn | held | sent | seconds each |
|---|---|---|---|---|
| gate to signal | left | 14.22 / 10.12 | 1292 / 1322.6 | 39.61 / 27.55 |
| gate to signal | straight on | 20.17 / 14.48 | 1476 / 1443.7 | 49.19 / 36.11 |
| gate to signal | right | 25.08 / 15.00 | 1016 / 1031.4 | 88.86 / 52.36 |
| between signals | left | 27.12 / 16.86 | 2269 / 2420.7 | 43.03 / 25.07 |
| between signals | straight on | 30.05 / 29.48 | 2944 / 2750.7 | 36.74 / 38.58 |
| between signals | right | 56.44 / 48.64 | 2455 / 2678.6 | 82.77 / 65.37 |

Micro's seconds each, between signals:

| turn | moving, green | moving, not green | standing, not green | for walkers | giving way | open, behind standing | open, behind moving | open, none ahead |
|---|---|---|---|---|---|---|---|---|
| left | 9.10 | 8.92 | 21.12 | 2.17 | 0.52 | 0.87 | 0.28 | 0.02 |
| straight on | 5.27 | 9.56 | 19.55 | 0.12 | 0.00 | 2.01 | 0.24 | 0.05 |
| right | 8.00 | 13.32 | 44.11 | 15.48 | 0.00 | 1.37 | 0.49 | 0.04 |

From a gate, left-turners gave 9.30, 10.18, 16.52, 1.71, 0.61, 0.46, 0.23 and 0.02. The green
share of a cycle is the same on both tiers: 0.433 for lines serving a left turn, on 12 lanes
from a gate and 24 between signals, each meso left movement having one lane; 0.278 for straight
on, over two lanes, and for right, over one. The links between signals where micro held the most
left-turners beyond meso were 13 (2.65 against 1.23, sending 204 against 206.7), 46 (4.72
against 3.59; 169 against 212.8), 6 (2.29 against 1.21; 193 against 197.2), 18 (1.92 against
1.09; 166 against 168.1), 33 (1.75 against 1.02; 192 against 202.7) and 5 (1.30 against 0.66;
87 against 91.0).

Its output is evidence about the engine, never about cities.
