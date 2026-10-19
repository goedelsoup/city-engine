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
