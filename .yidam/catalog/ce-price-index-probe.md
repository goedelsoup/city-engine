---
name: city-engine price index probe
description: An example that prints the three price index series civic-infrastructure's pack exports as printed, each one's value for the ledger's price years with a quarterly series' year read as the mean of its printed quarters, the factors each carries a dollar into 2022 and 2025 against CPI-U's, the ring's charge carried by each, and the budget's lines carried by CPI-U and by the NHCCI.
type: report
location:
  - kind: file
    value: crates/game/examples/price-index-probe.rs
---

Run with `cargo run --release -p game --example price-index-probe`, read at commit 090aae9e.
It loads the quarterly read rule through game::index_year_rule, which
binding::game_quarterly_index_year reads from gameplay default quarterly-index-year, and
civic-infrastructure's pack, and prints each price index series with its label, node, period,
first and last key, count of values, base or its want and tier. It then reads each series for
each price year the budget's lines use (game::by_price_year) with 2021 and 2022 added, through
game::index_year, which gives an annual-average series' printed value and a quarterly series'
mean of the quarters it prints for the year with how many it rests on, labelling a year of fewer
than four quarters a part of the year; prints the factor each series carries a dollar of each
year into 2022 and into 2025 through game::carry_by, each against CPI-U's where both print the
years; builds StarterCity::ring on an open ledger by Game::build with no works time, runs the
works open with Game::run_works, and carries each ledger entry into 2022 and 2025 by every
series that prints both years; and carries the budget's spends and takes by price year into
2025 by CPI-U, the game's carrier, and by the NHCCI where it prints the year. Its output:

    civic-infrastructure's pack exports 3 price index series, each as printed; a quarterly series' year is read as the mean of the quarters it prints (quarterly-index-year = Mean), the game's step, not the corpus's
      CPI-U: BLS CPI-U, U.S. City Average, All Items, Annual Average (price-index/bls-cpi-u-us-city-average-annual-average.yml), AnnualAverage, 1990 to 2025, 36 values, base 1982-84=100, Verified
      ENR's CCI: ENR Construction Cost Index, 20-City, Annual Average (price-index/enr-construction-cost-index-20-city-annual-average.yml), AnnualAverage, 1990 to 2022, 33 values, no base printed, Verified
      NHCCI: FHWA National Highway Construction Cost Index (NHCCI), Quarterly (price-index/fhwa-national-highway-construction-cost-index-quarterly.yml), Quarterly, 2003-Q1 to 2025-Q2, 90 values, no base printed, Verified
    the game carries its ledger by CPI-U into 2025 dollars (ledger-price-index)
    each series' value for the price years the ledger uses
      1990: CPI-U 130.7000; ENR's CCI 4732.0000; NHCCI not printed
      2002: CPI-U 179.9000; ENR's CCI 6538.0000; NHCCI not printed
      2021: CPI-U 270.9700; ENR's CCI 12133.0000; NHCCI 2.0593
      2022: CPI-U 292.6550; ENR's CCI 13006.8400; NHCCI 2.6014
      2023: CPI-U 304.7020; ENR's CCI not printed; NHCCI 3.0142
      2024: CPI-U 313.6890; ENR's CCI not printed; NHCCI 3.2369
      2025: CPI-U 321.9430; ENR's CCI not printed; NHCCI 3.1850 (2025 from 2 quarters, a part of the year)
    factors into 2022 dollars from each price year, each series against CPI-U's
      1990: CPI-U 2.2391; ENR's CCI 2.7487 (+22.8%); NHCCI not printed
      2002: CPI-U 1.6268; ENR's CCI 1.9894 (+22.3%); NHCCI not printed
      2021: CPI-U 1.0800; ENR's CCI 1.0720 (-0.7%); NHCCI 1.2633 (+17.0%)
      2022: CPI-U 1.0000; ENR's CCI 1.0000 (+0.0%); NHCCI 1.0000 (+0.0%)
      2023: CPI-U 0.9605; ENR's CCI not printed; NHCCI 0.8630 (-10.1%)
      2024: CPI-U 0.9329; ENR's CCI not printed; NHCCI 0.8037 (-13.9%)
      2025: CPI-U 0.9090; ENR's CCI not printed; NHCCI 0.8168 (-10.2%) (2025 from 2 quarters, a part of the year)
    factors into 2025 dollars from each price year, each series against CPI-U's
      1990: CPI-U 2.4632; ENR's CCI not printed; NHCCI not printed
      2002: CPI-U 1.7896; ENR's CCI not printed; NHCCI not printed
      2021: CPI-U 1.1881; ENR's CCI not printed; NHCCI 1.5467 (+30.2%) (2025 from 2 quarters, a part of the year)
      2022: CPI-U 1.1001; ENR's CCI not printed; NHCCI 1.2244 (+11.3%) (2025 from 2 quarters, a part of the year)
      2023: CPI-U 1.0566; ENR's CCI not printed; NHCCI 1.0567 (+0.0%) (2025 from 2 quarters, a part of the year)
      2024: CPI-U 1.0263; ENR's CCI not printed; NHCCI 0.9840 (-4.1%) (2025 from 2 quarters, a part of the year)
      2025: CPI-U 1.0000; ENR's CCI not printed; NHCCI 1.0000 (+0.0%) (2025 from 2 quarters, a part of the year)
    the ring's charge, building streets: -11928.8 thousand 2021 dollars
      in 2022 dollars: CPI-U -12883.4; ENR's CCI -12787.9 (-0.7% against CPI-U's); NHCCI -15069.1 (+17.0% against CPI-U's)
      in 2025 dollars: CPI-U -14172.7; NHCCI -18449.9 (+30.2% against CPI-U's) (2025 from 2 quarters, a part of the year)
    the budget's lines a year by price year, thousands, carried into 2025 dollars by CPI-U, the game's, and by the NHCCI where it prints the year
      1990: spends 0.0, takes 0.0; CPI-U spends 0.0, takes 0.0; NHCCI not printed
      2002: spends 260.2, takes 0.0; CPI-U spends 465.6, takes 0.0; NHCCI not printed
      2023: spends 146.5, takes 0.0; CPI-U spends 154.8, takes 0.0; NHCCI spends 154.8, takes 0.0 (2025 from 2 quarters, a part of the year)
      2024: spends 0.0, takes 2450.0; CPI-U spends 0.0, takes 2514.5; NHCCI spends 0.0, takes 2410.8 (2025 from 2 quarters, a part of the year)
      2025: spends 0.0, takes 1114.4; CPI-U spends 0.0, takes 1114.4; NHCCI spends 0.0, takes 1114.4 (2025 from 2 quarters, a part of the year)

Read against CPI-U, ENR's Construction Cost Index carries the ring's 2021 charge 0.7% lower into
2022 and the NHCCI 17.0% higher, the NHCCI's mean rising 26.3% from 2021 to 2022 where CPI-U
rises 8.0% and ENR's index 7.2%; into 2025, which the NHCCI prints as two quarters, the NHCCI
carries it 30.2% higher than the 14,172.7 thousand the game owes. Over the 2023 main costs the
two agree to the tenth, and the NHCCI's 2025 is below its 2024, so it carries the 2024 property
tax 4.1% lower. The 2002 street lines are reached by no construction series.

Re-read at 23b9022e. Every taking is in 2025 dollars, so the 2024 row is gone and no series
carries the property tax: 2025 takes 2793.2 by every series. The ring's and the mains' figures
do not move.
