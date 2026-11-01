---
name: city-engine stand probe
description: An example that runs the link probe's whole-city lens at the busiest hour and reads micro's vehicles stood on the links into a signal, by lane and by meso's cells back from the line, their gaps against s0, how far back each lane's queue reaches, where its head stands and how soon a head stood at the green moves off and crosses.
type: report
location:
  - kind: file
    value: crates/game/examples/stand-probe.rs
---

Run with `[SEED=n] cargo run --release -p game --example stand-probe -- [minutes]`. "For the
links from a gate and those between signals it sums the vehicle-seconds stood, below 0.1 m/s,
by lane from the kerb and by 20 m of distance back from the line, meso's cells; the gap a
vehicle stands at behind another stood in its lane, its mean and quartiles, against s0; and how
far back the queue in each lane reached ... A probe; output is evidence about the engine, never
about cities."

At 63d8ea5, over 10 minutes with SEED 1 to 12, s0 2.983 m: the gap behind a stood vehicle was
2.984 m on the mean on every seed, on both kinds of link, its quartiles 2.982 to 2.983 m on the
game's seed. Between signals micro stood 15.88 s a vehicle in the kerb lane (15.16 to 16.41),
8.03 in the middle (7.44 to 8.93) and 5.42 in the outermost (4.96 to 6.05), 29.3 in all, of
which 14.22, 7.85 and 5.04, 27.1, in the 20 m before the line; each lane's queue, while one
stood, reached back 11.8, 7.1 and 8.7 m on the mean. From a gate it stood 6.80, 3.16 and 3.20
s, 13.2, of which 6.53, 3.15 and 3.17 in the last 20 m, its queues reaching 8.5, 5.0 and 6.7 m.
On the game's seed over 30 minutes between signals 16.72, 9.25 and 6.26 s, 15.16, 9.00 and 5.75
of them in the last 20 m, the queues reaching 11.8, 7.4 and 9.0 m. Its output is evidence about
the engine, never about cities.

At bf97321, which adds "the frontmost stood vehicle's distance from the line, its front's,
mean and quartiles; and for each head stood when its lane's own line turns green, the seconds
from the green to its moving off, at 0.1 m/s, and to its front's crossing the line", over 10
minutes with SEED 1 to 12: the head of a lane's queue stood with its front 2.982 m from the line
at every quartile on every seed and both kinds of link, 3.19 to 3.25 m on the mean from a gate
and 3.30 to 3.38 between signals. Of 1972 heads stood at the green from a gate and 3889 between
signals, the median moved off 0.1 s after it, 0.079 to 0.089 s on the mean by seed, and crossed
the line 1.8 s after it at the median, 1.59 to 1.62 s on the mean from a gate and 1.66 to 1.69
between signals. On the game's seed over 30 minutes the same: 2.982 m at every quartile, 515 and
1091 heads crossing 1.608 and 1.680 s after the green on the mean. Its output is evidence about
the engine, never about cities.
