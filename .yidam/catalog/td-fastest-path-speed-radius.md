---
name: traffic-design model of fastest-path speed against radius
description: traffic-design's NCHRP 672 speed–radius relation, read in the sibling corpus and in its pack at the engine's pin.
type: document
location:
  - kind: file
    value: ../traffic-design/.yidam/corpus/model/fastest-path-speed-radius.yml
---

Read at traffic-design d247ce8c, the engine's pin, with `git show` and nothing written, and in
the pinned pack. The node gives "V = 3.4415 R^0.3861 for cross slope e = +0.02, and
V = 3.4614 R^0.3673 for e = −0.02, with V in mph and R in ft", tagged verified, and records
that "The TTI right-turn study advises against using horizontal-curve equations for right
turns". The pack exports the model with fidelity macro only, and two parameter sets that each
hold only the exponent, 0.3861 or 0.3673; the coefficients 3.4415 and 3.4614 are not exported
as parameters.

Read again at b06775a9, the engine's pin, with `git show` and nothing written. The model node
still reports that "The TTI right-turn study advises against using horizontal-curve equations
for right turns." Its coefficient nodes hold A, for example "3.4415 mph, with R in ft.", at
`[verified]`, but the pinned pack's two sets for the model carry only the exponents, and the
model is labelled macro.

Read again at 0bd97e7b, the engine's pin, with `git show` and nothing written, and in the pinned
pack. The model node is unchanged in what matters here: it says the relation "is a design
relation, not a fit to measured speeds", that by NCHRP Report 572 "the relation predicts the
speed on a curve that drivers actually hold, and overpredicts on a curve they are slowing into"
at inference, and that "The TTI right-turn study advises against using horizontal-curve
equations for right turns" at verified, with TTI's four sites at 27 to 86 ft mostly
underpredicted by 0 to 4 mph. The pack exports it as models[5] at fidelity macro with the two
sets cross-slope-e-minus-0-02 and cross-slope-e-plus-0-02, each one parameter, B as
exponent_minus 0.3673 or exponent_plus 0.3861, unit 1, verified. The coefficient node
parameter/fastest-path-speed-radius-coefficient-minus.yml reads "in the cross slope e = −0.02
set: 3.4614 mph, with R in ft. [verified]", symbol A, unit "mph, with R in ft"; the engine
quotes that span as the gameplay default fastest-path-speed-radius-coefficient from dd5b24a7.
The design-parameter nodes horizontal-curve-radius.yml and corner-radius.yml were read beside
it: the first holds Hu et al. 2024's fits over 200 to 650 m on secondary highways and a critical
radius of 600 m, the second a kerb return of 1.5 to 15 m.
