---
name: city-engine lag restart probe
description: An example that runs the starter city's lens with walkers beside meso alone held for their crossings with the lag after walkers, and at each walker release on a green line asks meso's test of a queue at the line beside micro's, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/lag-restart-probe.rs
---

Run with `cargo run --release -p game --example lag-restart-probe`, read at commit 437bf3d. It
runs "the lens with walkers and meso alone held for the crossings they have in use, with the
lag after walkers, stepped as the link probe steps them." A release is "every movement it held
whose line is green and that no other crossing still holds" each time "a crossing's walkers
clear". For each it asks "meso's test of a queue at the line, the density of its lane group's
last cell past the curve's critical density, which starts the head lag from the release, and
micro's, a head standing within 10 m of the end of a lane serving the movement and bound for
it, which moves off from a stand, read on the lens's step its walkers cleared." Beside them,
"the most the lag could withhold on those meso restarts: the movement's lanes at the curve's
capacity over the head lag's held seconds to the green's end."

At 437bf3d, on the game's defaults over 60 minutes, meso's critical density 0.0413 vehicles a
metre a lane and capacity 0.5356 vehicles a second a lane. Releases, then those where both
tests fire, micro's alone, meso's alone and neither, then the most meso could withhold where
micro's head stood and where none did:

| link kind | turn | releases | both | micro only | meso only | neither | withhold, stood | withhold, not |
|---|---|---|---|---|---|---|---|---|
| gate to signal | left | 394 | 69 | 64 | 27 | 234 | 45.3 | 18.5 |
| gate to signal | straight on | 16 | 9 | 0 | 7 | 0 | 14.3 | 10.9 |
| gate to signal | right | 365 | 193 | 86 | 18 | 68 | 133.6 | 13.2 |
| between signals | left | 755 | 83 | 86 | 51 | 535 | 42.0 | 34.5 |
| between signals | straight on | 7 | 3 | 0 | 4 | 0 | 4.9 | 4.7 |
| between signals | right | 763 | 518 | 81 | 69 | 95 | 345.1 | 49.3 |

From minute 40, right turns: from a gate 131 releases, both 70, micro only 24, meso only 4,
neither 33; between signals 263, both 185, micro only 29, meso only 18, neither 31. Left turns:
from a gate 134, both 28, micro only 15, meso only 0, neither 91; between signals 265, both 33,
micro only 25, meso only 20, neither 187.

A first version read micro's test as meso stepped, not on the lens's step the walkers cleared;
by then micro's heads had mostly moved off, and it found a head standing on 14 of 365 right-turn
releases from a gate. Its output is evidence about the engine, never about cities.
