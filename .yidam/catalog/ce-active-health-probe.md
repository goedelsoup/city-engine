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

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    HEAT set kahlmeier-2017; 10 commutes a week
    case                           person trips  min walked  min cycled  walking   cycling   noise IHD
                                          a day      a week      a week  risk off  risk off  relative risk
    as founded                            48270       29.96        5.92   0.01961   0.00592        1.06469
    every street 50 km/h                  48270       30.10        5.96   0.01971   0.00596        1.05764
    every street 40 km/h                  48270       30.18        5.98   0.01976   0.00598        1.05420
    every street 30 km/h                  48270       30.28        6.00   0.01982   0.00600        1.05046
    streets beside homes 30 km/h          48270       29.99        5.93   0.01964   0.00593        1.05016
    cordon 4 1990 dollars                 48270       30.56        6.00   0.02001   0.00600        1.06462
    after 5 rounds of development         48701       30.05        5.90   0.01968   0.00590        1.06481

The figures that move are those the quantitative city's prices or the development they drive
reach.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    HEAT set kahlmeier-2017; 10 commutes a week
    case                           person trips  min walked  min cycled  walking   cycling   noise IHD
                                          a day      a week      a week  risk off  risk off  relative risk
    as founded                            46671       31.41        6.24   0.02057   0.00624        1.06440
    every street 50 km/h                  46671       31.56        6.28   0.02067   0.00628        1.05737
    every street 40 km/h                  46671       31.65        6.30   0.02072   0.00630        1.05393
    every street 30 km/h                  46671       31.74        6.32   0.02078   0.00632        1.05018
    streets beside homes 30 km/h          46671       31.45        6.25   0.02059   0.00625        1.04989
    cordon 4 1990 dollars                 46671       32.02        6.32   0.02097   0.00632        1.06432
    after 5 rounds of development         46683       31.41        6.24   0.02057   0.00624        1.06440

The figures that move are those the development round's pace, the regional growth or the
own-block time reach.
