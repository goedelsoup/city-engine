---
name: city-engine gameplay defaults
description: Values the engine runs on because no corpus supplies one, each labelled as not a corpus claim.
type: document
location:
  - kind: file
    value: gameplay-defaults.toml
---

Read at commit c17823f. It holds two entries, micro-idm-parameter-set and meso-model, both
standing in for gaps in traffic-design. The loader (crates/pack/src/defaults.rs) refuses an
entry without `not_a_corpus_claim = true`, a stated gap and a rationale.
