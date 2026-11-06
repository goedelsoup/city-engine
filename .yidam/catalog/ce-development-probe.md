---
name: city-engine development probe
description: An example that runs rounds of development on the starter city until no block's new floor pays for its land, printing what grew each round and the city's floor, prices and residuals before and after, and runs it again at other values of new floor over its cost.
type: report
location:
  - kind: file
    value: crates/game/examples/development-probe.rs
---

Run with `cargo run --release -p game --example development-probe`, read at commit b9d66286.
Each round prices the starter city's blocks with game::block_values, runs the pro forma on them
and adds a tenth, rounded up, to each use on a block where new floor of its kind leaves something
for land, the step a gameplay default urban-land-markets does not hold. The streets stay as they
are. Nothing is fitted. It printed:

    step 0.1, break-even at 1.1231 times the mean
    round  dwellings  commercial m²  veh/h in the busiest hour  grew (column, row: L living, W work)
        0       1560          42500       4404 at 17:00
        1       1572          42500       4406 at 17:00  (2, 3 L)
        2       1586          42500       4409 at 17:00  (2, 3 L)
        3       1601          42500       4413 at 17:00  (2, 3 L)
        4       1618          42500       4416 at 17:00  (2, 3 L)
        5       1636          42500       4420 at 17:00  (2, 3 L)
    5 rounds grew the city; the round after grew nothing
    value over cost  break-even  rounds  dwellings  commercial m²  veh/h in the busiest hour
                1.2      1.2167       1       1572          42500       4406 at 17:00
                1.3      1.1231       5       1636          42500       4420 at 17:00
                1.4      1.0429       9       1729          50456       4476 at 17:00
                1.5      0.9734 100, still growing   15515229      450850059    6497748 at 08:00

At the defaults only the mixed block's flats grow, from 120 dwellings to 196, while their floor
price against the mean falls from 1.2180 to 1.1098 and their residual to -0.0122; the other
blocks' floor prices rise a little against the mean, the dearest of them (1, 2) to 1.0311, and
commercial floor does not grow. Where break-even is above the mean development stops, and the
higher the value over cost the further it goes. Where break-even falls below the mean it never
stops: prices are only ratios to the city's mean, so however much is built some block stays
above it.

At 7f376cec, the blocks priced at the busiest hour's drive: "4 rounds grew the city; the round
after grew nothing", the mixed block's flats growing from 120 dwellings to 178 and their price
from 1.2346 to 1.1097. At value over cost 1.4, 7 rounds to 1,678 dwellings and 54,718 m² of
commercial floor, against 9 rounds, 1,729 and 50,456 with the walk; at 1.5 it still grows after
100 rounds. Each round routes the busiest hour, and the probe takes 35 s rather than 1. Its
output is evidence about the engine, never about cities.

At 7a26d0ec the probe also runs development to its end under a permit of the most any block
holds at the start, 240 dwellings and 22500 m². It binds only where growth never stops without
it: at value over cost 1.2, 1.3 and 1.4 the rounds and floor are as with no permit, and at 1.5
"1.5      0.9734      10       1680          67500       4543 at 17:00    1.0251", against
"100, still growing" with no permit, the mixed block's floor price still above break-even.
Its output is evidence about the engine, never about cities.

Run again at 668b75af, the engine's re-pin of urban-land-markets at 20294f3, with the same
output for value over cost: with no permit
"1.3      1.1231       4       1618          42500       4416 at 17:00    1.1097" and
"1.5      0.9734 100, still growing    1717509      140747465    1370551 at 08:00    6.9156",
and with a permit "1.5      0.9734      10       1680          67500       4543 at 17:00    1.0251".
