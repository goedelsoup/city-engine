---
name: city-engine open city probe
description: An example that runs rounds of development on the starter city with the quantitative city open to the wider economy at the expected utility it has as founded, printing the workers drawn, the floor grown and the mixed block's prices each round, how fast the mixed block's price rose in its dwellings, and development to its end holding the workers and open under a permit.
type: report
location:
  - kind: file
    value: crates/game/examples/open-city-probe.rs
---

Run with `cargo run --release -p game --example open-city-probe`, read at commit f31b317f, the
game and sim-core at 552e390b. Its output:

    utility moves -0.2063 and every price 0.8657 in the log of the city's workers on fixed floor; break-even at 1.1231 times the founded mean
    round  workers drawn  dwellings  commercial m²  mixed floor price  mixed commercial price  grew
        0      1.0000         1560          42500         1.2346            1.0788
        1      1.0116         1572          42500         1.2011            1.0897  (2, 3 L)
        2      1.0248         1586          42500         1.1671            1.1022  (2, 3 L)
        3      1.0387         1601          42500         1.1355            1.1151  (2, 3 L)
        4      1.0540         1618          42500         1.1041            1.1295  (2, 3 L)
        5      1.0964         1618          44500         1.1538            1.1060  (3, 2 W) (2, 3 W)
        6      1.1128         1636          44500         1.1237            1.1204  (2, 3 L)
        7      1.1306         1656          44500         1.0946            1.1361  (2, 3 L)
        8      1.1772         1656          46702         1.1452            1.1125  (3, 2 W) (2, 3 W)
        9      1.1972         1678          46702         1.1159            1.1290  (2, 3 L)
       10      1.2476         1678          49124         1.1689            1.1056  (3, 2 W) (2, 3 W)
       11      1.3578         1798          49124         1.1633            1.1897  (1, 1 L) (2, 1 L) (1, 2 L) (1, 3 L) (2, 3 L)
       12      1.5409         1927          51788         1.2131            1.2536  (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (2, 3 LW) (3, 3 L)
       13      1.8092         2124          54718         1.2800            1.3594  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       14      2.1815         2342          60190         1.3922            1.4811  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       15      2.6298         2582          66211         1.5130            1.6134  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       16      3.1680         2845          72835         1.6448            1.7563  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       17      3.8176         3136          80121         1.7880            1.9125  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       18      4.5970         3455          88135         1.9437            2.0812  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       19      5.5327         3805          96950         2.1120            2.2639  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       20      6.6571         4190         106648         2.2949            2.4620  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       21      8.0070         4613         117314         2.4929            2.6766  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       22      9.6273         5078         129047         2.7077            2.9090  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       23     11.5680         5588         141953         2.9402            3.1598  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       24     13.8988         6150         156150         3.1917            3.4320  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       25     16.6381         6768         171767         3.4560            3.7154  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       26     19.9576         7447         188945         3.7472            4.0298  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       27     23.9355         8196         207842         4.0617            4.3701  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       28     28.6861         9018         228628         4.4013            4.7364  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       29     34.3670         9923         251493         4.7665            5.1318  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       30     41.1554        10919         276644         5.1612            5.5580  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       31     49.2445        12012         304310         5.5844            6.0154  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       32     58.8802        13215         334744         6.0354            6.5054  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       33     70.3033        14540         368221         6.5199            7.0269  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       34     83.8486        15997         405044         7.0354            7.5841  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       35     99.8473        17600         445550         7.5870            8.1753  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       36    118.6208        19363         490108         8.1589            8.7959  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       37    140.0189        21302         539120         8.7184            9.4160  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       38    163.9916        23436         593034         9.2593           10.0128  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       39    190.4708        25782         652339         9.7186           10.5749  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       40    218.4038        28362         717574        10.0850           11.0544  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
    over rounds 30 to 40 the mixed block's floor price rose as its dwellings to the 0.701; floor's cost on fixed land rises to the (1 − µ)/µ = 0.333
    to its end                                       rounds  dwellings  commercial m²   mixed homes  mixed price
    holding its workers                                   4       1618          42500           178       1.1097
    open, a permit of the most a block holds                 11       1680          49124           240       1.1663

The probe founds game::DevelopmentDefaults::open on starter-city.toml, so the city as founded
sets the expected utility workers in the wider economy can have and the means its prices are
read against, and runs game::DevelopmentDefaults::develop, as the viewer's B runs it, with the
blocks priced by game::open_block_values. Workers drawn is against those the founded city held.
The first line gives θ and λ + α at the quantitative city's parameters, the utility's and every
price's elasticity in the city's workers on fixed floor. Open, development grows the mixed
block's homes for 4 rounds as it does holding the workers, then its floor for work and the
offices' beside it, and from round 11 every block's floor of each kind it holds, the city
drawing 218 times the workers it was founded with by round 40 and still growing. Over rounds 30
to 40 the mixed block's price of a dwelling's floor rose as its dwellings to the 0.701, where the
cost of floor on fixed land under the quantitative city's capital share µ rises to the 0.333.
Holding its workers, development stops after 4 rounds at 1618 dwellings; open under a permit of
the most any block holds at the start, after 11 rounds at 1680 dwellings and 49124 m², before
any block but the mixed block and the offices grows. Its doc comment says the output is evidence
about the engine, never about cities.


Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    utility moves -0.2063 and every price 0.8657 in the log of the city's workers on fixed floor; break-even at 1.1231 times the founded mean
    round  workers drawn  dwellings  commercial m²  mixed floor price  mixed commercial price  grew
        0      1.0000         1560          42500         1.2757            1.0984 
        1      1.0125         1572          42500         1.2369            1.1103  (2, 3 L)
        2      1.0266         1586          42500         1.1973            1.1238  (2, 3 L)
        3      1.0631         1601          43500         1.1877            1.1051  (2, 3 LW)
        4      1.1018         1618          44500         1.1766            1.1265  (3, 2 W) (2, 3 L)
        5      1.1668         1636          46702         1.1962            1.1156  (3, 2 W) (2, 3 LW)
        6      1.1860         1656          46702         1.1596            1.1316  (2, 3 L)
        7      1.2819         1702          49124         1.1882            1.1401  (1, 2 L) (3, 2 W) (2, 3 LW)
        8      1.4801         1849          51788         1.2471            1.2156  (1, 1 L) (2, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
        9      1.7392         2038          54718         1.3161            1.3152  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       10      2.0964         2247          60190         1.4314            1.4325  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       11      2.5263         2477          66211         1.5564            1.5599  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       12      3.0435         2730          72835         1.6908            1.6982  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       13      3.6661         3009          80121         1.8377            1.8486  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       14      4.4147         3316          88135         1.9969            2.0117  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       15      5.3112         3652          96950         2.1695            2.1876  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       16      6.3888         4022         106648         2.3563            2.3784  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       17      7.6803         4428         117314         2.5587            2.5845  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       18      9.2301         4875         129047         2.7773            2.8078  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       19     11.0844         5365         141953         3.0140            3.0483  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       20     13.3050         5904         156150         3.2696            3.3082  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       21     15.9652         6498         171767         3.5450            3.5892  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       22     19.1418         7150         188945         3.8413            3.8913  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       23     22.9416         7869         207842         4.1609            4.2174  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       24     27.4724         8659         228628         4.5048            4.5676  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       25     32.8725         9527         251493         4.8745            4.9438  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       26     39.3198        10484         276644         5.2715            5.3493  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       27     46.9935        11534         304310         5.6974            5.7842  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       28     56.1466        12689         334744         6.1584            6.2520  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       29     67.0114        13961         368221         6.6501            6.7514  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       30     79.8105        15360         405044         7.1674            7.2773  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       31     94.7865        16899         445550         7.7100            7.8265  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       32    112.4468        18592         490108         8.2761            8.4094  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       33    132.7832        20454         539120         8.8413            9.0011  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       34    155.3257        22503         593034         9.3601            9.5587  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       35    179.8959        24756         652339         9.8167           10.0734  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       36    205.0035        27234         717574        10.0817           10.4720  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       37    231.4394        29961         789333        10.2708           10.8132  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       38    258.1728        32962         868268        10.3486           11.0601  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       39    287.8346        36263         955095        10.4980           11.3041  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
       40    321.9248        39894        1050606        10.6743           11.5765  (1, 1 L) (2, 1 L) (3, 1 L) (1, 2 L) (2, 2 W) (3, 2 W) (1, 3 L) (2, 3 LW) (3, 3 L)
    over rounds 30 to 40 the mixed block's floor price rose as its dwellings to the 0.417; floor's cost on fixed land rises to the (1 − µ)/µ = 0.333
    to its end                                       rounds  dwellings  commercial m²   mixed homes  mixed price
    holding its workers                                   7       1678          46702           238       1.0776
    open, a permit of the most a block holds                 10       1680          51788           240       1.2354

The open city grows its offices from round 3, and to its end with a permit takes 10 rounds to
1680 dwellings and 51788 m², the mixed price 1.2354, against 11 rounds and 49124 m² at
1.1663.
