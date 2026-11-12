---
name: city-engine pro forma probe
description: An example that runs the residual land value pro forma on the starter city's nine blocks at the quantitative city's prices, printing what new floor for living and for work would leave for each block's land, and sweeps the defaults the corpus holds open.
type: report
location:
  - kind: file
    value: crates/game/examples/pro-forma-probe.rs
---

Run with `cargo run --release -p game --example pro-forma-probe`, read at commit 827eb46f. The
pro forma is sim-core's proforma, on gameplay defaults read around urban-land-markets' pack,
which does not carry the model: the developer's profit at the upper end of its node's band, and
the mean floor's value over cost k, the finance rate, the build period and the fees, which the
corpus holds open or does not hold. Prices are game::block_values', each against the mean over
the blocks that have one. A unit of new floor at p times the mean sells for k·p times its cost at
the build period's end, less profit; its cost and fees fall at the middle; both are discounted
continuously. The residual is what is left for land, as a share of the floor's building cost.
Nothing is fitted and nothing in the loop builds on it. It printed:

    k 1.3, profit 0.2, fees 0.1, finance 0.060/yr, build 2 yr; break-even at 1.1231 times the mean
      block   floor price  residual  commercial price  residual
      (1, 1)       0.9617   -0.1489                 -         -
      (2, 1)       1.0130   -0.1016                 -         -
      (3, 1)       0.9155   -0.1915                 -         -
      (1, 2)       1.0167   -0.0982                 -         -
      (2, 2)            -         -            0.8750   -0.2289
      (3, 2)            -         -            1.0569   -0.0611
      (1, 3)       0.9652   -0.1457                 -         -
      (2, 3)       1.2180   +0.0876            1.0681   -0.0507
      (3, 3)       0.9100   -0.1966                 -         -
    k: break-even, and the blocks where new floor for living and for work pays
               1   1.4600  0 of 7  0 of 3
             1.1   1.3273  0 of 7  0 of 3
             1.2   1.2167  1 of 7  0 of 3
             1.3   1.1231  1 of 7  0 of 3
             1.5   0.9734  3 of 7  2 of 3
               2   0.7300  7 of 7  3 of 3
    finance: break-even, and the blocks where new floor for living and for work pays
            0/yr   1.0577  1 of 7  1 of 3
         0.03/yr   1.0899  1 of 7  0 of 3
         0.06/yr   1.1231  1 of 7  0 of 3
          0.1/yr   1.1689  1 of 7  0 of 3
    build: break-even, and the blocks where new floor for living and for work pays
            1 yr   1.0899  1 of 7  0 of 3
            2 yr   1.1231  1 of 7  0 of 3
            4 yr   1.1925  1 of 7  0 of 3

New floor leaves nothing for land at 1.123 times the mean price, so on the starter city only the
homes of the mixed block (2, 3), at 1.218, pay, leaving 8.8% of their building cost for land. The
middle block, whose land earns the most, has the cheapest commercial floor, 0.875 times the mean,
because it holds the most floor: the residual reads the price of a further unit of floor, and
land rent what all of a block's floor earns. The flats blocks beside the middle one, at 1.01 and
1.02, fall about a tenth of cost short, and the corners about a seventh to a fifth.

Break-even falls as 1/k, from 1.46 at k of one to 0.73 at two, and the count of paying blocks
moves with it: none at 1.1, one block's homes at 1.2 and 1.3, three of seven and two of three
blocks' commercial floor at 1.5, and all of them at two. Finance from none to 10% a year moves
break-even from 1.058 to 1.169, and a build period of one year to four from 1.090 to 1.193, with
one block's homes paying throughout and its commercial floor only with no finance. Over these
ranges where the residual changes sign answers to k far more than to the terms the corpus's
formulation names.

At 7f376cec, priced at the busiest hour's drive, the one block where new floor pays, its homes,
as before:
"(2, 3)       1.2346   +0.1028            1.0788   -0.0409". At the walk alone on the same tree
the same block's homes paid +0.0876. k at 1.2 and 1.3 still gives one block's homes.
Its output is evidence about the engine, never about cities.


Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    k 1.3, profit 0.2, fees 0.1, finance 0.060/yr, build 2 yr; break-even at 1.1231 times the mean
      block   floor price  residual  commercial price  residual
      (1, 1)       0.9474   -0.1620                 -         -
      (2, 1)       0.9786   -0.1333                 -         -
      (3, 1)       0.9335   -0.1749                 -         -
      (1, 2)       0.9894   -0.1233                 -         -
      (2, 2)            -         -            0.8049   -0.2935
      (3, 2)            -         -            1.0967   -0.0244
      (1, 3)       0.9448   -0.1644                 -         -
      (2, 3)       1.2757   +0.1408            1.0984   -0.0228
      (3, 3)       0.9305   -0.1776                 -         -
    k: break-even, and the blocks where new floor for living and for work pays
               1   1.4600  0 of 7  0 of 3
             1.1   1.3273  0 of 7  0 of 3
             1.2   1.2167  1 of 7  0 of 3
             1.3   1.1231  1 of 7  0 of 3
             1.5   0.9734  3 of 7  2 of 3
               2   0.7300  7 of 7  3 of 3
    finance: break-even, and the blocks where new floor for living and for work pays
            0/yr   1.0577  1 of 7  2 of 3
         0.03/yr   1.0899  1 of 7  2 of 3
         0.06/yr   1.1231  1 of 7  0 of 3
          0.1/yr   1.1689  1 of 7  0 of 3
    build: break-even, and the blocks where new floor for living and for work pays
            1 yr   1.0899  1 of 7  2 of 3
            2 yr   1.1231  1 of 7  0 of 3
            4 yr   1.1925  1 of 7  0 of 3

The mixed block's homes pay +0.1408 to build against +0.1029, and at a finance rate of 0.03 a year or a build of 1 year 2 of the 3 blocks with
work floor now pay where none did.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    k 1.34, profit 0.2, fees 0.12, finance 0.081/yr, build 1.8083333333333333 yr, costs at 0.4 of it; break-even at 1.1406 times the mean
      block   floor price  residual  commercial price  residual
      (1, 1)       0.9489   -0.1776                 -         -
      (2, 1)       0.9801   -0.1487                 -         -
      (3, 1)       0.9349   -0.1905                 -         -
      (1, 2)       0.9908   -0.1387                 -         -
      (2, 2)            -         -            0.8057   -0.3102
      (3, 2)            -         -            1.0977   -0.0397
      (1, 3)       0.9462   -0.1801                 -         -
      (2, 3)       1.2673   +0.1173            1.0966   -0.0408
      (3, 3)       0.9318   -0.1934                 -         -
    k: break-even, and the blocks where new floor for living and for work pays
               1   1.5284  0 of 7  0 of 3
             1.1   1.3895  0 of 7  0 of 3
             1.2   1.2737  0 of 7  0 of 3
             1.3   1.1757  1 of 7  0 of 3
             1.5   1.0190  1 of 7  2 of 3
               2   0.7642  7 of 7  3 of 3
    finance: break-even, and the blocks where new floor for living and for work pays
            0/yr   1.0448  1 of 7  2 of 3
         0.03/yr   1.0793  1 of 7  2 of 3
         0.06/yr   1.1151  1 of 7  0 of 3
          0.1/yr   1.1645  1 of 7  0 of 3
    build: break-even, and the blocks where new floor for living and for work pays
            1 yr   1.0967  1 of 7  1 of 3
            2 yr   1.1513  1 of 7  0 of 3
            4 yr   1.2687  0 of 7  0 of 3

The professional fees are now the GLA toolkit's 12% and costs fall at 0.4 of the build period
(gameplay defaults pro-forma-profit-and-fees and pro-forma-cost-timing), so homes break even at
1.1406 times the mean, against 1.1040, and the mixed block's residual falls from +0.1590 to
+0.1173.
