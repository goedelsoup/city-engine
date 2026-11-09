---
name: city-engine noise health probe
description: An example that gives what the viewer's noise health readout gives, the road noise the starter city's dwellings hear and the risk of ischaemic heart disease it gives them, as founded, under each speed limit, with only the streets beside homes signed 30 km/h and after rounds of development.
type: report
location:
  - kind: file
    value: crates/game/examples/noise-health-probe.rs
---

Run with `cargo run --release -p game --example noise-health-probe`, read at commit dee0ba9a,
the game at c3bfb813. For each case it calls Game::noise_health, which takes each block's level
at its most exposed façade for all its dwellings and weights the effect's relative risk over
them. The limits are signed on every street by Game::load_under, the streets beside homes by
Game::set_street_limit, and the five rounds of development are DevelopmentDefaults::develop with
no trips split by mode and no heavy trips. Its output:



No case brings a dwelling under the threshold. Signing only the streets beside homes 30 km/h
leaves the dwellings a risk of 1.05023, below the 1.05051 of every street at 30 km/h, while the
loudest block, which has no dwellings, rises from 67.31 to 67.83 dB.
