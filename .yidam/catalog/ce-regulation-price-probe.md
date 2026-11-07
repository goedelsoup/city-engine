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
