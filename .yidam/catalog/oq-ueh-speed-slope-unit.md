---
name: "Draft open question: a unit for Tier 2's speed-correction slopes"
description: The engine's draft open question for urban-environment-health on stating the unit of its two Tier 2 speed-correction slopes.
type: document
location:
  - kind: file
    value: docs/open-questions/urban-environment-health-speed-slope-unit.md
---

Read at commit 53d87ac. It says urban-environment-health's pack at 0a01d4fc leaves the brake and
tyre speed-correction slopes out as "unit 'unstated'", so Tier 2 has no factor from 40 to 90 or
95 km/h, where the engine's vehicles run free. Each slope node infers "it is per km/h" under
`[inference]` while its `unit` property stays `unstated`. It asks whether the nodes can state
per km/h, which the schema lists as `1/(km/h)` from 49565d1, and whether the pack should say
that V is the mean trip speed. Nothing in it has been written to urban-environment-health.
