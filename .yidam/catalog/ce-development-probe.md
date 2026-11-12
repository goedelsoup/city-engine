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

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    a round of 1 yr, elasticity 0.042 a round, workers +0.0097 a round; break-even at 1.1406 times the mean
    round  dwellings  commercial m²  veh/h in the busiest hour  grew (column, row: L living, W work)
        0       1560          42500       4456 at 17:00  
        1       1561          42500       4456 at 17:00  (2, 3 L)
        2       1562          42500       4457 at 17:00  (2, 3 L)
        3       1563          42500       4457 at 17:00  (2, 3 L)
        4       1564          42500       4457 at 17:00  (2, 3 L)
        5       1565          42504       4457 at 17:00  (3, 2 W) (2, 3 L W)
        6       1566          42514       4458 at 17:00  (3, 2 W) (2, 3 L W)
        7       1567          42531       4458 at 17:00  (3, 2 W) (2, 3 L W)
        8       1568          42555       4458 at 17:00  (3, 2 W) (2, 3 L W)
        9       1569          42585       4459 at 17:00  (3, 2 W) (2, 3 L W)
       10       1570          42622       4459 at 17:00  (3, 2 W) (2, 3 L W)
       11       1571          42665       4460 at 17:00  (3, 2 W) (2, 3 L W)
       12       1572          42714       4460 at 17:00  (3, 2 W) (2, 3 L W)
       13       1573          42769       4461 at 17:00  (3, 2 W) (2, 3 L W)
       14       1575          42830       4461 at 17:00  (3, 2 W) (2, 3 L W)
       15       1577          42896       4462 at 17:00  (3, 2 W) (2, 3 L W)
       16       1579          42968       4463 at 17:00  (3, 2 W) (2, 3 L W)
       17       1581          43046       4464 at 17:00  (3, 2 W) (2, 3 L W)
       18       1584          43129       4465 at 17:00  (1, 2 L) (3, 2 W) (2, 3 L W)
       19       1587          43218       4466 at 17:00  (1, 2 L) (3, 2 W) (2, 3 L W)
       20       1591          43312       4468 at 17:00  (2, 1 L) (1, 2 L) (3, 2 W) (2, 3 L W)
       21       1595          43411       4469 at 17:00  (2, 1 L) (1, 2 L) (3, 2 W) (2, 3 L W)
       22       1599          43515       4470 at 17:00  (2, 1 L) (1, 2 L) (3, 2 W) (2, 3 L W)
       23       1603          43625       4472 at 17:00  (2, 1 L) (1, 2 L) (3, 2 W) (2, 3 L W)
       24       1609          43740       4474 at 17:00  (1, 1 L) (2, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W)
       25       1615          43860       4476 at 17:00  (1, 1 L) (2, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W)
       26       1621          43985       4478 at 17:00  (1, 1 L) (2, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W)
       27       1629          44115       4480 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       28       1637          44250       4483 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       29       1645          44390       4485 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       30       1653          44535       4488 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       31       1661          44685       4490 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       32       1669          44840       4493 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       33       1677          45000       4496 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       34       1685          45165       4498 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       35       1693          45334       4501 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       36       1702          45508       4504 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       37       1711          45687       4507 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       38       1720          45871       4510 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       39       1730          46060       4513 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       40       1740          46254       4516 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       41       1750          46453       4520 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       42       1760          46656       4523 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       43       1770          46864       4526 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       44       1780          47077       4530 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       45       1792          47295       4533 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       46       1804          47518       4537 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       47       1818          47746       4542 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       48       1833          47979       4546 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       49       1848          48222       4551 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       50       1863          48476       4555 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       51       1878          48739       4560 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       52       1893          49013       4565 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       53       1908          49297       4570 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       54       1923          49591       4575 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       55       1938          49896       4580 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       56       1953          50209       4585 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       57       1968          50532       4590 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       58       1983          50864       4595 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       59       1998          51206       4600 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       60       2013          51557       4606 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       61       2029          51917       4611 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       62       2045          52286       4617 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       63       2061          52664       4623 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       64       2077          53050       4628 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       65       2094          53445       4634 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       66       2111          53849       4641 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       67       2128          54262       4647 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       68       2145          54684       4653 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       69       2162          55114       4659 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       70       2179          55553       4665 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       71       2196          56000       4672 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       72       2215          56455       4679 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       73       2234          56920       4685 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       74       2253          57392       4692 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       75       2274          57873       4700 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       76       2295          58362       4707 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       77       2316          58859       4715 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       78       2337          59366       4722 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       79       2359          59880       4730 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       80       2381          60404       4738 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       81       2403          60935       4746 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       82       2425          61475       4754 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       83       2447          62023       4762 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       84       2469          62580       4770 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       85       2492          63145       4778 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       86       2515          63719       4787 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       87       2538          64300       4795 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       88       2561          64891       4804 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       89       2585          65489       4813 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       90       2609          66096       4822 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       91       2633          66713       4830 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       92       2657          67337       4839 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       93       2681          67970       4848 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       94       2705          68611       4857 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       95       2729          69260       4867 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       96       2754          69919       4876 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       97       2780          70587       4886 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       98       2806          71262       4895 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
       99       2832          71947       4905 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
      100       2860          72641       4915 at 17:00  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 L W) (3, 3 L)
    100 rounds grew the city; the round after grew nothing
      block   floor before  after  price before  after  residual  commercial before  after  price before  after  residual
      (1, 1)           240    406       0.9489 1.3635    0.2064                  0      0            -      -         -
      (2, 1)           240    431       0.9801 1.3783    0.2201                  0      0            -      -         -
      (3, 1)           240    395       0.9349 1.3575    0.2009                  0      0            -      -         -
      (1, 2)           240    444       0.9908 1.3842    0.2256                  0      0            -      -         -
      (2, 2)             0      0            -      -         -              22500  28377       0.8057 1.3432    0.1876
      (3, 2)             0      0            -      -         -              10000  22164       1.0977 1.4744    0.3091
      (1, 3)           240    407       0.9462 1.3651    0.2079                  0      0            -      -         -
      (2, 3)           120    382       1.2673 1.4403    0.2775              10000  22100       1.0966 1.4741    0.3088
      (3, 3)           240    395       0.9318 1.3605    0.2036                  0      0            -      -         -
    no permit
    value over cost  break-even  rounds  dwellings  commercial m²  veh/h in the busiest hour  mixed block's floor price
                1.2      1.2737 100, still growing       2533          64175       4794 at 17:00    1.5939
                1.3      1.1757 100, still growing       2764          70166       4880 at 17:00    1.4802
                1.4      1.0917 100, still growing       3010          76425       4971 at 17:00    1.3814
                1.5      1.0190 100, still growing       3262          82870       5064 at 17:00    1.2929
    a permit of the most a block holds
    value over cost  break-even  rounds  dwellings  commercial m²  veh/h in the busiest hour  mixed block's floor price
                1.2      1.2737 100, still growing       1680          61108       4589 at 17:00    2.3090
                1.3      1.1757 100, still growing       1680          65749       4616 at 17:00    2.3438
                1.4      1.0917      95       1680          67500       4626 at 17:00    2.2598
                1.5      1.0190      87       1680          67500       4626 at 17:00    2.1136

The output is the one recorded for the re-pin before the comparison ran, line for line.

Read again at c95bf3f6, which corrects the line that follows the round table when the probe reaches its
100 rounds: it had said the round after grew nothing, a round it never ran, and now reads

    100 rounds grew the city, still growing

The rest of the output is unchanged.
