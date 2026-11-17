---
name: urban-environment-health's engine-pack omissions
description: What urban-environment-health's engine-pack capability left out of its pack, and why, read in the sibling corpus at the engine's pin.
type: dataset
location:
  - kind: file
    value: ../urban-environment-health/.yidam/computed/engine-pack-omissions.yml
---

Read at urban-environment-health cd5c3380, the engine's pin, with `git show`, and nothing
written, together with the parameter nodes it names. It leaves out 17 parameters: the 16 CNOSSOS
rolling-noise coefficients A_R and B_R for category 1 in eight octave bands, for "unit
'unstated': the cited source states no unit for it", and the Tier 2 road-wear TSP factor
`parameter/road-vehicle-non-exhaust-pm25-ef-r-tier-2.yml`, 0.015 g/km, for "unit 'g/km' with no
per-vehicle statement on the node". That node holds open "Whether the road-wear factor is per
vehicle-kilometre, as the tyre and brake ones are"; the A_R nodes note "The table states no
unit; L_WR is a sound power level in dB." The Tier 2 speed factors the corpus holds are the two
below 40 km/h; no node gives one at or above it.

Read again at the pin f3704525b268. A new list, awaiting_format, holds six figures the pack has no
place for, each with the place urban-environment-health's engine-pack decision proposes for it,
its node, span and tier, all verified. On exposure/road-traffic-noise-lden.yml, an
evening_penalty of 5 dB on "with a 5 dB penalty" and a night_penalty of 10 dB on "added to the
evening and 10 dB to the night", proposed as exposures[...].parameters; and the day 07:00-19:00,
the evening 19:00-23:00 and the night 23:00-07:00 in local time on "by default 07.00 to 19.00,
19.00 to 23.00 and 23.00 to 07.00 local time.", proposed as exposures[...].periods, each noting
"The act's default; a Member State chooses when the day starts and may shorten the evening by
one or two hours, lengthening the day or night to match." On
exposure-pathway/road-noise-ischaemic-heart-disease.yml, 54 dB on "The curve suggests a
threshold at 54 dB,", proposed as effects[road-noise-raises-ihd-incidence].magnitude.threshold,
noting "Suggested by the curve, not estimated as a parameter; the effect's basis also says none
below about 55 dB."

Read again at city-engine 19fac922, at the pin f3704525b268, for the unit-series census. Its
input commit is 47ba94c0. It omits one parameter, `parameter/who-heat-trip-distance-cycling.yml`,
for "unit 'km/trip' has no engine unit"; the schema does not list km/trip and the table, 23
entries, does not map it. The sixteen CNOSSOS coefficients and the road-wear factor read at
cd5c3380 are no longer among the omitted parameters.
