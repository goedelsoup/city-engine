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


Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    step 0.1, break-even at 1.1231 times the mean
    round  dwellings  commercial m²  veh/h in the busiest hour  grew (column, row: L living, W work)
        0       1560          42500       4456 at 17:00  
        1       1572          42500       4459 at 17:00  (2, 3 L)
        2       1586          44500       4473 at 17:00  (3, 2 W) (2, 3 L W)
        3       1601          44500       4477 at 17:00  (2, 3 L)
        4       1618          44500       4480 at 17:00  (2, 3 L)
        5       1636          46702       4497 at 17:00  (3, 2 W) (2, 3 L W)
        6       1656          46702       4501 at 17:00  (2, 3 L)
        7       1678          46702       4506 at 17:00  (2, 3 L)
    7 rounds grew the city; the round after grew nothing
      block   floor before  after  price before  after  residual  commercial before  after  price before  after  residual
      (1, 1)           240    240       0.9474 1.0321   -0.0839                  0      0            -      -         -
      (2, 1)           240    240       0.9786 1.0667   -0.0520                  0      0            -      -         -
      (3, 1)           240    240       0.9335 1.0181   -0.0969                  0      0            -      -         -
      (1, 2)           240    240       0.9894 1.0840   -0.0360                  0      0            -      -         -
      (2, 2)             0      0            -      -         -              22500  22500       0.8049 0.8676   -0.2357
      (3, 2)             0      0            -      -         -              10000  12101       1.0967 1.0984   -0.0227
      (1, 3)           240    240       0.9448 1.0354   -0.0809                  0      0            -      -         -
      (2, 3)           120    238       1.2757 1.0776   -0.0420              10000  12101       1.0984 1.1008   -0.0206
      (3, 3)           240    240       0.9305 1.0214   -0.0938                  0      0            -      -         -
    no permit
    value over cost  break-even  rounds  dwellings  commercial m²  veh/h in the busiest hour  mixed block's floor price
                1.2      1.2167       3       1601          42500       4465 at 17:00    1.1794
                1.3      1.1231       7       1678          46702       4506 at 17:00    1.0776
                1.4      1.0429       9       1879          51788       4578 at 17:00    0.9869
                1.5      0.9734       9       2041          54718       4629 at 17:00    0.9492
    a permit of the most a block holds
    value over cost  break-even  rounds  dwellings  commercial m²  veh/h in the busiest hour  mixed block's floor price
                1.2      1.2167       3       1601          42500       4465 at 17:00    1.1794
                1.3      1.1231       7       1678          46702       4506 at 17:00    1.0776
                1.4      1.0429       8       1680          51788       4535 at 17:00    1.1170
                1.5      0.9734       8       1680          54718       4552 at 17:00    1.1303

7 rounds grow the city to 1678 dwellings and 46702 m² of commercial floor, against 6 to 1656,
the mixed block to 238 dwellings against 216; offices grow at rounds 2 and 5 rather than 3 and
6. At a mean of 1.2 three rounds grow rather than two, at 1.3 seven, and at 1.4 the city reaches
1879 dwellings against 1903.
