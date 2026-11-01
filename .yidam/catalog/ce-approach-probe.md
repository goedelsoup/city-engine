---
name: city-engine approach probe
description: An example that runs the slow probe's road on both tiers and prints, by meso's cells back from the line, micro's loss against v0 stood, slowing and not beside meso's loss at its curve's speed, plain and with the approach slowing, and micro's moving loss by the gap to the stand ahead beside the IDM set's lone car slowing to a stand.
type: report
location:
  - kind: file
    value: crates/game/examples/approach-probe.rs
---

Run with `cargo run --release -p game --example approach-probe`. "By meso's cells back from the
line, for each vehicle that left the link: micro's seconds lost against v0, ∫(1 − v/v0) dt,
stood (below 0.1 m/s), slowing (slower than the step before) and not; meso's lost at its
curve's speed for each cell's density ... Then micro's slowing and not by the gap to the stand
ahead in 20 m bins ... A probe; output is evidence about the engine, never about cities."

At 9a870f5, on 200 m, 353 vehicles left micro's link and meso sent 330.0; by 20 m cells back
from the line, s a vehicle: cell 0 micro 17.622 (14.639 stood, 1.393 slowing, 1.590 not), meso
14.296; cell 1 micro 7.821 (4.705, 1.761, 1.355), meso 7.853; cell 2 micro 3.438 (0.856, 1.751,
0.831), meso 1.226; cells 3 to 9 micro 0.764, 0.434, 0.265, 0.176, 0.119, 0.078, 0.035, all but
0.030 of it slowing, and meso 0.004 each; in all micro 30.751 and meso 23.405. Micro's loss here
is all its vehicles' on the link over those that left it, where the slow probe's 30.128 is those
that left; meso's is at its curve's speed alone. Micro's slowing by the gap to the stand ahead,
0 to 200 m in 20 m bins: 4.142, 0.911, 0.369, 0.298, 0.220, 0.139, 0.094, 0.054, 0.025, 0.006,
6.258 in all, and 0.488 slowing and 3.804 not with none ahead; the lone car slowing to a stand
from 1000 m back loses 5.689, 1.150, 0.603, 0.387, 0.262, 0.196, 0.150, 0.122, 0.096, 0.077 in
those bins and 0.645 beyond 200 m. On 120 m: cells 0 to 5 micro 15.526, 6.443, 2.111, 0.656,
0.378, 0.267, meso 14.294, 7.808, 1.226, 0.004, 0.004, 0.004; in all micro 25.382, meso 23.341;
micro's slowing by the gap 3.724, 0.835, 0.347, 0.323, 0.156, 0.049 and none past 120 m. Its
output is evidence about the engine, never about cities.

At 08080c0, meso run again with the set's slowing back from a stand, 3.874 s, charged each
vehicle crossing on while a queue stands ahead of the link's first cell: on 200 m its cells lost
13.822, 6.689, 0.521 in cells 0 to 2 against 14.296, 7.853, 1.226 without it, and 0.005 each
behind them; 21.069 in its cells and 2.815 held before the first cell, against 23.405 in its
cells without it. On 120 m 13.583, 6.649, 0.520 against 14.294, 7.808, 1.226; 20.769 in its
cells and 2.815 before the first against 23.341. The micro figures are as before.
