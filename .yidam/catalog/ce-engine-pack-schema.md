---
name: city-engine engine-pack schema
description: "The JSON Schema every corpus's engine pack is held to: units, distributions, parameters, source terms, models, effects, fixtures and scenarios."
type: document
location:
  - kind: file
    value: schema/engine-pack.schema.json
---

This repository's engine-pack schema, read at commit c17823f. Its `$defs` are nodePath, id,
tier, fidelity, unit, source, distribution, parameter, sourceTerm, parameterSet, model, effect,
target, tolerance, fixture, vocabularyEntry and scenario. Only `unit` and `distribution` have
been read closely for the corpus so far.
Read again at 17c6271 for `$defs/unit`, whose enum gains `1/(1000 ft^2 GFA)`,
`1/(1000 ft^2 GLA)`, `1/dwelling`, `ft^2`, `acre`, `min` and `h/d`. Its description says the two
area rates are "kept apart and each converted to a count per m² of that area, as an ITE trip
rate for the period its set names". The loader's Unit enum in crates/pack/src/units.rs gains
the same seven, and its test every_schema_unit_deserializes passes.
Read again at 49565d1 for `$defs/unit`, whose enum gains `1/min`, `1/(min/mi)`,
`1/(veh/worker)`, `1/(employees/mi^2)`, `1/(cents/1000 dollars)` and `1/(km/h)`. Its
description says the last but one is "a coefficient on a cost over an income, both in the same
year's money, so it carries no price year", and adds "A coefficient on money alone has no unit
here." The loader's Unit enum gains the same six. Its test checks that each coefficient times
its measure gives the same utility in the source's units and in SI, and
every_schema_unit_deserializes passes.
Read again at 716bb20 for `$defs/unit`, whose enum gains `1/(1000 USD1990)`. Its description
now reads "A coefficient on money alone has a unit only with its price year", and says this
unit is "converted to per 1990 dollar and never to another year's, since the engine holds no
price index; another year's dollars would be another unit." The loader's Unit enum gains it too.
