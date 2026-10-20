---
name: city-engine gameplay defaults
description: Values the engine runs on because no corpus supplies one, each labelled as not a corpus claim.
type: document
location:
  - kind: file
    value: gameplay-defaults.toml
---

Read at commit c3b13c3. It holds five entries, micro-idm-parameter-set,
micro-stop-decision-set, micro-lane-change-rules, micro-lane-change-politeness and meso-model,
all standing in for gaps in traffic-design.
Each names its gap kind: open, absent, or selection among exported candidates. The loader (crates/pack/src/defaults.rs) refuses an
entry without `not_a_corpus_claim = true`, a stated gap and a rationale.
The four micro entries' used_by fields say the game loop reads them through
game::MicroDefaults::load and drives the starter city with them; meso-model's says nothing
reads it yet.
