---
name: city-engine ledger probe
description: An example that opens the city's ledger on the starter city as founded, with a cross of streets built through a home block or the mixed block, and with the ring round the grid, and gives what each build is charged, each budget line a year before and after a round of development, and each price year's balance after one and after ten budget years.
type: report
location:
  - kind: file
    value: crates/game/examples/ledger-probe.rs
---

Run with `cargo run --release -p game --example ledger-probe`, read at commit 5f8d2744, the game
at 98f6bd36. Each case loads the game, sets its demand as founded with the fleet, and opens a
Ledger on Game::budget's lines with spending averaged over 100 years. Each cross is the four
segments of the lattice from the block's sides to its middle and the ring is StarterCity::ring,
each built by Game::build with no works time and opened at once. The round is one call of
DevelopmentDefaults::develop taken on by Game::set_demand, after which the ledger books the
lines as they then stand. Each balance is a clone of the ledger booked one budget year and ten
on from there, at the game's budget years a game day. Its output:

    1 budget years a game day; spending averaged over 100 years; thousands of dollars
    as founded: 80 links; nothing charged
      street improvements  2002 dollars a year: open    183.4, after a round of development    183.4
      water main renewal   2023 dollars a year: open    146.5, after a round of development    146.5
      water charges        2025 dollars a year: open    757.7, after a round of development    763.6
      property tax         2024 dollars a year: open   2450.0, after a round of development   2492.4
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -183.4, 2023 -146.5, 2024 +2492.4, 2025 +763.6
      balance after 10 budget years: 1990 +0.0, 2002 -1833.8, 2023 -1465.2, 2024 +24924.1, 2025 +7635.6
    cross on home block (1, 1): 96 links; building streets -526.7 in 2002 dollars
      street improvements  2002 dollars a year: open    184.8, after a round of development    185.7
      water main renewal   2023 dollars a year: open    152.0, after a round of development    152.0
      water charges        2025 dollars a year: open    720.2, after a round of development    734.4
      property tax         2024 dollars a year: open   2450.1, after a round of development   2492.4
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -712.4, 2023 -152.0, 2024 +2492.4, 2025 +734.4
      balance after 10 budget years: 1990 +0.0, 2002 -2383.4, 2023 -1520.3, 2024 +24924.2, 2025 +7344.2
    cross on mixed block (2, 3): 96 links; building streets -526.7 in 2002 dollars
      street improvements  2002 dollars a year: open    205.5, after a round of development    205.6
      water main renewal   2023 dollars a year: open    156.9, after a round of development    156.9
      water charges        2025 dollars a year: open    739.0, after a round of development    744.1
      property tax         2024 dollars a year: open   2413.1, after a round of development   2476.6
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -732.3, 2023 -156.9, 2024 +2476.6, 2025 +744.1
      balance after 10 budget years: 1990 +0.0, 2002 -2582.9, 2023 -1568.6, 2024 +24766.4, 2025 +7441.3
    ring: 152 links; building streets -4916.1 in 2002 dollars
      street improvements  2002 dollars a year: open    120.6, after a round of development    120.6
      water main renewal   2023 dollars a year: open    201.6, after a round of development    201.6
      water charges        2025 dollars a year: open    757.7, after a round of development    763.6
      property tax         2024 dollars a year: open   2450.4, after a round of development   2492.7
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -5036.7, 2023 -201.6, 2024 +2492.7, 2025 +763.6
      balance after 10 budget years: 1990 +0.0, 2002 -6121.9, 2023 -2016.4, 2024 +24927.4, 2025 +7635.6

Read again at 6864e01c, with pavements designed for 15 years. The ring lowers the street line from
260.3 to 174.7 thousand 2002 dollars a year; a cross through the mixed block still lowers the
property tax from 2450.0 to 2413.1 thousand 2024 dollars.

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    1 budget years a game day; spending averaged over 100 years; thousands of dollars
    as founded: 80 links; nothing charged
      street improvements  2002 dollars a year: open    260.3, after a round of development    258.5
      water main renewal   2023 dollars a year: open    146.5, after a round of development    146.5
      water charges        2025 dollars a year: open    757.7, after a round of development    763.6
      property tax         2024 dollars a year: open   2450.0, after a round of development   2492.4
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -258.5, 2023 -146.5, 2024 +2492.4, 2025 +763.6
      balance after 10 budget years: 1990 +0.0, 2002 -2584.8, 2023 -1465.2, 2024 +24924.1, 2025 +7635.6
    cross on home block (1, 1): 96 links; building streets -526.7 in 2002 dollars
      street improvements  2002 dollars a year: open    265.6, after a round of development    264.8
      water main renewal   2023 dollars a year: open    152.0, after a round of development    152.0
      water charges        2025 dollars a year: open    720.2, after a round of development    734.4
      property tax         2024 dollars a year: open   2450.1, after a round of development   2492.4
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -791.5, 2023 -152.0, 2024 +2492.4, 2025 +734.4
      balance after 10 budget years: 1990 +0.0, 2002 -3174.7, 2023 -1520.3, 2024 +24924.4, 2025 +7344.2
    cross on mixed block (2, 3): 96 links; building streets -526.7 in 2002 dollars
      street improvements  2002 dollars a year: open    287.3, after a round of development    285.3
      water main renewal   2023 dollars a year: open    156.9, after a round of development    156.9
      water charges        2025 dollars a year: open    739.0, after a round of development    744.1
      property tax         2024 dollars a year: open   2410.7, after a round of development   2476.6
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -812.0, 2023 -156.9, 2024 +2476.6, 2025 +744.1
      balance after 10 budget years: 1990 +0.0, 2002 -3379.8, 2023 -1568.6, 2024 +24765.5, 2025 +7441.3
    ring: 152 links; building streets -4916.1 in 2002 dollars
      street improvements  2002 dollars a year: open    174.7, after a round of development    170.3
      water main renewal   2023 dollars a year: open    201.6, after a round of development    201.6
      water charges        2025 dollars a year: open    757.7, after a round of development    763.6
      property tax         2024 dollars a year: open   2450.6, after a round of development   2493.0
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -5086.4, 2023 -201.6, 2024 +2493.0, 2025 +763.6
      balance after 10 budget years: 1990 +0.0, 2002 -6618.9, 2023 -2016.4, 2024 +24929.7, 2025 +7635.6

The figures that move are those the quantitative city's prices or the development they drive
reach.

Run at ffeec9a4, where a built street is charged at FDOT U01 new construction in 2021 dollars, it
printed:

    1 budget years a game day; spending averaged over 100 years; thousands of dollars
    as founded: 80 links; nothing charged
      street improvements  2002 dollars a year: open    262.9, after a round of development    262.2
      water main renewal   2023 dollars a year: open    146.5, after a round of development    146.5
      water charges        2025 dollars a year: open    757.7, after a round of development    763.6
      property tax         2024 dollars a year: open   2450.0, after a round of development   2518.5
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -262.2, 2021 +0.0, 2023 -146.5, 2024 +2518.5, 2025 +763.6
      balance after 10 budget years: 1990 +0.0, 2002 -2621.5, 2021 +0.0, 2023 -1465.2, 2024 +25184.6, 2025 +7635.6
    cross on home block (1, 1): 96 links; building streets -1278.1 in 2021 dollars
      street improvements  2002 dollars a year: open    269.8, after a round of development    267.6
      water main renewal   2023 dollars a year: open    152.0, after a round of development    152.0
      water charges        2025 dollars a year: open    720.2, after a round of development    734.4
      property tax         2024 dollars a year: open   2450.1, after a round of development   2518.5
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -267.6, 2021 -1278.1, 2023 -152.0, 2024 +2518.5, 2025 +734.4
      balance after 10 budget years: 1990 +0.0, 2002 -2676.3, 2021 -1278.1, 2023 -1520.3, 2024 +25184.8, 2025 +7344.2
    cross on mixed block (2, 3): 96 links; building streets -1278.1 in 2021 dollars
      street improvements  2002 dollars a year: open    266.6, after a round of development    265.5
      water main renewal   2023 dollars a year: open    156.9, after a round of development    156.9
      water charges        2025 dollars a year: open    739.0, after a round of development    744.1
      property tax         2024 dollars a year: open   2410.7, after a round of development   2476.6
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -265.5, 2021 -1278.1, 2023 -156.9, 2024 +2476.6, 2025 +744.1
      balance after 10 budget years: 1990 +0.0, 2002 -2655.1, 2021 -1278.1, 2023 -1568.6, 2024 +24765.5, 2025 +7441.3
    ring: 152 links; building streets -11928.8 in 2021 dollars
      street improvements  2002 dollars a year: open    182.8, after a round of development    179.5
      water main renewal   2023 dollars a year: open    201.6, after a round of development    201.6
      water charges        2025 dollars a year: open    757.7, after a round of development    763.6
      property tax         2024 dollars a year: open   2450.6, after a round of development   2519.0
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -179.5, 2021 -11928.8, 2023 -201.6, 2024 +2519.0, 2025 +763.6
      balance after 10 budget years: 1990 +0.0, 2002 -1795.1, 2021 -11928.8, 2023 -2016.4, 2024 +25190.4, 2025 +7635.6

Each build is booked to a 2021 account; a cross costs 1278.1 and the ring 11928.8 there, and the
2002 account keeps only street improvements.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    1 budget years a game day; spending averaged over 100 years; thousands of dollars
    as founded: 80 links; nothing charged
      street improvements  2002 dollars a year: open    262.9, after a round of development    259.9
      water main renewal   2023 dollars a year: open    146.5, after a round of development    146.5
      water charges        2025 dollars a year: open    757.7, after a round of development    758.2
      property tax         2024 dollars a year: open   2450.0, after a round of development   2470.6
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -259.9, 2021 +0.0, 2023 -146.5, 2024 +2470.6, 2025 +758.2
      balance after 10 budget years: 1990 +0.0, 2002 -2598.6, 2021 +0.0, 2023 -1465.2, 2024 +24706.1, 2025 +7582.2
    cross on home block (1, 1): 96 links; building streets -1278.1 in 2021 dollars
      street improvements  2002 dollars a year: open    269.8, after a round of development    269.8
      water main renewal   2023 dollars a year: open    152.0, after a round of development    152.0
      water charges        2025 dollars a year: open    720.2, after a round of development    721.3
      property tax         2024 dollars a year: open   2450.1, after a round of development   2470.6
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -269.8, 2021 -1278.1, 2023 -152.0, 2024 +2470.6, 2025 +721.3
      balance after 10 budget years: 1990 +0.0, 2002 -2697.7, 2021 -1278.1, 2023 -1520.3, 2024 +24706.4, 2025 +7213.0
    cross on mixed block (2, 3): 96 links; building streets -1278.1 in 2021 dollars
      street improvements  2002 dollars a year: open    266.6, after a round of development    267.0
      water main renewal   2023 dollars a year: open    156.9, after a round of development    156.9
      water charges        2025 dollars a year: open    739.0, after a round of development    740.2
      property tax         2024 dollars a year: open   2410.7, after a round of development   2431.7
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -267.0, 2021 -1278.1, 2023 -156.9, 2024 +2431.7, 2025 +740.2
      balance after 10 budget years: 1990 +0.0, 2002 -2670.4, 2021 -1278.1, 2023 -1568.6, 2024 +24317.4, 2025 +7402.5
    ring: 152 links; building streets -11928.8 in 2021 dollars
      street improvements  2002 dollars a year: open    182.8, after a round of development    181.2
      water main renewal   2023 dollars a year: open    201.6, after a round of development    201.6
      water charges        2025 dollars a year: open    757.7, after a round of development    758.2
      property tax         2024 dollars a year: open   2450.6, after a round of development   2471.2
      cordon charge        1990 dollars a year: open      0.0, after a round of development      0.0
      balance after 1 budget year: 1990 +0.0, 2002 -181.2, 2021 -11928.8, 2023 -201.6, 2024 +2471.2, 2025 +758.2
      balance after 10 budget years: 1990 +0.0, 2002 -1811.9, 2021 -11928.8, 2023 -2016.4, 2024 +24711.7, 2025 +7582.2

The figures that move are those the development round's pace, the regional growth or the
own-block time reach.

Run at 4ca6ced0 against main 52620e39, street improvements read 267.5 dollars a year where 267.0
and 183.5 then 180.1 where 183.6 then 181.2, the balances following; nothing else moved. The
vehicle-km they follow shifted with the walkway on built streets, as the cut-block probe's note
records.

Read again at 791a1fe9, with the tax on floor for work a sixth line. As founded:

    1 budget years a game day; spending averaged over 100 years; thousands of dollars
    as founded: 80 links; nothing charged
      street improvements   2002 dollars a year: open    260.2, after a round of development    260.3
      water main renewal    2023 dollars a year: open    146.5, after a round of development    146.5
      water charges         2025 dollars a year: open    757.7, after a round of development    758.2
      property tax          2024 dollars a year: open   2450.0, after a round of development   2470.6
      cordon charge         1990 dollars a year: open      0.0, after a round of development      0.0
      tax on floor for work 2025 dollars a year: open    356.7, after a round of development    359.7
      balance after 1 budget year: 1990 +0.0, 2002 -260.3, 2021 +0.0, 2023 -146.5, 2024 +2470.6, 2025 +1117.9
      balance after 10 budget years: 1990 +0.0, 2002 -2603.2, 2021 +0.0, 2023 -1465.2, 2024 +24706.1, 2025 +11179.2

The new line opens at 356.7 on every map but the cross through the mixed block, where the strip
the cross takes lowers it to 351.0 as it lowers the dwellings' tax, and the ring's at 356.8; a
round of development raises it to 359.7, the workers from outside raising every block's price.
The 2025 balances carry it with the water charges.

Re-read at 23b9022e. The property tax is booked in 2025 dollars, 1678.7 as founded and
1692.8 after a round of development, 1651.8 with the cross through the mixed block and 1679.1
with the ring; the balances have no 2024 account, and 2025 takes +2810.7 after a budget year as
founded. The other lines do not move.
