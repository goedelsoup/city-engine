---
name: city-engine near-trips probe
description: An example that makes a map's block-to-block trips near by ARSW's commuting decay, as founded and after rounds of development founded on that map, giving the block times, the busiest hour's block-to-block share of trips and their mean time, and the trips walked, walking's share, the minutes a week walked and cycled, HEAT's risk off and the vehicle-km a day, on the starter city and the larger city.
type: report
location:
  - kind: file
    value: crates/game/examples/near-trips-probe.rs
---

Run with `cargo run --release -p game --example near-trips-probe -- [rounds] [map]`, read at commit
75759d7d, the game at cafc1edd; the output below is its default, the starter city, and then 5
rounds on `larger-city.toml`. Trips are made near with Game::set_near under NearDefaults, ARSW's nu
from urban-land-markets' pack and the block times as BlockTimes gives them. The development cases
run the rounds of DevelopmentDefaults::develop founded on the map by
DevelopmentDefaults::founded_on, each set by Game::set_demand with the fleet, and name how many
blocks grew over them. Trips walked, minutes and the risk off are Game::active_health's under
HeatDefaults, and the vehicle-km a day are Game::travel's driving summed over the day. Its output:

    starter-city.toml
    HEAT set kahlmeier-2017; 10 commutes a week; ARSW nu 0.001645 a second
    9 blocks, 0 s to 77 s apart, 36.8 s on average
    hour 17, not near: 0.0171 of 1.2233 vehicles a second run block to block, 1.4%, 38.51 s apart on average
    hour 17, near: 0.0171 of 1.2233 vehicles a second run block to block, 1.4%, 38.29 s apart on average
    case                       person trips  trips walked  walked  min walked  min cycled  walking   cycling   vehicle-km
                                      a day         a day   share      a week      a week  risk off  risk off       a day
    as founded                        48274          4511  0.0935       29.96        5.92   0.01962   0.00592      157142
    trips near                        48274          4512  0.0935       29.96        5.92   0.01962   0.00592      157141
    5 rounds, 6 grew                  48571          4595  0.0946       30.02        5.90   0.01966   0.00590      157178
    5 rounds, 6 grew, near            48571          4595  0.0946       30.02        5.90   0.01966   0.00590      157178

    larger-city.toml
    HEAT set kahlmeier-2017; 10 commutes a week; ARSW nu 0.001645 a second
    49 blocks, 0 s to 262 s apart, 98.2 s on average
    hour 17, not near: 0.5040 of 0.9686 vehicles a second run block to block, 52.0%, 89.23 s apart on average
    hour 17, near: 0.5040 of 0.9686 vehicles a second run block to block, 52.0%, 86.14 s apart on average
    case                       person trips  trips walked  walked  min walked  min cycled  walking   cycling   vehicle-km
                                      a day         a day   share      a week      a week  risk off  risk off       a day
    as founded                        39366          9757  0.2478       30.63        3.67   0.02006   0.00367       54240
    trips near                        39366          9828  0.2496       30.46        3.65   0.01994   0.00365       54029
    5 rounds, 36 grew                 40939         10356  0.2530       30.41        3.60   0.01991   0.00360       54745
    5 rounds, 36 grew, near           40939         10429  0.2547       30.23        3.59   0.01979   0.00359       54530


Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    starter-city.toml
    HEAT set kahlmeier-2017; 10 commutes a week; ARSW nu 0.001645 a second
    9 blocks, 0 s to 77 s apart, 36.8 s on average
    hour 17, not near: 0.0201 of 1.2378 vehicles a second run block to block, 1.6%, 37.84 s apart on average
    hour 17, near: 0.0201 of 1.2378 vehicles a second run block to block, 1.6%, 37.63 s apart on average
    case                       person trips  trips walked  walked  min walked  min cycled  walking   cycling   vehicle-km
                                      a day         a day   share      a week      a week  risk off  risk off       a day
    as founded                        48270          4512  0.0935       29.96        5.92   0.01961   0.00592      157146
    trips near                        48270          4513  0.0935       29.96        5.92   0.01961   0.00592      157145
    5 rounds, 7 grew                  48698          4633  0.0951       30.04        5.90   0.01967   0.00590      157200
    5 rounds, 7 grew, near            48698          4633  0.0951       30.04        5.90   0.01967   0.00590      157200

Its grown case reads 5 rounds, 7 grew, against 6, with 48698 person trips a day against
48566, and near trips still change nothing there.
