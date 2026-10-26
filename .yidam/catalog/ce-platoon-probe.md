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
