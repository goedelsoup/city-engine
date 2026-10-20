---
name: city-engine binding crate
description: The crate that turns pack values and gameplay defaults into the SI parameters sim-core runs on.
type: document
location:
  - kind: file
    value: crates/binding/src/lib.rs
---

Read at commit 4f5a52d, where it moved unchanged from crates/conformance/src/binding.rs. Its
header says it is "the only place that knows both sides: the pack's parameter names and units,
and the SI structs sim-core runs on". It depends on pack and sim-core. Its functions include
idm, stop_decision, mobil, weidmann, smart_growth_pm and active_travel_walking, which turn a
parameter set into sim-core's inputs, and game_micro_idm, game_stop_decision and game_mobil,
which read the game's micro picks from gameplay-defaults.toml and their values from the pack.
conformance and its examples use it as a crate; game uses it too, from f343626.
