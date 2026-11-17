---
name: "Draft open question: the foot a second, the MUTCD's clearance speed and the HCM's gap walking speed"
description: The engine's draft open question for traffic-design on mapping ft/s in its unit table, so the MUTCD timing's 3.5 ft/s clearance walking speed exports, and on where the HCM gap's 4 ft/s goes.
type: document
location:
  - kind: file
    value: docs/open-questions/traffic-design-fts-export.md
---

Read at commit 5d7dac29. Written in city-engine's fts-unit Extraction against traffic-design
at 0bd97e7b, it says the pin's omissions file leaves four parameters out for a unit, two for
"unit 'ft/s' has no engine unit" and two for "unit 'mph, with R in ft' has no engine unit", and
that the `UNITS` table maps neither. It quotes the MUTCD timing's formulation, "PCT = D_c / v_p
… v_p, 3.5 ft/s", its parameter node's 3.5 ft/s at verified with "It is about 1.07 m/s; the
source states ft/s" at inference, the HCM gap's Sp, 4 ft/s, naming no set beside the gap's two
TCQSM sets at 1.0 and 1.2 m/s, and the coefficients' "3.4614 mph, with R in ft" and "3.4415
mph, with R in ft". Of the engine it says the schema holds `ft/s` from dabc23f0 and `mph` from
6b1e52df, that game_walk_signals reads the set's `clearance_walking_speed` the day the pack
carries it and refuses the default beside it (67ef622e), that 3.5 ft/s is 1.0668 m/s, 0.3%
slower than the default's 1.07, the 18 m crossing clearing in 16.87 s against 16.82, and that
game_bend_speed reads the coefficient from its set (dc75586c) while "mph, with R in ft" is not
a unit the schema can list. It asks three things: whether the table can map `"ft/s": "ft/s"`,
so the timing's set carries the speed and the engine deletes its default; where the HCM gap's
4 ft/s goes, a third set, a parameter beside the sets or the sets' source, "the corpus's call";
and, for the coefficients, that the bend radius draft's first question stands, not repeated.
When answered the engine re-pins, deletes `pedestrian-clearance-speed`, and runs its crossing
check and the turning adjustment's pedestrian green on 1.0668 m/s "unless a decision keeps the
rounded figure, which would need a reason the corpus does not give". Not carried over.
