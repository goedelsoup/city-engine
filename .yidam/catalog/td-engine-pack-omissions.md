---
name: traffic-design's engine-pack omissions
description: What traffic-design's engine-pack capability left out of its pack, and why, read in the sibling corpus at the engine's pin.
type: dataset
location:
  - kind: file
    value: ../traffic-design/.yidam/computed/engine-pack-omissions.yml
---

Read at city-engine 5d7dac29, in traffic-design at the engine's pin 0bd97e7bbd960c2f, and not
written. Among the parameters it leaves out for a unit are four this corpus reads around the
pack or asks for: `parameter/mutcd-pedestrian-signal-timing-clearance-walking-speed.yml` and
`parameter/hcm-pedestrian-critical-gap-walking-speed.yml`, each because "unit 'ft/s' has no
engine unit", and `parameter/fastest-path-speed-radius-coefficient-minus.yml` and `-plus.yml`,
each because "unit 'mph, with R in ft' has no engine unit". The capability's `UNITS` table, in
`.yidam/capabilities/engine-pack.py` at the same pin, maps `m/s`, `km/h`, `ft`, `mi` and `mile`
among its entries, and neither `ft/s` nor `mph`; it looks a unit up by its exact string, so a
unit the engine's schema lists reaches the pack only once the table maps it. The engine's
schema carries `mph` from city-engine 6b1e52df and `ft/s` from dabc23f0, so the four wait on
the table, and the coefficients' unit, carrying R's, on more than a mapping.

Read again at city-engine 19fac922, at the same pin, for the unit-series census. Its input
commit is 9359308c. It omits 43 parameters, 36 for a unit and 7 for other reasons: 4
"distribution swept without the values the schema needs", 2 "no [verified] within 600 bytes of
its value", 1 "observed range, no distribution stated". The 36 fall under twenty unit strings:
'm/s per ped/m²' 8 and 'm/s per (ped/m²)²' 2, the social force set's; 'h/pc' 3; 'unstated' 3;
'cells' 2 and 'cells/s' 1; 'mph, with R in ft' 2; 'ft/s' 2; 'kg' 2 and 'N', 'kg/s²' and
'kg/(m·s)' 1 each; 'pc/HV', 'pc/h', 'pc/bicycle', 'pc/veh' and 'lanes' 1 each; 's, with Pf in
persons and Df in m' and 'persons/s, with P in persons and D in m' 1 each; and 'arbitrary' 1.
Of the twenty the engine's schema at dabc23f0 lists one, ft/s, and the corpus's `UNITS` table,
29 entries, maps none. So two of the 36 wait on the table alone, two on a compound unit that
carries R's, and 32 on units the engine does not list.
