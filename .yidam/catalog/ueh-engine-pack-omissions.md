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
