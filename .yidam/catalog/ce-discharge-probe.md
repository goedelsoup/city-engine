---
name: city-engine discharge probe
description: An example that prints how fast each tier lets a queue go over a line, on the slow probe's road by second into the cycle with micro's arrivals as the slow probe sends them and spread over the cycle, and on the queue-start probe's released queue of 18 by vehicle.
type: report
location:
  - kind: file
    value: crates/game/examples/discharge-probe.rs
---

Run with `cargo run --release -p game --example discharge-probe`. "For each tier, the vehicles
over the line by each second into the cycle, from the green's start, on the mean over the cycles
from the third to the last fed, and the mean second into the cycle a vehicle crosses; then the
seconds a vehicle loses against v0 on the link and on the lane after. Micro runs as the slow
probe runs it, and on the mean over its first vehicle sent 0, 1, … 9 s into the run, which
spreads its arrivals over the cycle as meso's fluid source does. ... A probe; output is evidence
about the engine, never about cities."

At 5d904d8, on the slow probe's 200 m lane, a vehicle every 10 s in a 90 s cycle, 9.000 vehicles a
cycle crossed on each tier over cycles 3 to 36. Micro as the slow probe sends them crossed at
the same seconds of every cycle, in the seconds beginning 1, 4, 6, 8, 10, 11, 13, 15 and 20 s
into it; the mean second
into the cycle a vehicle crossed was 10.294 for it, 10.931 with its arrivals spread and 10.638
for meso. Lost against v0, s a vehicle, on the link and on the lane after: micro 30.177 and
3.079, with its arrivals spread 26.330 and 2.884, meso 25.707 and 6.249. On the queue of 18
released at 90 s, micro put the 1st over 1.77 s after the green, the 9th 17.02 and the 18th
32.90; meso 2.53, 18.46 and 39.00; the mean headway from the 2nd to the 17th micro 1.781 s, meso
1.916 s, and meso's curve at capacity 1.867 s. Its output is evidence about the engine, never
about cities.

At 768699b, meso again with the set's free-start head lag taken against its curve's capacity and
carried past it: on the slow probe's road the mean second into the cycle a vehicle crossed was
11.462, and it lost 26.533 s a vehicle on the link and 7.329 on the lane after; on the queue of
18 it put the 1st over 4.23 s after the green, the 9th 18.41, the 17th 32.63 and the 18th 38.00,
the mean headway from the 2nd to the 17th 1.767 s. The other runs are as before.
