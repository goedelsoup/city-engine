---
name: city-engine link probe
description: An example that runs the meso example's whole-city lens beside meso alone at the busiest hour and sums each tier's vehicle-seconds link by link and by the kind of link, with micro's time stood, lost slowing and not, and lane changes.
type: report
location:
  - kind: file
    value: crates/game/examples/link-probe.rs
---

Run with `[SEED=n] cargo run --release -p game --example link-probe -- [minutes]`. It steps
both tiers as the meso example does, and a gate is a junction beyond the grid. "A probe;
output is evidence about the engine, never about cities."

At 88382ad, over 10 minutes with SEED 1 to 12, per vehicle that entered: micro 95.716 s on
its links (95.767 by the lens, which also counts those pending at a gate), meso 94.217 on its
links and by its log. On the 12 links from a gate to a signal micro took 30.065 s and meso
27.654, micro the slower by 2.411 (1.991 to 3.084, on every seed); between signals, 24 links,
55.768 against 56.117, by -0.349 (-2.432 to 1.145); on the 12 from a signal to a gate 9.883
against 10.445, by -0.562 (-0.769 to -0.398, on every seed). On the links from a gate micro's
vehicles stood, below 0.1 m/s, 13.154 s a vehicle, lost against v0 5.692 s while moving and
slowing (5.605 to 5.887) and 1.478 while moving and not, and changed lane 0.051 times a
vehicle; between signals 29.384, 9.955, 5.409 and 0.546; to a gate 0, 0, 1.633 and 0.176.
Its output is evidence about the engine, never about cities.

At e3a41f8 it also counts micro's stops, a vehicle falling below 0.1 m/s, and prints what the
game's IDM set loses against v0 slowing from v0 to below 0.1 m/s behind something standing on
an empty road, stepped at the micro step: 8.647 s with it 200 m ahead and 9.377 s with it
1000 m ahead, ending 3.04 m short. Over the same twelve seeds and 10 minutes, micro's vehicles
stopped 0.566 times a vehicle on the links from a gate (0.552 to 0.588), 1.180 between signals
and none on the links to a gate, so they lost 10.06 s slowing a stop on the links from a gate
(9.79 to 10.31) and 8.44 between signals (8.35 to 8.50); the other figures are as at 88382ad.
Its output is evidence about the engine, never about cities.
