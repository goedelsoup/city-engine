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

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    road-noise-raises-ihd-incidence: 0.05 more risk per 10 dB above 54 dB
    case                               dwellings  average Lden  loudest home  loudest block  above threshold  relative risk
    as founded                              1560         66.85         67.28          67.28             1560        1.06469
    every street 50 km/h                    1560         65.49         65.93          65.93             1560        1.05764
    every street 40 km/h                    1560         64.82         65.26          65.26             1560        1.05420
    every street 30 km/h                    1560         64.09         64.52          64.52             1560        1.05046
    streets beside homes 30 km/h            1560         64.03         64.52          67.80             1560        1.05016
    after 5 rounds of development           1636         66.87         67.28          67.29             1636        1.06481

The figures that move are those the quantitative city's prices or the development they drive
reach.
