---
name: travel-demand's mode-choice models and their omissions
description: travel-demand's two mode-choice model nodes, their parameter nodes, and what its engine-pack capability left out of them, read in the sibling corpus at the engine's pin.
type: dataset
location:
  - kind: file
    value: ../travel-demand/.yidam/computed/engine-pack-omissions.yml
---

Read at travel-demand b21e6d3a, the engine's pin, with `git show`, and nothing written,
together with `model/mcfadden-1974-car-bus-logit.yml`,
`model/koppelman-bhat-2006-bay-area-work-nested-logit.yml` and the parameter nodes of each.
The omissions file leaves out six of McFadden's Model 1 coefficients: the cost coefficient for
"unit 'per (cents per round trip)' has no engine unit", four time coefficients for "unit 'per
(min per 1-way × $/hr)' has no engine unit", and family income for "unit 'per ($/yr)' has no
engine unit". The McFadden model node's formulation has "each time multiplied by the after-tax
wage". No McFadden node states a price year. The Koppelman and Bhat node gives the
specification as "travel cost divided by income, motorized and non-motorized travel time,
out-of-vehicle time divided by distance, income, vehicles per worker, a CBD destination dummy,
work-zone employment density and mode constants", and "Its two nest parameters are held as
parameter nodes"; no other coefficient of it is a node. Both model nodes call their values
not ones to transfer, at `[inference]`. Across all six bound corpora at their pins, these six
are the only parameters the omissions files leave out for a currency in their unit.

Read again at b85c1cc3, the engine's pin, and at travel-demand's main, 1f43003, with
`git show` and nothing written. At both, model/mcfadden-1974-car-bus-logit.yml says "Which
year's prices its money terms are in is [open]", and the pinned pack carries only Model 1's
auto constant.

Read at e6b5260, the engine's pin, with `git show` and nothing written. Each of Model 26W's
density nodes now says "The label is not the variable's scale, whose median is 24 and maximum
1,068 in the estimation data. [inference]" and "Per acre or per 1,000 a square mile is not
stated. [open]", and keeps unit: "per (employees / square mile)". The motorized time node says
"The time is in-vehicle plus out-of-vehicle; the out-of-vehicle-by-distance term is added to
it. [verified]"
