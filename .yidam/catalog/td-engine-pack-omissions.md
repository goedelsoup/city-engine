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
