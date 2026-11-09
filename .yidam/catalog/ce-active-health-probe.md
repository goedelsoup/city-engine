---
name: city-engine active health probe
description: An example that gives what the viewer's health readout gives for walking and cycling, WHO HEAT's reduction in all-cause mortality risk for a worker making each commute at the day's mean trip, beside the road noise risk over the dwellings, as founded and under each lever a player has.
type: report
location:
  - kind: file
    value: crates/game/examples/active-health-probe.rs
---

Run with `cargo run --release -p game --example active-health-probe`, read at commit 9ec74ce3,
the game at a41c98ce. For each case it calls Game::active_health, which takes the day's
person-seconds walked and cycled over its person trips for each of the gameplay default's
commutes a week and gives HEAT's risk reduction for each apart, and Game::noise_health. The
limits are signed on every street by Game::load_under, the streets beside homes by
Game::set_street_limit, the cordon by Game::set_cordon on the office blocks, and the five rounds
of development are DevelopmentDefaults::develop with the trips split again by Game::set_demand.
Its output:



Across the cases walking's risk reduction lies between 0.01971 and 0.02011 and cycling's
between 0.00591 and 0.00601.
