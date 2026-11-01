---
name: city-engine restart cost probe
description: An example that follows each walker release on a green line on the lens and on two runs of meso alone, with the lag after walkers and without, and gives the vehicles each tier lets through a lane a second since the release, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/restart-cost-probe.rs
---

Run with `cargo run --release -p game --example restart-cost-probe`, read at commit 037194d. It
runs "the lens with walkers, and beside it two runs of meso alone, both held for the crossings
the walkers have in use, one with the lag after walkers and one without". Each release is
followed by each tier "on its own steps, until a crossing holds the movement again, its line is
no longer green or 20 s have passed." "A release is micro's restart if, on the lens's step its
walkers cleared, a head stood within 10 m of the end of a lane serving the movement and bound
for it." It prints "the vehicles each tier let through the movement a lane a second, by whole
seconds since the release, and in all a restart".

At 037194d, on the game's defaults over 60 minutes, on micro's restarts, the vehicles let through
a lane a restart, the restarts each tier followed and the mean seconds open:

| link kind | turn | micro | meso with the lag | meso without | restarts, micro / meso | open s, micro / meso |
|---|---|---|---|---|---|---|
| gate to signal | left | 0.980 | 0.984 | 1.012 | 149 / 136 | 7.21 / 7.61 |
| gate to signal | right | 2.192 | 2.091 | 2.151 | 291 / 279 | 9.09 / 9.05 |
| between signals | left | 0.802 | 0.731 | 0.764 | 172 / 169 | 6.09 / 5.79 |
| between signals | right | 2.643 | 2.655 | 2.828 | 617 / 599 | 8.67 / 8.50 |

A lane a second open, the first six whole seconds after a right-turn restart: from a gate, micro
0.000 0.995 0.000 0.318 0.241 0.390, meso with the lag 0.431 0.361 0.346 0.338 0.261 0.233,
without 0.519 0.436 0.406 0.343 0.242 0.194; between signals, micro 0.000 0.999 0.000 0.352
0.428 0.382, meso with the lag 0.410 0.398 0.394 0.418 0.364 0.330, without 0.521 0.500 0.482
0.448 0.363 0.320. From the tenth second on, micro lets through more than either run of meso
in most seconds.

On the releases with no head standing on micro, the vehicles let through a lane a release, micro
then meso with the lag then without: from a gate, left 0.284, 0.553, 0.534 over 285 and 265
releases; right 0.457, 1.083, 1.086 over 94 and 86; between signals, left 0.326, 0.565, 0.566
over 602 and 587; right 0.324, 1.439, 1.467 over 179 and 164. Its output is evidence about the
engine, never about cities.
