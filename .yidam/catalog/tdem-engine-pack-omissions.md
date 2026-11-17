---
name: travel-demand's engine-pack omissions
description: What travel-demand's engine-pack capability left out of its pack, and why, read in the sibling corpus at the engine's pin.
type: dataset
location:
  - kind: file
    value: ../travel-demand/.yidam/computed/engine-pack-omissions.yml
---

Read at city-engine 19fac922, in travel-demand at the engine's pin 3f879794af9d2b57, and not
written. Its input commit is e9149f05. It exports 2 models, 3 parameter sets, 33 parameters and 7
effects, and no scenario or fixture; the models are Koppelman and Bhat's 2006 Bay Area work
nested logit, with the sets table-9-3-model-26w and mtc-1990-estimation-sample, and McFadden's
1974 car–bus logit, with table-2-model-1. It omits four models, activity-based, mixed logit,
multinomial logit and nested logit, each because "no parameter node is parameter-of it". It
omits eleven parameters. Model 26W's five employment density coefficients, for bike, shared ride
2, shared ride 3+, transit and walk, each because "its node holds the unit open: the variable's
median is 24 and maximum 1,068, so not employees per square mile, and per acre or per 1,000 a
square mile is not stated [open]". Six of McFadden's coefficients for a unit: the bus first wait,
transfer wait, walk time and on-vehicle time, each times the wage, for "unit 'per (min per 1-way
× $/hr)' has no engine unit"; the car–bus cost for "unit 'per (cents per round trip)' has no
engine unit"; and family income for "unit 'per ($/yr)' has no engine unit". It withholds three
of the 1990 sample's values from the mtc-1990-estimation-sample set, as the capability read the
schema at its input commit: median household income 55.0, "thousands of 1990 dollars; the schema
has no 1000 USD1990, and its `thousands` is a count with no price year"; vehicles a worker 1.00,
"the schema has no veh/worker"; and drive alone's cost, "1990 cents a mile; the schema has no
money over a distance". The capability's `UNITS` table at the pin, in
`.yidam/capabilities/engine-pack.py`, maps the schema's units to themselves and Model 26W's
units as its nodes spell them, and holds none of McFadden's three. Every unit the six are left
out for carries dollars, so they wait on a currency unit the engine does not list, not on a
mapping.
