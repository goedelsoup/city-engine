---
name: civic-infrastructure's engine-pack omissions
description: What civic-infrastructure's engine-pack capability left out of its pack, and why, read in the sibling corpus at the engine's pin.
type: dataset
location:
  - kind: file
    value: ../civic-infrastructure/.yidam/computed/engine-pack-omissions.yml
---

Read at civic-infrastructure 9db9476c, the engine's pin, with `git show`, and nothing written,
together with the UNITS table of `.yidam/capabilities/engine-pack.py` at the same commit. Its
input commit is 5a4d8878. It exports 5 models, 15 parameter sets, 132 parameters, 2 effects, 49
costs, 3 revenues and 3 price indices, and no scenario or fixture; the five models are the AASHTO
1993 flexible structural number, design-ESAL accumulation, HERS pavement improvement, IEEE
C57.91 insulation ageing and the Shamir-Howard break model, the HERS model with the one set
wayback-20260116150128-https-rosap-ntl-bts-gov-view-dot.

It omits nine parameters. The six HERS Table 4-9 thicknesses,
parameter/hers-pavement-improvement-df-flexible-50000-esal.yml and its siblings at 150000,
500000, 2000000, 7000000 and over-7000000, each for "unit 'in' has no engine unit"; the AASHTO
equation's resilient moduli for silty and soft clay, each for "unit 'psi' has no engine unit";
and the break model's N(t0), for "standing is open". The UNITS table at the pin maps "per inch"
and "1/in" to the schema's `1/in` and has no entry for "in". It omits twenty costs: sixteen
roundabout construction and annual costs priced per installation or per roundabout per year,
"which none of the schema's per-units (lane-mi*in, lane-mi, ft, mi) carries"; the Maryland
baseline initial construction, the sum of two layer prices already exported; two national
drinking-water needs, totals and not per-unit costs; and a water-main cleaning project priced per
project. It omits one cost row, Philadelphia's 48-inch main at $6,000,000 a mile, one main inside
the transmission band. It omits no model, revenue or price index.

Read again at city-engine 19fac922, at the same pin, for the unit-series census. It omits nine
parameters: eight for a unit, 'in' 6 and 'psi' 2, and N(t0) for "standing is open". The
engine's schema lists both units, 'in' from 7f56928c and 'psi' from 00053a55, and the `UNITS`
table at the pin, 43 entries, maps neither: it maps "per inch" and "1/in" to `1/in` and has no
entry for "in" or "psi". All eight wait on the table alone.
