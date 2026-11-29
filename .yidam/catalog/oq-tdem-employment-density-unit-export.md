---
name: "Draft open question: map employees per commercial/industrial acre, and export Model 26W's density terms"
description: The engine's draft open question for travel-demand asking its pack to map the density nodes' verified unit to the engine's new one and export the five terms, to drop the per-square-mile row from its unit table, and whether the estimation data's median and maximum density are figures it would export.
type: document
location:
  - kind: file
    value: .yidam/asks/travel-demand/employment-density-unit-export.md
---

Read at commit e13833be, against travel-demand at b4522b05. It says the five density nodes hold
the variable per employees per commercial/industrial acre, net, at [verified], with the unit
property `per (employees / commercial-industrial acre)`, and that the capability omits the terms
because "the schema has no unit for it", while the pin's omissions file still gives the older
reason that the node "holds the unit open". It says the engine's schema lists
`1/(employees/commercial-industrial acre)` and `employees/commercial-industrial acre` from
690435b4 and retires `1/(employees/mi^2)`, and that the binding reads the five terms from the
pack the day its set carries them. It asks three things: whether the capability will map the unit
and export the terms at their tier; whether the per-square-mile row can leave the unit table; and
whether the data's median, 24, and maximum, 1,068, are figures the corpus would export or would
leave to the engine. It cites the work density probe's reading, the city's blocks at 28 to 319
jobs an acre on the probe's own floor areas a worker. Nothing in it has been written to
travel-demand.
