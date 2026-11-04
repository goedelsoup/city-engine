---
name: "Draft open question: the heavy-vehicle share of a land use's trips"
description: The engine's draft open question for land-use-activity on the share of each land use's vehicle trips made by heavy vehicles.
type: document
location:
  - kind: file
    value: docs/open-questions/land-use-activity-heavy-vehicle-share.md
---

Read at its first commit. It says land-use-activity's pack counts vehicle trips with no class, so
the engine's heavy vehicles come from a gameplay default of a fifth of the trip ends at land use
130, borrowed from traffic-design's on-ramp scenario. It asks whether ITE or another source the
corpus holds gives truck trip rates or shares by land use, whether the pack could export them,
and, since civic-infrastructure says vehicle mix comes from travel-demand and traffic-design,
where the share belongs. city-engine wrote nothing to land-use-activity; its status, revised at
2026-11-04, says the maintainer carried it over that day and the engine's pin holds no answer.

Re-read at 3321a8a. Its status now says it is answered at land-use-activity 5098ad42, that the
game takes land use 130's weekday daily share, 0.17, and that "No share is held for 220 or 221,
and 210's is for the PM peak only, so the game's housing still sends no heavy vehicles."
