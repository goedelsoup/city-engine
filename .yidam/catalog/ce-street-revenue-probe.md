---
name: city-engine street revenue probe
description: An example that prints Fort Worth's PAYGo portion of its property tax rate and its ceiling a lane-mile as read around civic-infrastructure's pack, and sets the starter city's street improvements line beside them as a share of the levy, a rate per $100, what the portion would raise and the spending a lane-mile, as founded, with the ring's works started and with the ring open.
type: report
location:
  - kind: file
    value: crates/game/examples/street-revenue-probe.rs
---

Run with `cargo run --release -p game --example street-revenue-probe`, read at commit 387c9d91.
It loads StreetRevenueDefaults, whose rates binding::game_street_revenue reads from the pack's
one ad-valorem rate and the two gameplay defaults around it, and prints the levy, the portion,
its share of the rate, its tier and node, and the ceiling. For each state it reads
Game::budget's lines with spending averaged over 100 years through StreetRevenueDefaults::read
over Game::lane_metres summed, and prints the takes and the levy, the spending and the street
line, the line's share of the levy and rate per $100 beside the portion's, what the portion
would raise on the city's base and how many times the street line that is, and the spending a
lane-mile beside the ceiling. The ring is StarterCity::ring built by Game::build with no works
time; the second state reads the budget straight after, before the works open, and the third
after frames run until Game::works is empty, when the ledger books the lines as the ring leaves
them. The last line carries the ledger's building-streets entries into 2025 dollars as the
ring's capital and gives it in years of the portion's take. Its output:

    Fort Worth's fiscal 2025 rate, dollars per $100 of assessed value: 0.6725, of which the PAYGo portion for street maintenance and other capital needs is 0.0725, 10.8% of the rate, read around civic-infrastructure's pack at Inference from revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml
      spread over the lane-miles the city maintained, the portion could put at most 10.0 thousand dollars a lane-mile a year on streets, and only if all of it went to them, the node's own inference
    the game levies the whole 0.6725 and spends on its streets what HERS-ST's costs say their resurfacing and reconstruction take; thousands of 2025 dollars carried by CPI-U
    as founded:
      the city takes 3629.0 a year, 2871.2 of it the property tax levy, and spends 620.4, 465.6 of it on street improvements
      street improvements are 16.2% of the levy, 0.1090 per $100 of the taxable base beside Fort Worth's PAYGo 0.0725; the portion would raise 309.5 a year on the city's base, 0.66 times what the streets spend
      over 20.68 lane-miles (33.3 lane-km) the streets spend 22.51 thousand a lane-mile a year beside the ceiling's 10.0, 2.25 of it
    with the ring's works started, before they open:
      the city takes 3628.9 a year, 2871.2 of it the property tax levy, and spends 531.5, 376.7 of it on street improvements
      street improvements are 13.1% of the levy, 0.0882 per $100 of the taxable base beside Fort Worth's PAYGo 0.0725; the portion would raise 309.5 a year on the city's base, 0.82 times what the streets spend
      over 16.70 lane-miles (26.9 lane-km) the streets spend 22.55 thousand a lane-mile a year beside the ceiling's 10.0, 2.26 of it
    with the ring open:
      the city takes 3629.6 a year, 2871.9 of it the property tax levy, and spends 541.4, 328.3 of it on street improvements
      street improvements are 11.4% of the levy, 0.0769 per $100 of the taxable base beside Fort Worth's PAYGo 0.0725; the portion would raise 309.6 a year on the city's base, 0.94 times what the streets spend
      over 29.53 lane-miles (47.5 lane-km) the streets spend 11.12 thousand a lane-mile a year beside the ceiling's 10.0, 1.11 of it
      building the ring charged 14172.7 carried as capital, 45.8 years of the portion's take on the city's base, and nothing of it is left after the street line, which it falls short of by 18.7 a year; the portion is for maintenance and other capital needs together, and the game puts no capital under it

Three things the output shows about the engine. A budget read right after a build with no works
time is the works' state, not the built one: each street the works meet keeps one through lane
fewer each way and the ring is not laid, so the city has 16.70 lane-miles against 20.68 as
founded and 29.53 with the ring open; the borrowing and debt service probes read their "ring
built" lines in that state. With the ring open the city has more lanes and spends less on them,
328.3 thousand against 465.6, because the ring draws load off the grid's arterials and the
pavement schedule then gives them fewer treatments over the horizon; spending a lane-mile halves,
from 22.5 to 11.1 thousand. And the portion falls short of the street line alone in every state,
so nothing of it would be left for the capital the node says it also funds; the ring's capital is
45.8 years of its whole take. The figures are HERS-ST's 2002 costs carried by CPI-U over the
engine's lanes, evidence about the engine and nothing about any city.

Re-read at 9c308378. Its frame loop is now Game::run_works, and it prints the same as at 387c9d91.
The borrowing and debt service probes now read the ring open too, so the first of the three
things above is no longer true of them: it stands as a property of Game::build with no
construction time, which the game's doc on run_works now records.

Re-read at 23b9022e. The levy is 2035.4 carried as founded and 2035.9 with the ring open, so
the street line is 22.9% of it as founded, 0.1538 per $100, and 16.1%, 0.1085, with the ring
open; the PAYGo portion would raise 219.4 and 219.5 a year on the smaller base, 0.47 and 0.67 of
what the streets spend, and the ring's 14172.7 is 64.6 years of its take. The lane-mile figures,
22.51 and 11.12 thousand, do not move.
