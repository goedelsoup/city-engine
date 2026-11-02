---
name: city-engine left-at-red probe
description: An example that sorts micro's vehicles still bound for a movement when its line turns red, on links from a gate and between signals, by where they are, and counts each tier's left-turners sent on in each green's arrow and permissive part, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-at-red-probe.rs
---

# city-engine left-at-red probe

`crates/game/examples/left-at-red-probe.rs`, in its own words: "Where micro's vehicles still bound for a movement are when its line turns red, on a link from a gate to a signal or between signals, by the way the movement turns, and how each tier's left-turners are sent on in the arrow and in the permissive green, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. As the reds-waited probe counts them, a movement's line turns red when, green or amber, it is neither, and micro's vehicles bound for it are those on its link whose route's next leg is on to the link it goes to. Each such vehicle at a red is, in turn: off course, on a lane that does not lead to that link; named by micro's log as waiting to give way at any step since the line last turned green, the log naming none while its line is not green; queued, below 2 m/s; or still driving up. A left turn is in its arrow while every line of the movements it gives way to, by meso's, is red, and permissive while any is green or amber; each tier's left-turners sent on while their line is open are counted by which, micro's as they cross on to the next link and meso's from its log. It prints, for each seed and on the mean over them, by the kind of link and turn, micro's vehicles at each red by where they are, and for left turns each tier's vehicles sent on in each green's arrow and permissive part. A probe; output is evidence about the engine, never about cities."

At cce710a, over 60 minutes and route seeds 1 to 8, means over the seeds; micro's vehicles bound for a movement at each red of its line, by where they are:

| | reds | bound for it | off course | gave way in the green | queued | driving up |
|---|---|---|---|---|---|---|
| from a gate, left | 480 | 0.826 | 0.000 | 0.287 | 0.191 | 0.347 |
| from a gate, straight on | 480 | 0.891 | 0.000 | 0.023 | 0.357 | 0.511 |
| from a gate, right | 480 | 1.354 | 0.007 | 0.000 | 0.718 | 0.630 |
| between signals, left | 960 | 0.736 | 0.000 | 0.298 | 0.389 | 0.048 |
| between signals, straight on | 960 | 0.310 | 0.000 | 0.005 | 0.182 | 0.122 |
| between signals, right | 960 | 1.462 | 0.004 | 0.000 | 0.773 | 0.684 |

Left-turners sent on in each green of their line, in the arrow and permissive:

| | greens | micro, arrow | micro, permissive | meso, arrow | meso, permissive |
|---|---|---|---|---|---|
| from a gate | 486 | 1.971 | 0.748 | 1.838 | 0.884 |
| between signals | 972 | 1.876 | 0.482 | 1.776 | 0.715 |

Seed ranges between signals, left: gave way in the green 0.279–0.333, queued 0.327–0.471; micro sent on in the arrow 1.832–1.947 and permissive 0.447–0.508. Meso's figures are the same each seed. A green begun within the run and not yet ended at its close is counted, so greens outnumber reds.

Its output is evidence about the engine, never about cities.
