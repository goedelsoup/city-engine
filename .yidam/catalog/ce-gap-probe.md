---
name: city-engine gap probe
description: An example that routes each hour of the starter city's day as the game does, from nothing and from those routes, and gives the relative gap the assignment reports beside the gap at the prices its own flows give.
type: report
location:
  - kind: file
    value: crates/game/examples/gap-probe.rs
---

Added at 5fca9d4 and run there. For every hour from 00:00 to 23:00, from nothing and from those
routes alike, the gap at the capacities and waits the routes' own flows give is at most 0.00009,
against the target "relative gap 0.0001 within 200 iterations a round". Two hours reach it:
"08:00   3547 |   0 0.00009 0.00009 |   0 0.00009 0.00009 |" and
"15:00   3333 |   0 0.00009 0.00009 |   0 0.00009 0.00009 |". The busiest hour reads
"17:00   3850 |   0 0.00007 0.00007 |   0 0.00007 0.00007 |". The reported gap and the gap at
the flows' own prices agree to five places at every hour but 01:00 to 03:00, where from nothing
it reports 0.00000 and the flows' prices give 0.00001 to 0.00002. Every run's last round took 0
iterations. Its output is evidence about the engine, never about cities.
