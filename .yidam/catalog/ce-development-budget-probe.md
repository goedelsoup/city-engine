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
