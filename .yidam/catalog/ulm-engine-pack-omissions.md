---
name: urban-land-markets' engine-pack omissions
description: What urban-land-markets' engine-pack capability left out of its pack, and why, read in the sibling corpus at the engine's pin.
type: dataset
location:
  - kind: file
    value: ../urban-land-markets/.yidam/computed/engine-pack-omissions.yml
---

Read at city-engine 19fac922, in urban-land-markets at the engine's pin adfc721cc76a2eb4, and
not written. Its input commit is fd7da56c. It exports 3 models, 13 parameter sets, 48
parameters, 4 effects, 1 effect magnitude, 5 values and 2 costs, and no scenario, fixture or
source term; the models are Ahlfeldt, Redding, Sturm and Wolf's quantitative city, Ciccone and
Hall's density production function and the residual land value pro forma. It omits four models:
Alonso–Muth–Mills bid rent, the hedonic price function and Rosen–Roback spatial equilibrium,
each because "no parameter of it is exported", and Heblich, Redding and Sturm's commuting
gravity city because "no formulation line carries [verified] or [inference]". It omits nine
parameters: the bid-rent model's five, agricultural rent, t, t in money, t in time and y, the
hedonic function's beta_k, and the pro forma's construction cost and GDV, each because
"standing is open"; and the hedonic test-score coefficient for "unit 'log house price per point
of 4th-grade MEAP reading-plus-mathematics score' has no engine unit". It omits three effect
magnitudes: school quality's, because the working paper's text gives 2.1% a standard deviation
and the abstracts 2.5%, "and which the published tables carry is [open]"; rent-control
withdrawal's, "a model result, not an observed one"; and regulation's, "the node states no
size". The capability's `UNITS` table at the pin is the schema's units mapped to themselves
with the corpus's spellings beside them, and names no MEAP point. The one omission for a unit is
a semi-elasticity on a test score the engine has no measure of.
