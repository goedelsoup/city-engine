---
name: city-engine regulation price probe
description: An example that runs development on the starter city to its end with no permit and under permits of 120, 140, 160 and 200 dwellings a block, and prints the mixed block's price of a dwelling's floor against the other blocks', beside the sign urban-land-markets' pack exports for land-use regulation on sale prices.
type: report
location:
  - kind: file
    value: crates/game/examples/regulation-price-probe.rs
---

Run with `cargo run --release -p game --example regulation-price-probe`, read at commit
24a0c73d. Its output:

    urban-land-markets' regulation effect on sale price: Increase, tier Inference
    the mixed block (2, 3) holds 120 dwellings at the start
    permit, dwellings  rounds  city dwellings  mixed block's dwellings  its price against the others
                  120       0            1560                      120                        1.2848
                  140       2            1580                      140                        1.2219
                  160       3            1600                      160                        1.1701
                  200       4            1618                      178                        1.1304
                 none       4            1618                      178                        1.1304

Each permit is a game::Permit on dwellings alone, a trial the level does not set, and
development runs at the gameplay defaults until no block grows, at most 100 rounds. The price is
the mixed block's price of a dwelling's floor from game::block_values over the mean of the other
blocks' with dwellings. The effect is the pack's regulation-raises-sale-price, from the node
policy-instrument/land-use-regulation.yml, its span "On the market side, such rules restrict how
much supply responds to a price rise, so more of a", its tier inference, and its note that it
holds under a rise in demand. Its doc comment says the engine's prices are only against the
city's mean, so the ratio, in which the mean cancels, is all it can show; that the pack exports
a sign and no magnitude, so nothing is fitted to it; and that the output is evidence about the
engine, never about cities.


Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    urban-land-markets' regulation effect on sale price: Increase, tier Inference
    the mixed block (2, 3) holds 120 dwellings at the start
    permit, dwellings  rounds  city dwellings  mixed block's dwellings  its price against the others
                  120       0            1560                      120                        1.3372
                  140       2            1580                      140                        1.2628
                  160       3            1600                      160                        1.2011
                  200       6            1640                      200                        1.1042
                 none       7            1678                      238                        1.0332

The mixed block's price against the others is 1.3372 at a permit of 120, 1.2011 at 160, and
1.0332 with none, when 7 rounds take it to 238 dwellings; a permit of 140 now stops at 2 rounds
rather than 3.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    urban-land-markets' regulation effect on sale price: Increase, tier Inference
    the mixed block (2, 3) holds 120 dwellings at the start
    permit, dwellings  rounds  city dwellings  mixed block's dwellings  its price against the others
                  120       0            1560                      120                        1.3263
                  140     100            1580                      140                        1.2527
                  160     100            1600                      160                        1.1915
                  200     100            1640                      200                        1.0952
                 none     100            2860                      382                        1.0527

Every permit now runs to the probe's 100 rounds, as the regional growth keeps new floor paying
where development used to stop within 9.
