---
name: city-engine sim-core crate
description: The simulation core's crate root, whose module comment names each model module and the fidelity tier it serves.
type: document
location:
  - kind: file
    value: crates/sim-core/src/lib.rs
---

Read at commit 814d79c. The crate is "deterministic, fixed-step and headless", holds model
implementations over plain SI parameters, "knows nothing of corpora, packs or rendering", and
declares eight modules: handover, health, idm, micro, network, pedestrian, rng and trips. Its
comment says "`idm` and `micro` serve micro, on the lane graph in `network`". Its Cargo.toml lists no
dependencies. Corpus nodes citing it name the module file they read beside it.
