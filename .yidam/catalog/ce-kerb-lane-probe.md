---
name: city-engine kerb lane probe
description: An example that measures what micro's through traffic in the kerb lane costs its right-turners, and the kerb lane's make-up at a right turn's green start against meso's last cell, by link kind.
type: report
location:
  - kind: file
    value: crates/game/examples/kerb-lane-probe.rs
---

Run with `cargo run --release -p game --example kerb-lane-probe`, read at commit dad176e. "On each
link from a gate to a signal or between signals with a signalled right turn and a signalled way
straight on, the kerb lane is the lane leading on to the right turn. Each step, micro's vehicles
bound straight on, their next leg on to the link straight ahead, are counted in the kerb lane or
another; standing right-turners while the right turn is green and no crossing holds it are named
by the vehicle just ahead in their lane, none, one bound straight on or one bound right; and
standing vehicles bound straight on in the kerb lane while their way is green with a right-turner
just ahead, by whether a crossing holds the right turn."

At dad176e, on the game's defaults with walkers over 60 minutes:

| | from a gate to a signal | between signals |
|---|---|---|
| right turns' greens | 480 | 960 |
| share of straight-on vehicle-seconds in the kerb lane | 0.60 | 0.42 |
| straight on sent from the kerb lane | 548 | 734 |
| its standing behind a right-turner, s each: right turn open | 1.40 | 0.74 |
| — right turn held by walkers | 6.41 | 4.86 |
| right-turners sent | 1016 | 2455 |
| their standing with the way open, s each: none ahead | 0.07 | 0.04 |
| — behind one bound straight on | 0.79 | 0.22 |
| — behind one bound right | 1.87 | 1.64 |
| at a right turn's green start, within 20 m of the kerb lane's end: bound right | 1.39 | 1.71 |
| — bound straight on | 0.77 | 0.57 |
| right-turners on the kerb lane then | 2.70 | 2.87 |
| — with one bound straight on ahead in the lane | 1.42 | 0.60 |
| meso's last cell then: bound right | 1.53 | 2.01 |
| — bound straight on | 1.97 | 1.78 |

Meso's last cell is the right turn's group of two lanes, shared with straight-on traffic. Its
output is evidence about the engine, never about cities.
