---
name: "Draft open question: a fixture for MOBIL"
description: The engine's draft open question for traffic-design on exporting a scenario and fixtures for MOBIL from the source's on-ramp simulation.
type: document
location:
  - kind: file
    value: docs/open-questions/traffic-design-mobil-fixture.md
---

Read at commit ab15e07. It says no fixture in the pack runs MOBIL, sets out the lane-change
defect the engine fixed at 24a1ac7 and the two-lane counts at p 0, 0.5 and 1, and asks three
things. Should the pack add a scenario and fixtures for the source's peak lane-changing rates
at p 0 and p 1? Should the run's IDM values and car and truck mix become a parameter set? How
does the source count lane changes against density? Nothing in it has been written to
traffic-design.

Marked answered at commit dd38b6c. The answer was already in traffic-design at c5d4d6b3 (its
decision engine-pack-mobil-fixture, f427c89a): a finding holds the on-ramp peaks, about 1,100
and 600 per hour and kilometre of both lanes, and fixtures `mobil-onramp-peak-rate-p0` and
`-p1` are omitted because "the schema has neither unit", `1/(h km)` and `veh/h`. The run's IDM
values go in the scenario, not a parameter set.
