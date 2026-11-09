---
name: city-engine carried ledger probe
description: An example that carries the starter city's budget and ledger into 2025 dollars by CPI-U, the price index the gameplay default ledger-price-index names, for the city as founded and with the ring round the grid built, and carries the ring's 2002 charge to 2022 by CPI-U and by ENR's Construction Cost Index for comparison.
type: report
location:
  - kind: file
    value: crates/game/examples/carried-ledger-probe.rs
---

Run with `cargo run --release -p game --example carried-ledger-probe`, read at commit f700b3f3,
the game at fa6ee81a. PriceCarry reads the series the gameplay default ledger-price-index names
from civic-infrastructure's pack at 198ab99 and carries an amount of one year by the ratio of the
series' value in its last printed year, 2025, to its value in that year. The budget is
Game::budget with spending averaged over 100 years. Each case opens a Ledger on those lines; the
ring is StarterCity::ring built by Game::build with no works time and opened at once, with no
round of development. Each balance is a clone of the ledger booked one budget year and ten on,
and the first year not below zero is searched in whole budget years up to 200. The last line
carries the ring's 2002 charge to 2022 by the two series as the pack prints them. Its output:

    carried into 2025 dollars by BLS CPI-U, U.S. City Average, All Items, Annual Average (price-index/bls-cpi-u-us-city-average-annual-average.yml); thousands of dollars
      its 2025: The mean of the eleven months BLS publishes: "The Oct 2025 data values are not available due to the 2025 lapse in appropriations". A figure from twelve months would differ, by an amount the node holds open.
      1990: factor 2.4632; spends      0.0, takes      0.0 a year
      2002: factor 1.7896; spends    183.4, takes      0.0 a year
      2023: factor 1.0566; spends    146.5, takes      0.0 a year
      2024: factor 1.0263; spends      0.0, takes   2450.0 a year
      2025: factor 1.0000; spends      0.0, takes    757.7 a year
      all carried: spends    483.0, takes   3272.2, net +2789.3 a year
    as founded: nothing charged
      after 1 budget years: 1990 +0.0, 2002 -183.4, 2023 -146.5, 2024 +2450.0, 2025 +757.7; carried +2789.3
      after 10 budget years: 1990 +0.0, 2002 -1833.8, 2023 -1465.2, 2024 +24500.5, 2025 +7577.3; carried +27892.7
      carried balance first not below zero: after 0 budget years
    ring: building streets -4916.1 in 2002 dollars, -8797.7 carried
      after 1 budget years: 1990 +0.0, 2002 -5036.7, 2023 -201.6, 2024 +2450.4, 2025 +757.7; carried -5953.9
      after 10 budget years: 1990 +0.0, 2002 -6121.9, 2023 -2016.4, 2024 +24503.8, 2025 +7577.3; carried +19639.8
      carried balance first not below zero: after 4 budget years
    the ring's charge -4916.1 in 2002 dollars, in 2022 dollars: by CPI-U -7997.3, by ENR's CCI -9780.2; ENR's 22.3% more
