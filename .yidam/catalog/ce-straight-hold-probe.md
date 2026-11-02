---
name: city-engine straight-hold probe
description: An example that classes each of micro's straight-on vehicles on a link into a signal, through its green, by what holds it, its own crossing or the head of its lane, against meso's seconds a green its straight-on movement is held for a crossing, and counts the lanes carrying both straight-on and right-turning vehicles.
type: report
location:
  - kind: file
    value: crates/game/examples/straight-hold-probe.rs
---

Run with `cargo run --release -p game --example straight-hold-probe -- [minutes]`, read at
commit 3b84b75. "Each micro step, each vehicle on a link from a gate to a signal or between signals
whose next leg goes straight on, while its line is green, is counted as moving, at or above 0.1
m/s, or standing: for a crossing over its own turn in use, the one over its link's end or over
the start of the link it goes to; else by the vehicle nearest its lane's end, as the head:
itself, with its way open; a standing right-turner held for a crossing over its turn; another
standing right-turner; a standing straight-on vehicle; or a moving one."

Over 60 minutes at the busiest hour, micro's seconds each straight-on vehicle sent spends in its
green:

| | gate to signal | between signals |
|---|---|---|
| lanes with straight-on vehicles that also turn right | 12 of 24 | 24 of 48 |
| sent, micro / meso | 1476 / 1443.7 | 2944 / 2750.7 |
| moving | 6.40 | 5.27 |
| standing for its own crossing | 0.44 | 0.12 |
| head itself, way open | 0.13 | 0.05 |
| head a right-turner held for walkers | 3.02 | 1.55 |
| head another standing right-turner | 0.07 | 0.01 |
| head a standing straight-on vehicle | 0.05 | 0.10 |
| head moving | 0.93 | 0.58 |
| meso's straight-on movement held for a crossing, s a green | 0.34 | 0.22 |

Its output is evidence about the engine, never about cities.
