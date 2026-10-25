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
