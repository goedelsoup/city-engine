---
name: city-engine development budget probe
description: An example that runs rounds of development on the starter city, its streets designed for the city as founded, and prints the weekday ESALs, the links carrying more than their pavement was designed for, the most any link's ESALs rose and fell, the links first resurfaced sooner and later than as founded, and each line of the city's budget in its own price year's dollars.
type: report
location:
  - kind: file
    value: crates/game/examples/development-budget-probe.rs
---

Run with `cargo run --release -p game --example development-budget-probe`, read at commit
3a1c8993, spending averaged over 100 years. Its output:

    budget lines, thousands of dollars a year, spending averaged over 100 years:
      street improvements  2002 dollars
      water main renewal   2023 dollars
      water charges        2025 dollars
      property tax         2024 dollars
      cordon charge        1990 dollars
    round  dwellings  weekday ESALs  over design  most up  most down  sooner  later street improvements  water main renewal       water charges        property tax       cordon charge
        0       1560        18641.9            0     0.0%       0.0%       0      0               183.4               146.5               757.7              2450.0                 0.0
        1       1572        18640.2           23    26.3%     -22.9%      17     21               186.6               146.5               763.6              2468.9                 0.0
        2       1586        18638.3           21    10.9%      -9.1%      13     22               185.2               146.5               770.4              2490.9                 0.0
        3       1601        18636.3           22    43.1%     -23.1%      16     20               186.1               146.5               777.6              2514.4                 0.0
        4       1618        18634.0           24    17.6%     -13.3%      11     19               185.7               146.5               785.9              2541.1                 0.0
    round 5: new floor pays nowhere; nothing grew

Run with `-- 60`, spending averaged over 60 years, the rows are:

        0       1560        18641.9            0     0.0%       0.0%       0      0               164.3               118.7               757.7              2450.0                 0.0
        1       1572        18640.2           23    26.3%     -22.9%      17     21               170.4               118.7               763.6              2468.9                 0.0
        2       1586        18638.3           21    10.9%      -9.1%      13     22               167.4               118.7               770.4              2490.9                 0.0
        3       1601        18636.3           22    43.1%     -23.1%      16     20               169.7               118.7               777.6              2514.4                 0.0
        4       1618        18634.0           24    17.6%     -13.3%      11     19               168.1               118.7               785.9              2541.1                 0.0
    round 5: new floor pays nowhere; nothing grew

Each round is game::DevelopmentDefaults::develop, as the viewer's B runs it, and the game sets the
grown demand and works its trips out again, its heavy trips at the fleet defaults. Each street's
pavement is designed for game::Game::design_esals, the weekday ESALs it carried as the city was
founded, kept when the demand is first set, and wears by game::Game::esals_a_day now; the
streets busiest by design are classed arterials. A link is over design if it carries more than
its design ESALs by more than one part in a billion; most up and most down are the largest rise
and fall of a link's ESALs over its design, in percent. Sooner and later count links whose first
improvement within the span comes before or after the year it came as founded. Each budget line
is game::Game::budget, spending averaged over the span, in its own price year's dollars.
Development grows only the mixed block at column 2, row 3. The city's weekday ESALs barely move,
but its links' do, up to 43.1% up and 23.1% down, and the extremes do not grow with the rounds;
links on both sides are resurfaced sooner and later, and the street line rises from 183.4 to
between 185.2 and 186.6 thousand 2002 dollars a year over 100 years, and from 164.3 to between
167.4 and 170.4 over 60, highest after the first round. The mains do not change, and the water
charges and property tax grow with the dwellings. Its doc comment says the output is evidence
about the engine, never about cities.

Re-run at a0b80ff1, the game at 0e42e235, its heavy trips followed on the assignment's own routes,
spending averaged over 100 years, the rows are:

        0       1560        18641.9            0     0.0%       0.0%       0      0               183.4               146.5               757.7              2450.0                 0.0
        1       1572        18640.2           25     1.5%      -0.7%       1      1               183.4               146.5               763.6              2468.9                 0.0
        2       1586        18638.3           24     1.3%      -0.7%       1      1               183.4               146.5               770.4              2490.9                 0.0
        3       1601        18636.3           20     1.6%      -1.1%       0      3               183.4               146.5               777.6              2514.4                 0.0
        4       1618        18634.0           22     2.2%      -1.0%       0      7               183.4               146.5               785.9              2541.1                 0.0
    round 5: new floor pays nowhere; nothing grew

Run with `-- 60`, the rows are:

        0       1560        18641.9            0     0.0%       0.0%       0      0               164.3               118.7               757.7              2450.0                 0.0
        1       1572        18640.2           25     1.5%      -0.7%       1      1               164.3               118.7               763.6              2468.9                 0.0
        2       1586        18638.3           24     1.3%      -0.7%       1      1               164.3               118.7               770.4              2490.9                 0.0
        3       1601        18636.3           20     1.6%      -1.1%       0      3               164.3               118.7               777.6              2514.4                 0.0
        4       1618        18634.0           22     2.2%      -1.0%       0      7               164.3               118.7               785.9              2541.1                 0.0
    round 5: new floor pays nowhere; nothing grew

With the heavy trips followed, the most any link's ESALs rose and fell over its design is at most
2.2% and 1.1%, the links resurfaced sooner number at most 1 and later at most 7, and the street
line stays at 183.4 thousand 2002 dollars a year over 100 years and 164.3 over 60, to the tenth,
in every round. The links over design number between 20 and 25.

Re-run at 53bf0d0c, the city's workers grown from outside each round by the regional growth and
each dwelling taxed at its block's price, spending averaged over 100 years, the rows are:

        0       1560        18641.9            0     0.0%       0.0%       0      0               183.4               146.5               757.7              2450.0                 0.0
        1       1572        18640.2           25     1.5%      -0.7%       1      1               183.4               146.5               763.6              2492.4                 0.0
        2       1586        18638.3           24     1.3%      -0.7%       1      1               183.4               146.5               770.4              2535.5                 0.0
        3       1601        18634.9           24     2.4%      -0.9%       1      7               183.4               146.5               777.6              2604.1                 0.0
        4       1618        18632.6           21     2.8%      -1.0%       2      9               183.8               146.5               785.9              2649.2                 0.0
        5       1636        18630.2           22     2.3%      -1.4%       0     10               183.4               146.5               794.6              2695.0                 0.0
        6       1656        18626.2           22     3.5%      -1.9%       2     12               183.8               146.5               804.4              2769.1                 0.0
    round 7: new floor pays nowhere; nothing grew

Development stops in round 7, where new floor pays nowhere. The property tax rises faster than
the dwellings, from 2450.0 to 2769.1 thousand 2024 dollars a year by round 6 against 1560 to 1656
dwellings, while the water charges grow with the dwellings. The street line is 183.4 or 183.8
thousand 2002 dollars a year, the links resurfaced sooner number at most 2 and later at most 12.

Read again at 6864e01c, with pavements designed for 15 years. The street line runs 260.3 thousand
2002 dollars a year at founding, 258.5 after the first round and 260.3 after the sixth, where
no link has moved more than 4.4% from its design.


Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    budget lines, thousands of dollars a year, spending averaged over 100 years:
      street improvements  2002 dollars
      water main renewal   2023 dollars
      water charges        2025 dollars
      property tax         2024 dollars
      cordon charge        1990 dollars
    round  dwellings  weekday ESALs  over design  most up  most down  sooner  later street improvements  water main renewal       water charges        property tax       cordon charge
        0       1560        18631.0            0     0.0%       0.0%       0      0               260.3               146.5               757.7              2450.0                 0.0
        1       1572        18629.4           25     0.8%      -0.5%       0      0               258.5               146.5               763.6              2492.4                 0.0
        2       1586        18625.9           25     1.8%      -0.9%       1      0               260.3               146.5               770.4              2562.0                 0.0
        3       1601        18623.8           21     3.0%      -1.5%       2      0               260.3               146.5               777.6              2606.3                 0.0
        4       1618        18621.6           22     2.7%      -1.1%       4      0               260.3               146.5               785.9              2651.4                 0.0
        5       1636        18617.6           25     4.5%      -2.1%       6      0               260.3               146.5               794.6              2726.2                 0.0
        6       1656        18615.0           24     4.4%      -2.2%       8      0               260.3               146.5               804.4              2773.4                 0.0
        7       1678        18612.1           24     5.3%      -2.4%       8      0               260.8               146.5               815.0              2821.3                 0.0
    round 8: new floor pays nowhere; nothing grew

Seven rounds grow the city before new floor pays nowhere, against six, the seventh to 1678
dwellings.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    budget lines, thousands of dollars a year, spending averaged over 100 years:
      street improvements  2002 dollars
      water main renewal   2023 dollars
      water charges        2025 dollars
      property tax         2024 dollars
      cordon charge        1990 dollars
    round  dwellings  weekday ESALs  over design  most up  most down  sooner  later street improvements  water main renewal       water charges        property tax       cordon charge
        0       1560        26901.7            0     0.0%       0.0%       0      0               262.9               146.5               757.7              2450.0                 0.0
        1       1561        26902.2           24     0.3%      -0.4%       0      0               259.9               146.5               758.2              2470.6                 0.0
        2       1562        26902.7           20     0.4%      -0.4%       0      0               259.4               146.5               758.7              2491.3                 0.0
        3       1563        26903.1           23     0.4%      -0.4%       1      0               259.4               146.5               759.2              2512.3                 0.0
        4       1564        26903.6           25     0.4%      -0.3%       0      0               259.4               146.5               759.7              2533.3                 0.0
        5       1565        26904.1           27     0.4%      -0.5%       0      0               259.9               146.5               760.2              2554.6                 0.0
        6       1566        26904.7           28     0.7%      -0.7%       0      0               260.3               146.5               760.6              2576.2                 0.0
        7       1567        26905.3           28     0.6%      -0.6%       0      0               259.4               146.5               761.1              2598.1                 0.0
        8       1568        26906.0           25     0.5%      -0.5%       1      0               258.5               146.5               761.6              2620.2                 0.0
        9       1569        26906.8           27     0.5%      -0.4%       1      0               258.9               146.5               762.1              2642.6                 0.0
       10       1570        26907.6           28     0.5%      -0.6%       1      0               260.3               146.5               762.6              2665.3                 0.0
       11       1571        26908.5           26     0.4%      -0.6%       1      0               259.9               146.5               763.1              2688.3                 0.0
       12       1572        26909.4           29     0.5%      -0.3%       0      0               260.8               146.5               763.6              2711.6                 0.0

Where the probe ran to the round in which nothing grew, at 10, its twelve rounds now all grow,
about one dwelling each.

Read again at 791a1fe9, with the tax on floor for work a sixth column, each column two
characters wider. Its first rows:

    round  dwellings  weekday ESALs  over design  most up  most down  sooner  later   street improvements    water main renewal         water charges          property tax         cordon charge tax on floor for work
        0       1560        26901.3            0     0.0%       0.0%       0      0                 260.2                 146.5                 757.7                2450.0                   0.0                 356.7
        1       1561        26901.8           26     0.5%      -0.4%       0      0                 260.3                 146.5                 758.2                2470.6                   0.0                 359.7
        2       1562        26902.2           22     0.4%      -0.3%       0      0                 258.9                 146.5                 758.7                2491.3                   0.0                 362.7

Over twelve rounds the new column rises from 356.7 to 394.8 thousand 2025 dollars a year on the
same floor, as the regional growth raises every block's price; the dwellings' tax rises from
2450.0 to 2711.6 as before.
