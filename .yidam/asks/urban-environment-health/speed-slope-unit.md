---
pin: a4a940becc2654d33fc036aa5a6556d789ea114f
status: answered
answered_at: a4a940becc2654d33fc036aa5a6556d789ea114f
---
# Prompt for urban-environment-health: a unit for Tier 2's speed-correction slopes

**For:** a session working in urban-environment-health. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-environment-health at `0a01d4fc`, the engine's pin: its
`engine-pack-omissions.yml`, `source-term/road-vehicle-non-exhaust-pm25.yml`,
`parameter/road-vehicle-non-exhaust-pm25-s-b-v-40-to-95-slope-tier-2.yml` and
`parameter/road-vehicle-non-exhaust-pm25-s-t-v-40-to-90-slope-tier-2.yml`.
**Status:** answered at urban-environment-health `a4a940be`, the engine's re-pin. The slope
nodes still write their unit as unstated, but the capability now maps them to `1/(km/h)` from
the nodes' sentence "it is per km/h", at `[inference]`: `s_b_v_40_to_95_slope` −0.027 and
`s_t_v_40_to_90_slope` −0.00974. The Tier 2 set now carries a context beside it: "V is the mean
trip speed, not the constant travelling speed, and the corrections, measured on passenger cars,
are to be used for all vehicle categories." Nothing has been written to
urban-environment-health. The game runs Tier 2 from `bdcd655`: micro logs each vehicle's mean
speed on micro and its metres take it, and meso's metres take meso's mean speed over all its
vehicles.

---

city-engine reads urban-environment-health through its engine pack. At the pin, the pack's
`tier-2` set exports the road-wear factor and the tyre and brake speed corrections below 40
km/h, above 90 and 95 km/h, and the intercepts of the bands between. It leaves the two slopes
out with "unit 'unstated': the cited source states no unit for it". So Tier 2 has no factor
from 40 to 90 or 95 km/h. The engine's vehicles run free at about 72 km/h, inside both bands.
Nothing here is a claim about roads or air. It is about what the pack lets an engine run.

## What the nodes already say

The brake slope's node reads: "The equation prints no unit for it; with V in km/h and S_B
dimensionless it is per km/h. [inference]" Its `unit` property is still `unstated`, and that
property is what the pack reads. From `49565d1` the engine's schema lists `1/(km/h)`, a
coefficient per km/h, converted to per m/s.

## What the engine asks

1. Can the two slope nodes state their unit as per km/h, under the tier the inference has, so
   the capability can map them to `1/(km/h)`?
2. The node says "V is the mean trip speed, not the constant travelling speed". Would the corpus
   want the pack to carry that beside the set, so an engine does not apply the correction to an
   instantaneous speed?
