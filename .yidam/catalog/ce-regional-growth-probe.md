---
name: city-engine regional growth probe
description: An example that runs rounds of development on the starter city holding its workers, each round first growing them by the gameplay default regional-growth and pricing new floor against the founded city's means, printing the workers, the floor grown, the mean prices and the mixed block's price each round, then comparing no growth, half and twice the default's.
type: report
location:
  - kind: file
    value: crates/game/examples/regional-growth-probe.rs
---

Run with `cargo run --release -p game --example regional-growth-probe`, read at commit e740a17c,
the game at aefe17e3. Its output:

    a round grows the workers by 2.0%; every price rises as the workers to the 0.8657; new floor pays at 1.1231 times the founded mean
    round  workers  dwellings  commercial m²  mean floor price  mean commercial price  mixed floor price  grew
        0   1.0000       1560          42500            1.0000                 1.0000             1.2346
        1   1.0200       1572          42500            1.0054                 1.0173             1.2098  (2, 3 L)
        2   1.0404       1586          42500            1.0098                 1.0349             1.1824  (2, 3 L)
        3   1.0612       1601          44500            1.0241                 1.0045             1.1682  (3, 2 W) (2, 3 LW)
        4   1.0824       1618          44500            1.0280                 1.0219             1.1411  (2, 3 L)
        5   1.1041       1636          44500            1.0322                 1.0396             1.1161  (2, 3 L)
        6   1.1262       1656          46702            1.0463                 1.0085             1.1021  (3, 2 W) (2, 3 LW)
        7   1.1487       1656          46702            1.0644                 1.0259             1.1211
        8   1.1717       1678          46702            1.0678                 1.0437             1.0953  (2, 3 L)
        9   1.1951       1678          49124            1.0976                 1.0120             1.1262  (3, 2 W) (2, 3 W)
       10   1.2190       1750          49124            1.0704                 1.0295             1.0791  (2, 1 L) (1, 2 L) (2, 3 L)
       11   1.2434       1750          49124            1.0889                 1.0473             1.0978
       12   1.2682       1750          49124            1.1077                 1.0654             1.1168
       13   1.2936       1879          51788            1.0616                 1.0325             1.0606  (1, 1 L) (2, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 LW)
       14   1.3195       1879          51788            1.0799                 1.0503             1.0789
       15   1.3459       1879          51788            1.0986                 1.0685             1.0976
       16   1.3728       1927          54718            1.1013                 1.0350             1.1103  (3, 1 L) (3, 2 W) (2, 3 W) (3, 3 L)
       17   1.4002       2013          54718            1.0732                 1.0529             1.0643  (1, 2 L) (1, 3 L) (2, 3 L)
       18   1.4282       2013          54718            1.0918                 1.0711             1.0827
       19   1.4568       2040          57940            1.1085                 1.0370             1.1040  (1, 1 L) (3, 2 W) (2, 3 W)
       20   1.4859       2157          57940            1.0665                 1.0549             1.0814  (2, 1 L) (3, 1 L) (1, 2 L) (3, 3 L)
       21   1.5157       2157          57940            1.0850                 1.0732             1.1001
       22   1.5460       2157          57940            1.1037                 1.0917             1.1191
       23   1.5769       2282          61484            1.0743                 1.0565             1.0751  (1, 1 L) (2, 1 L) (3, 2 W) (1, 3 L) (2, 3 LW)
       24   1.6084       2282          61484            1.0929                 1.0748             1.0937
       25   1.6406       2312          61484            1.0970                 1.0934             1.1033  (3, 3 L)
       26   1.6734       2378          65384            1.0986                 1.0576             1.1151  (3, 1 L) (1, 2 L) (3, 2 W) (2, 3 W)
       27   1.7069       2447          65384            1.0863                 1.0759             1.0787  (1, 3 L) (2, 3 L)
       28   1.7410       2447          65384            1.1051                 1.0945             1.0973
       29   1.7758       2582          65384            1.0647                 1.1135             1.0754  (1, 1 L) (2, 1 L) (3, 1 L) (3, 3 L)
       30   1.8114       2582          69674            1.0970                 1.0766             1.1083  (3, 2 W) (2, 3 W)
       31   1.8476       2661          69674            1.0836                 1.0952             1.0715  (1, 2 L) (2, 3 L)
       32   1.8845       2661          71924            1.1094                 1.0861             1.0967  (2, 2 W)
       33   1.9222       2845          71924            1.0548                 1.1049             1.0657  (1, 1 L) (2, 1 L) (3, 1 L) (1, 3 L) (3, 3 L)
       34   1.9607       2845          76642            1.0867                 1.0683             1.0983  (3, 2 W) (2, 3 W)
       35   1.9999       2845          76642            1.1055                 1.0868             1.1173
       36   2.0399       2972          76642            1.0773                 1.1056             1.0707  (1, 2 L) (1, 3 L) (2, 3 L)
       37   2.0807       2972          79119            1.1029                 1.0964             1.0958  (2, 2 W)
       38   2.1223       3096          79119            1.0767                 1.1154             1.0837  (1, 1 L) (2, 1 L) (3, 3 L)
       39   2.1647       3096          87033            1.1164                 1.0513             1.1237  (2, 2 W) (3, 2 W) (2, 3 W)
       40   2.2080       3367          87033            1.0445                 1.0695             1.0467  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (1, 3 L) (2, 3 L)
    regional growth        rounds grew   last grew  workers  dwellings  commercial m²
    0.0% a round                     3           3   1.0000       1601          42500
    1.0% a round                    18          40   1.4889       2124          57940
    2.0% a round                    29          40   2.2080       3367          87033
    4.0% a round                    35          40   4.8010       7671         192703

The probe runs game::DevelopmentDefaults::develop as loaded, as the viewer's B runs it: the city
founded on starter-city.toml and not open, each round growing demand.workers by regional-growth
before the blocks are priced by game::held_block_values, against the founded city's means and
raised as the workers to the λ + α. Workers is against those the founded city held, and each mean
price is over the blocks that have one. The first line gives the growth a round, λ + α at the
quantitative city's parameters and the pro forma's break-even. At 2% a round the mixed block's
homes grow for 2 rounds, then the offices' floor beside it too, and in round 7 new floor pays
nowhere though the workers grew; round 8 builds again. From round 10 blocks other than the mixed
block and the offices grow their homes, and by round 40 every block has grown, the city holding
2.2080 times its founding workers, 3367 dwellings against 1560 and 87033 m² of commercial floor
against 42500. Rounds where nothing grew fall among those that did, and the mean price of a
dwelling's floor stays between 1.0000 and 1.1164 of the founded mean, under the break-even at
1.1231, while the mixed block's falls from 1.2346 to 1.0467. With no growth, development grows
for 3 rounds and stops at 1601 dwellings; at 1% a round it grows in 18 of 40 rounds to 2124
dwellings, and at 4% in 35 to 7671. Its doc comment says the output is evidence about the
engine, never about cities.
