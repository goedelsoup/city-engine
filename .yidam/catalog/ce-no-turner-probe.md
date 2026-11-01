---
name: city-engine no-turner probe
description: An example that, at each walker release on a green line, names what micro has on the link bound for the movement and sets micro's vehicles bound for it beside meso's on the link and in its last cell, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/no-turner-probe.rs
---

Run with `cargo run --release -p game --example no-turner-probe`, read at commit f545649. It runs
"the lens with walkers and meso alone held for the crossings they have in use, stepped as the
link probe steps them." "On the lens's step its walkers cleared, micro's vehicles on the link
bound for the movement, its next leg on to the link the movement goes to, are read, and the one
nearest its lane's end names the release: none on the link; a head standing within 10 m of the
end of a lane leading on to it, micro's restart; one standing farther back, behind a vehicle
bound elsewhere or with none ahead; one moving, within 30 m of its lane's end, within 100 m, or
farther; or one on a lane that does not lead on to it." For each it prints "micro's vehicles on
the link bound for the movement, and meso's on the link and in its last cell bound for it as
meso steps over the release."

At f545649, on the game's defaults over 60 minutes, releases on a green, then a release micro's
vehicles on the link bound for the movement, meso's, and meso's in its last cell:

| link kind | turn | micro has | releases | micro | meso | meso, last cell |
|---|---|---|---|---|---|---|
| gate to signal | left | none on the link | 187 | 0.00 | 0.47 | 0.31 |
| gate to signal | left | a head standing at the line | 149 | 2.51 | 1.48 | 0.97 |
| gate to signal | left | moving within 30 m | 50 | 1.44 | 1.01 | 0.63 |
| gate to signal | left | moving within 100 m | 27 | 1.00 | 0.71 | 0.45 |
| gate to signal | left | moving farther back | 21 | 1.00 | 0.78 | 0.43 |
| gate to signal | right | none on the link | 55 | 0.00 | 0.90 | 0.81 |
| gate to signal | right | a head standing at the line | 291 | 4.10 | 2.57 | 2.14 |
| gate to signal | right | standing behind one bound elsewhere | 9 | 5.33 | 1.57 | 1.21 |
| gate to signal | right | moving within 30 m | 21 | 2.05 | 1.68 | 1.46 |
| gate to signal | right | moving within 100 m | 4 | 1.00 | 1.44 | 1.26 |
| gate to signal | right | moving farther back | 5 | 1.00 | 1.07 | 0.96 |
| between signals | left | none on the link | 379 | 0.00 | 0.43 | 0.34 |
| between signals | left | a head standing at the line | 172 | 2.82 | 1.46 | 1.01 |
| between signals | left | moving within 30 m | 137 | 1.64 | 0.85 | 0.69 |
| between signals | left | moving within 100 m | 80 | 1.31 | 0.71 | 0.19 |
| between signals | left | moving farther back | 6 | 1.00 | 0.35 | 0.28 |
| between signals | right | none on the link | 120 | 0.00 | 1.35 | 1.23 |
| between signals | right | a head standing at the line | 617 | 4.20 | 4.01 | 3.02 |
| between signals | right | standing behind one bound elsewhere | 11 | 3.09 | 1.95 | 1.90 |
| between signals | right | moving within 30 m | 37 | 2.62 | 3.13 | 2.37 |
| between signals | right | moving within 100 m | 8 | 1.12 | 1.44 | 1.06 |
| between signals | right | moving farther back | 3 | 1.00 | 1.64 | 1.59 |

Straight on, from a gate, 29 releases, 19 on a head standing at the line with micro 5.26 and
meso 5.65 bound for it. No release found a vehicle standing farther back with none ahead, or
on a lane not leading on to the movement. Its output is evidence about the engine, never about
cities.
