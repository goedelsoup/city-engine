---
name: city-engine left-clear probe
description: An example that splits each green of a left movement that gives way into a signal at the last step a crossing holds it, and counts each tier's left-turners sent before and after, and the vehicles sent after by the movements it gives way to, by the seconds of the green left once clear.
type: report
location:
  - kind: file
    value: crates/game/examples/left-clear-probe.rs
---

Run with `cargo run --release -p game --example left-clear-probe -- [minutes]`, read at
commit 158c452. "For each signalled left movement that gives way, out of a link from a gate to a
signal or between signals, a green runs while its line is green, amber left out; it is clear
from the last step in it on which a crossing over its turn, the one over its link's end or over
the start of the link it goes to, is in use, or from its start if none is. Each tier counts its
vehicles sent on by the movement before and after the green is clear, and those sent after by
the movements it gives way to, by the way they turn ... each tier judges the crossings by its
own state on its step, meso's set from micro's."

Over 60 minutes at the busiest hour, between signals, by seconds of the green left once clear,
a green (micro / meso):

| clear | greens | held s | left before | left after | opposing straight after | opposing right after |
|---|---|---|---|---|---|---|
| none | 57 / 61 | 26.09 / 26.08 | 2.018 / 1.852 | 0 / 0 | 0 / 0 | 0 / 0 |
| under 5 s | 159 / 150 | 21.66 / 22.13 | 2.164 / 2.019 | 0.151 / 0.230 | 0.189 / 0.078 | 0.836 / 1.236 |
| 5 to 10 s | 273 / 275 | 17.55 / 18.10 | 2.059 / 2.013 | 0.370 / 0.682 | 0.579 / 0.250 | 1.828 / 2.209 |
| 10 to 20 s | 311 / 314 | 10.68 / 11.15 | 1.855 / 1.780 | 0.640 / 0.725 | 1.251 / 0.674 | 2.910 / 2.700 |
| 20 s or more | 160 / 160 | 0.00 / 0.01 | 0 / 0 | 1.856 / 1.837 | 2.650 / 2.632 | 2.656 / 2.552 |

From a gate the same split runs: none 1.282 / 1.219 before; under 5 s 1.912 / 1.954 before and
0.158 / 0.247 after; 5 to 10 s 1.901 / 1.747 and 0.397 / 0.633; 10 to 20 s 2.166 / 2.090 and
0.883 / 0.839; 20 s or more 3.257 / 2.969 after.

Its output is evidence about the engine, never about cities.
