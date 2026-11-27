---
name: city-engine levy probe
description: An example that runs rounds of development of the starter city under each levy on building homes the viewer steps through, and gives where homes break even, the dwellings each round adds and where, what the levy has taken in the city's ledger and the property tax a year the city then levies.
type: report
location:
  - kind: file
    value: crates/game/examples/levy-probe.rs
---

Run with `cargo run --release -p game --example levy-probe`, read at commit baa5b305, the game
at c24a7290. For each levy of 0, 0.05, 0.1 and 0.2 of construction cost, it loads the game, opens
a Ledger on Game::budget's lines, and runs five rounds of Game::develop under the level's own
permit, with no trips split by mode and no heavy trips. The break-even is the pro forma's with
the levy, the price against the founded city's mean at which new floor for living leaves
nothing for land. The levy taken sums the ledger's "development levy" entries, and the tax is
Game::property_tax at the prices development reads after each round, both in 2024 dollars. Its
output:

    a dwelling worth 305370 2024 dollars at the mean (finding/tad-2025-fort-worth-single-family-value.yml) costs 234900 to build; thousands of 2024 dollars
    levy 0%: 0.0 a dwelling; homes break even at 1.1231 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +12 dwellings on (2, 3); levy taken so far 0.0; tax 2492.4 a year
      round 2: +14 dwellings on (2, 3); levy taken so far 0.0; tax 2535.5 a year
      round 3: +15 dwellings on (2, 3); levy taken so far 0.0; tax 2604.1 a year
      round 4: +17 dwellings on (2, 3); levy taken so far 0.0; tax 2649.2 a year
      round 5: +18 dwellings on (2, 3); levy taken so far 0.0; tax 2695.0 a year
    levy 5%: 11.7 a dwelling; homes break even at 1.1741 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +12 dwellings on (2, 3); levy taken so far 140.9; tax 2492.4 a year
      round 2: +14 dwellings on (2, 3); levy taken so far 305.4; tax 2535.5 a year
      round 3: +15 dwellings on (2, 3); levy taken so far 481.5; tax 2604.1 a year
      round 4: +17 dwellings on (2, 3); levy taken so far 681.2; tax 2649.2 a year
      round 5: +0 dwellings on no block; levy taken so far 681.2; tax 2695.0 a year
    levy 10%: 23.5 a dwelling; homes break even at 1.2252 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +12 dwellings on (2, 3); levy taken so far 281.9; tax 2492.4 a year
      round 2: +14 dwellings on (2, 3); levy taken so far 610.7; tax 2535.5 a year
      round 3: +0 dwellings on no block; levy taken so far 610.7; tax 2604.1 a year
      round 4: +15 dwellings on (2, 3); levy taken so far 963.1; tax 2649.2 a year
      round 5: +0 dwellings on no block; levy taken so far 963.1; tax 2695.0 a year
    levy 20%: 47.0 a dwelling; homes break even at 1.3273 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +0 dwellings on no block; levy taken so far 0.0; tax 2492.4 a year
      round 2: +0 dwellings on no block; levy taken so far 0.0; tax 2535.5 a year
      round 3: +0 dwellings on no block; levy taken so far 0.0; tax 2604.2 a year
      round 4: +12 dwellings on (2, 3); levy taken so far 563.8; tax 2649.2 a year
      round 5: +0 dwellings on no block; levy taken so far 563.8; tax 2695.0 a year

Under every levy the city's workers grow by the same regional growth each round, so the tax a
year after each round is the same within 0.1 thousand whatever dwellings the levy let be built:
2695.0 thousand after five rounds, with 76 dwellings added under no levy and 12 under 0.2.

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    a dwelling worth 305370 2024 dollars at the mean (finding/tad-2025-fort-worth-single-family-value.yml) costs 234900 to build; thousands of 2024 dollars
    levy 0%: 0.0 a dwelling; homes break even at 1.1231 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +12 dwellings on (2, 3); levy taken so far 0.0; tax 2492.4 a year
      round 2: +14 dwellings on (2, 3); levy taken so far 0.0; tax 2562.0 a year
      round 3: +15 dwellings on (2, 3); levy taken so far 0.0; tax 2606.3 a year
      round 4: +17 dwellings on (2, 3); levy taken so far 0.0; tax 2651.4 a year
      round 5: +18 dwellings on (2, 3); levy taken so far 0.0; tax 2726.2 a year
    levy 5%: 11.7 a dwelling; homes break even at 1.1741 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +12 dwellings on (2, 3); levy taken so far 140.9; tax 2492.4 a year
      round 2: +14 dwellings on (2, 3); levy taken so far 305.4; tax 2562.0 a year
      round 3: +15 dwellings on (2, 3); levy taken so far 481.5; tax 2606.3 a year
      round 4: +17 dwellings on (2, 3); levy taken so far 681.2; tax 2651.4 a year
      round 5: +18 dwellings on (2, 3); levy taken so far 892.6; tax 2726.2 a year
    levy 10%: 23.5 a dwelling; homes break even at 1.2252 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +12 dwellings on (2, 3); levy taken so far 281.9; tax 2492.4 a year
      round 2: +14 dwellings on (2, 3); levy taken so far 610.7; tax 2562.0 a year
      round 3: +15 dwellings on (2, 3); levy taken so far 963.1; tax 2606.3 a year
      round 4: +0 dwellings on no block; levy taken so far 963.1; tax 2651.4 a year
      round 5: +17 dwellings on (2, 3); levy taken so far 1362.4; tax 2726.2 a year
    levy 20%: 47.0 a dwelling; homes break even at 1.3273 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +0 dwellings on no block; levy taken so far 0.0; tax 2492.4 a year
      round 2: +0 dwellings on no block; levy taken so far 0.0; tax 2562.0 a year
      round 3: +12 dwellings on (2, 3); levy taken so far 563.8; tax 2606.3 a year
      round 4: +0 dwellings on no block; levy taken so far 563.8; tax 2651.4 a year
      round 5: +14 dwellings on (2, 3); levy taken so far 1221.5; tax 2726.2 a year

The figures that move are those the quantitative city's prices or the development they drive
reach.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    a dwelling costs 166349 2025 dollars to build (finding/census-bps-2025-fort-worth-permit-valuation.yml); the levy in thousands of 2025 dollars, the tax in thousands of 2024
    levy 0%: 0.0 a dwelling; homes break even at 1.1406 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +1 dwellings on (2, 3); levy taken so far 0.0; tax 2470.6 a year
      round 2: +1 dwellings on (2, 3); levy taken so far 0.0; tax 2491.3 a year
      round 3: +1 dwellings on (2, 3); levy taken so far 0.0; tax 2512.3 a year
      round 4: +1 dwellings on (2, 3); levy taken so far 0.0; tax 2533.3 a year
      round 5: +1 dwellings on (2, 3); levy taken so far 0.0; tax 2554.6 a year
    levy 5%: 8.3 a dwelling; homes break even at 1.1915 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +1 dwellings on (2, 3); levy taken so far 8.3; tax 2470.6 a year
      round 2: +1 dwellings on (2, 3); levy taken so far 16.6; tax 2491.3 a year
      round 3: +1 dwellings on (2, 3); levy taken so far 25.0; tax 2512.3 a year
      round 4: +1 dwellings on (2, 3); levy taken so far 33.3; tax 2533.3 a year
      round 5: +1 dwellings on (2, 3); levy taken so far 41.6; tax 2554.6 a year
    levy 10%: 16.6 a dwelling; homes break even at 1.2425 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +1 dwellings on (2, 3); levy taken so far 16.6; tax 2470.6 a year
      round 2: +1 dwellings on (2, 3); levy taken so far 33.3; tax 2491.3 a year
      round 3: +1 dwellings on (2, 3); levy taken so far 49.9; tax 2512.3 a year
      round 4: +1 dwellings on (2, 3); levy taken so far 66.5; tax 2533.3 a year
      round 5: +1 dwellings on (2, 3); levy taken so far 83.2; tax 2554.6 a year
    levy 20%: 33.3 a dwelling; homes break even at 1.3443 times the mean; 1560 dwellings, tax 2450.0 a year
      round 1: +0 dwellings on no block; levy taken so far 0.0; tax 2470.6 a year
      round 2: +0 dwellings on no block; levy taken so far 0.0; tax 2491.3 a year
      round 3: +0 dwellings on no block; levy taken so far 0.0; tax 2512.2 a year
      round 4: +0 dwellings on no block; levy taken so far 0.0; tax 2533.3 a year
      round 5: +0 dwellings on no block; levy taken so far 0.0; tax 2554.6 a year

The dwelling's cost is now Fort Worth's 2025 permit valuation for a flat (gameplay default
levy-dwelling-cost), so the levy takes less a dwelling and homes break even lower. A round grows
one dwelling on (2, 3) at levies up to 10%, and none at 20%.

Re-read at 23b9022e. The tax is 1678.7 thousand 2025 dollars as founded and 1750.4 after five
rounds under every levy, and the levy is booked to the 2025 account, now the property tax's; the
dwellings each round adds and the levy taken do not move.
