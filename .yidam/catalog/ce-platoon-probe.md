---
name: city-engine platoon probe
description: An example that prints the busiest hour's assigned flows by arc, or prices a file of such flows on its commit's arcs, giving their relative gap, time and wait per vehicle, and how far the assignment moves them.
type: report
location:
  - kind: file
    value: crates/game/examples/platoon-probe.rs
---

Added at 48bd1bc. Copied into worktrees at a91cbfb, d329f93 and main at 68d6d8c, it
was run with DUMP at a91cbfb, before the assignment charged a wait at red, and with FLOWS on
that file at the other two. At d329f93, which charges each driver by when it crossed the line
before: "the given flows: relative gap 0.0347, 88.95 s a vehicle, 56.20 of it waiting"; "this
commit's flows: relative gap 0.0038, 92.62 s a vehicle, 59.86 of it waiting"; "assigned from the
given flows: relative gap 0.0000, 92.73 s a vehicle, 59.98 of it waiting"; "the arcs' flows
change by 0.425 of the given flow summed, ending 0.093 from this commit's flows". At 68d6d8c,
with a lone driver's wait: "the given flows: relative gap 0.0311, 94.10 s a vehicle, 61.35 of it
waiting"; "this commit's flows: relative gap 0.0001, 91.07 s a vehicle, 58.32 of it waiting";
assigned from them, 91.06 s, ending 0.041 from that commit's flows. The busiest hour is 17:00,
3,850 vehicles an hour. Its output is evidence about the engine, never about cities.

At ecdce135, with the HCM control delay at flow, the busiest hour 17:00 at 4,404 vehicles an
hour, the routes the lone driver's wait gives on the same commit priced by the control delay:
"the given flows: relative gap 0.0109, 118.06 s a vehicle"; "this commit's flows: relative gap
0.0001, 117.27 s a vehicle"; "assigned from them, the arcs' flows change by 0.248 of the given
flow summed, ending 0.009 from this commit's flows". The control delay's routes priced by the
lone driver's wait: "the given flows: relative gap 0.0002, 112.12 s a vehicle, 75.06 of it
waiting"; "this commit's flows: relative gap 0.0001, 112.08 s a vehicle, 75.01 of it waiting";
"ending 0.151 from this commit's flows". Under the control delay a signal's delay is in the arc's
time, not its wait. Its output is evidence about the engine, never about cities.

At f1004db5, with the HCM pedestrian adjustment on the macro, the busiest hour 17:00 at 4,404
vehicles an hour: "this commit's flows: relative gap 0.0001, 117.87 s a vehicle, 0.47 of it
waiting". The routes without the adjustment priced with it: "relative gap 0.0003, 117.88 s a
vehicle"; assigned from them the flows change by 0.017 of the given flow summed, ending 0.007
from this commit's flows. Its output is evidence about the engine, never about cities.
