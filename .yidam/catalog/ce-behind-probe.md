---
name: city-engine behind probe
description: An example that names what is just ahead of micro's vehicles more than 20 m from a line as its green ends and still on the link at the next green, with their speed and gap, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/behind-probe.rs
---

Run with `cargo run --release -p game --example behind-probe`, read at commit c71fbf2. "At each
green's end on a movement out of a link from a gate to a signal or between signals, micro's
vehicles on the link bound for it, their next leg on to the link it goes to, more than 20 m from
their lane's end are read, and those still on the link at the next green are counted: by their
speed then, and by the vehicle just ahead of each on its lane, none, or one standing or moving,
bound for the same link or another, with the gap to it."

At c71fbf2, on the game's defaults with walkers over 60 minutes, a green, by what is ahead: count,
mean speed as the green ends, and mean gap:

| link kind | turn | greens | in all | none ahead | standing, same way | standing, elsewhere | moving, same way | moving, elsewhere |
|---|---|---|---|---|---|---|---|---|
| gate to signal | left | 480 | 0.298 | 0.129 at 17.36 m/s | 0.067 at 9.62, 59.4 m | — | 0.102 at 11.77, 74.2 m | — |
| gate to signal | straight on | 480 | 0.567 | 0.160 at 19.57 | 0.085 at 0.92, 11.5 m | 0.075 at 0.32, 8.7 m | 0.075 at 3.38, 13.9 m | 0.171 at 4.07, 18.7 m |
| gate to signal | right | 480 | 0.940 | 0.100 at 19.17 | 0.248 at 0.67, 10.7 m | 0.096 at 0.76, 11.2 m | 0.356 at 5.22, 26.8 m | 0.140 at 4.28, 17.2 m |
| between signals | left | 960 | 0.196 | 0.027 at 15.64 | 0.123 at 1.82, 17.2 m | — | 0.046 at 4.61, 21.8 m | — |
| between signals | straight on | 960 | 0.171 | 0.020 at 19.09 | 0.020 at 0.00, 8.0 m | 0.037 at 0.01, 8.0 m | 0.041 at 2.21, 10.8 m | 0.053 at 2.98, 12.8 m |
| between signals | right | 960 | 0.894 | 0.053 at 15.59 | 0.260 at 0.59, 9.9 m | 0.043 at 0.33, 9.3 m | 0.469 at 5.22, 18.5 m | 0.069 at 4.21, 18.1 m |

Left turns have a lane of their own, so none waits behind one bound elsewhere. Its output is
evidence about the engine, never about cities.
