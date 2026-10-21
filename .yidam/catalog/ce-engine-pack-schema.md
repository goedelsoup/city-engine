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
