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
At 6fabd52 it holds a sixth entry, meso-vehicle-flow-density, value micro-idm-equilibrium,
gap_kind absent, standing in for a gap in traffic-design: "A cell transmission model needs a
flow–density relation for vehicles. traffic-design exports none for meso: the one vehicle
model it tags meso is the BPR volume-delay function, which gives speed against volume over
capacity and says nothing of density, and it exports no capacity, jam density or wave speed for
a street." Its rationale says the two tiers "share one steady state and the cordon handover's
spawn speed, which is that equilibrium, joins them without a jump", and that "taking them from
a car-following fit at all is the engine's assumption, not a corpus finding". At db5ef7e
meso-model's used_by names sim_core::meso::MesoSim and game::meso_city, which "loads the
starter city on it, beside the game loop".
