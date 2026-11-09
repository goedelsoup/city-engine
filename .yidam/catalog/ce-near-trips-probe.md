---
name: city-engine near-trips probe
description: An example that makes the starter city's block-to-block trips near by ARSW's commuting decay, as founded and after rounds of development, giving the block times, the busiest hour's block-to-block share of trips and their mean time, and the trips walked, walking's share, the minutes a week walked and cycled, HEAT's risk off and the vehicle-km a day.
type: report
location:
  - kind: file
    value: crates/game/examples/near-trips-probe.rs
---

Run with `cargo run --release -p game --example near-trips-probe`, read at commit 4e2b2a86, the
game at 6efc2cfc. Trips are made near with Game::set_near under NearDefaults, ARSW's nu from
urban-land-markets' pack and the block times as BlockTimes gives them. The development cases run
five rounds of DevelopmentDefaults::develop, each set by Game::set_demand with the fleet. Trips
walked, minutes and the risk off are Game::active_health's under HeatDefaults, and the vehicle-km a
day are Game::travel's driving summed over the day. Its output:

    HEAT set kahlmeier-2017; 10 commutes a week; ARSW nu 0.001645 a second
    9 blocks, 0 s to 77 s apart, 36.8 s on average
    hour 17, not near: 0.0171 of 1.2233 vehicles a second run block to block, 1.4%, 38.51 s apart on average
    hour 17, near: 0.0171 of 1.2233 vehicles a second run block to block, 1.4%, 38.29 s apart on average
    case                       person trips  trips walked  walked  min walked  min cycled  walking   cycling   vehicle-km
                                      a day         a day   share      a week      a week  risk off  risk off       a day
    as founded                        48274          4511  0.0935       29.96        5.92   0.01962   0.00592      157142
    trips near                        48274          4512  0.0935       29.96        5.92   0.01962   0.00592      157141
    5 rounds of development           48571          4595  0.0946       30.02        5.90   0.01966   0.00590      157178
    5 rounds, trips near              48571          4595  0.0946       30.02        5.90   0.01966   0.00590      157178
