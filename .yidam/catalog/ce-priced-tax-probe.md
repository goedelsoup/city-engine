---
name: city-engine priced tax probe
description: An example that runs rounds of development on the starter city with its workers grown from outside, printing each round the property tax with each dwelling's taxable value moving with its block's price of a dwelling's floor beside the tax with one value for every dwelling, and at the end each block's tax a dwelling.
type: report
location:
  - kind: file
    value: crates/game/examples/priced-tax-probe.rs
---

Run with `cargo run --release -p game --example priced-tax-probe`, read at commit 1536c58b, the
game at 53bf0d0c. Its output:

    the average dwelling as founded is priced at 0.9820 of the mean over blocks; one dwelling's tax 1570.54 2024 dollars a year
    round  workers  dwellings  one value, thousands  priced, thousands  priced over one value  tax a dwelling
        0   1.0000       1560                2450.0             2450.0                 1.0000         1570.54
        1   1.0200       1572                2468.9             2492.4                 1.0095         1585.50
        2   1.0404       1586                2490.9             2535.5                 1.0179         1598.67
        3   1.0612       1601                2514.4             2604.1                 1.0357         1626.58
        4   1.0824       1618                2541.1             2649.2                 1.0425         1637.31
        5   1.1041       1636                2569.4             2695.0                 1.0489         1647.29
        6   1.1262       1656                2600.8             2769.1                 1.0647         1672.16
        7   1.1487       1656                2600.8             2817.0                 1.0831         1701.08
        8   1.1717       1678                2635.4             2865.7                 1.0874         1707.80
        9   1.1951       1678                2635.4             2945.7                 1.1178         1755.50
       10   1.2190       1750                2748.5             2996.6                 1.0903         1712.37
       11   1.2434       1750                2748.5             3048.5                 1.1092         1741.98
       12   1.2682       1750                2748.5             3101.2                 1.1283         1772.10
       13   1.2936       1879                2951.1             3189.1                 1.0807         1697.21
       14   1.3195       1879                2951.1             3244.2                 1.0993         1726.56
       15   1.3459       1879                2951.1             3300.3                 1.1183         1756.41
       16   1.3728       1927                3026.4             3395.2                 1.1218         1761.91
       17   1.4002       2013                3161.5             3453.9                 1.0925         1715.79
       18   1.4282       2013                3161.5             3513.6                 1.1114         1745.46
       19   1.4568       2040                3203.9             3616.1                 1.1286         1772.57
       20   1.4859       2157                3387.7             3678.6                 1.0859         1705.41
       21   1.5157       2157                3387.7             3742.2                 1.1046         1734.90
       22   1.5460       2157                3387.7             3806.9                 1.1237         1764.90
       23   1.5769       2282                3584.0             3919.4                 1.0936         1717.51
       24   1.6084       2282                3584.0             3987.1                 1.1125         1747.21
       25   1.6406       2312                3631.1             4056.1                 1.1170         1754.36
       26   1.6734       2378                3734.8             4177.5                 1.1186         1756.74
       27   1.7069       2447                3843.1             4249.8                 1.1058         1736.72
       28   1.7410       2447                3843.1             4323.2                 1.1249         1766.75
       29   1.7758       2582                4055.1             4398.0                 1.0845         1703.32
       30   1.8114       2582                4055.1             4531.3                 1.1174         1754.97
       31   1.8476       2661                4179.2             4609.7                 1.1030         1732.31
       32   1.8845       2661                4179.2             4719.2                 1.1292         1773.46
       33   1.9222       2845                4468.2             4800.8                 1.0744         1687.44
       34   1.9607       2845                4468.2             4946.3                 1.1070         1738.60
       35   1.9999       2845                4468.2             5031.8                 1.1261         1768.66
       36   2.0399       2972                4667.7             5118.8                 1.0967         1722.35
       37   2.0807       2972                4667.7             5240.5                 1.1227         1763.27
       38   2.1223       3096                4862.4             5331.1                 1.0964         1721.92
       39   2.1647       3096                4862.4             5527.6                 1.1368         1785.40
       40   2.2080       3367                5288.0             5623.1                 1.0634         1670.08
    block   dwellings  floor price  tax a dwelling
    (1, 1)        474       1.0340         1653.86
    (2, 1)        522       1.0330         1652.12
    (3, 1)        430       1.0534         1684.74
    (1, 2)        522       1.0491         1677.85
    (1, 3)        474       1.0381         1660.26
    (2, 3)        515       1.0467         1674.13
    (3, 3)        430       1.0576         1691.61

Thousands are of 2024 dollars a year. At founding both levies are 2450.0 thousand, the priced
one taxing each dwelling at its block's price over 0.9820, the founded city's mean over its
dwellings. Each round the priced levy rises above the one with one value, by 1.0095 after the
first round and 1.0634 after the fortieth, when the city holds 2.2080 times its founding
workers and 3367 dwellings, and the tax a dwelling is 1670.08 against 1570.54. The ratio is
highest, 1.1368, in round 39, and falls in rounds that build much and rises in those that build
little or nothing, as new floor lowers a block's price and more workers raise every price. At
round 40 a dwelling pays between 1652.12 at (2, 1) and 1691.61 at (3, 3). Its doc comment says
the output is evidence about the engine, never about cities.

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    the average dwelling as founded is priced at 0.9788 of the mean over blocks; one dwelling's tax 1570.54 2024 dollars a year
    round  workers  dwellings  one value, thousands  priced, thousands  priced over one value  tax a dwelling
        0   1.0000       1560                2450.0             2450.0                 1.0000         1570.54
        1   1.0200       1572                2468.9             2492.4                 1.0095         1585.50
        2   1.0404       1586                2490.9             2562.0                 1.0286         1615.39
        3   1.0612       1601                2514.4             2606.3                 1.0365         1627.92
        4   1.0824       1618                2541.1             2651.4                 1.0434         1638.67
        5   1.1041       1636                2569.4             2726.2                 1.0610         1666.40
        6   1.1262       1656                2600.8             2773.4                 1.0663         1674.74
        7   1.1487       1678                2635.4             2821.3                 1.0706         1681.36
        8   1.1717       1678                2635.4             2870.1                 1.0891         1710.43
        9   1.1951       1678                2635.4             2952.0                 1.1202         1759.25
       10   1.2190       1750                2748.5             3003.1                 1.0926         1716.03
       11   1.2434       1750                2748.5             3055.0                 1.1115         1745.71
       12   1.2682       1750                2748.5             3143.1                 1.1436         1796.07
       13   1.2936       1927                3026.4             3197.4                 1.0565         1659.29
       14   1.3195       1927                3026.4             3252.7                 1.0748         1687.98
       15   1.3459       1927                3026.4             3309.0                 1.0934         1717.17
       16   1.3728       1927                3026.4             3405.4                 1.1252         1767.22
       17   1.4002       2013                3161.5             3464.3                 1.0958         1720.97
       18   1.4282       2013                3161.5             3524.2                 1.1147         1750.73
       19   1.4568       2070                3251.0             3628.0                 1.1160         1752.66
       20   1.4859       2124                3335.8             3690.7                 1.1064         1737.63
       21   1.5157       2124                3335.8             3754.5                 1.1255         1767.67
       22   1.5460       2219                3485.0             3819.4                 1.0960         1721.25
       23   1.5769       2219                3485.0             3933.1                 1.1286         1772.45
       24   1.6084       2342                3678.2             4001.1                 1.0878         1708.40
       25   1.6406       2342                3678.2             4070.3                 1.1066         1737.94
       26   1.6734       2342                3678.2             4166.8                 1.1328         1779.17
       27   1.7069       2516                3951.5             4265.0                 1.0794         1695.17
       28   1.7410       2516                3951.5             4338.8                 1.0980         1724.48
       29   1.7758       2516                3951.5             4413.8                 1.1170         1754.30
       30   1.8114       2582                4055.1             4547.7                 1.1215         1761.32
       31   1.8476       2661                4179.2             4626.4                 1.1070         1738.58
       32   1.8845       2661                4179.2             4706.4                 1.1261         1768.64
       33   1.9222       2773                4355.1             4818.0                 1.1063         1737.47
       34   1.9607       2773                4355.1             4901.3                 1.1254         1767.51
       35   1.9999       2889                4537.3             5050.0                 1.1130         1748.01
       36   2.0399       2932                4604.8             5137.3                 1.1156         1752.15
       37   2.0807       3012                4730.5             5259.2                 1.1118         1746.09
       38   2.1223       3056                4799.6             5350.2                 1.1147         1750.71
       39   2.1647       3136                4925.2             5512.5                 1.1192         1757.80
       40   2.2080       3231                5074.4             5607.8                 1.1051         1735.62
    block   dwellings  floor price  tax a dwelling
    (1, 1)        430       1.0935         1754.67
    (2, 1)        474       1.0906         1750.00
    (3, 1)        430       1.0776         1729.04
    (1, 2)        522       1.0689         1715.15
    (1, 3)        430       1.0983         1762.37
    (2, 3)        515       1.0651         1709.07
    (3, 3)        430       1.0826         1737.17

The figures that move are those the quantitative city's prices or the development they drive
reach.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    the average dwelling as founded is priced at 0.9794 of the mean over blocks; one dwelling's tax 1570.54 2024 dollars a year
    round  workers  dwellings  one value, thousands  priced, thousands  priced over one value  tax a dwelling
        0   1.0000       1560                2450.0             2450.0                 1.0000         1570.54
        1   1.0097       1561                2451.6             2470.6                 1.0077         1582.71
        2   1.0195       1562                2453.2             2491.3                 1.0156         1594.97
        3   1.0294       1563                2454.8             2512.3                 1.0234         1607.33
        4   1.0394       1564                2456.3             2533.3                 1.0313         1619.78
        5   1.0495       1565                2457.9             2554.6                 1.0394         1632.36
        6   1.0596       1566                2459.5             2576.2                 1.0475         1645.10
        7   1.0699       1567                2461.0             2598.1                 1.0557         1658.00
        8   1.0803       1568                2462.6             2620.2                 1.0640         1671.06
        9   1.0908       1569                2464.2             2642.6                 1.0724         1684.28
       10   1.1013       1570                2465.8             2665.3                 1.0809         1697.67
       11   1.1120       1571                2467.3             2688.3                 1.0896         1711.22
       12   1.1228       1572                2468.9             2711.6                 1.0983         1724.93
       13   1.1337       1573                2470.5             2735.1                 1.1071         1738.81
       14   1.1447       1575                2473.6             2759.0                 1.1154         1751.74
       15   1.1558       1577                2476.7             2783.1                 1.1237         1764.82
       16   1.1670       1579                2479.9             2807.6                 1.1321         1778.06
       17   1.1783       1581                2483.0             2832.3                 1.1407         1791.45
       18   1.1898       1584                2487.7             2857.3                 1.1486         1803.85
       19   1.2013       1587                2492.5             2882.6                 1.1565         1816.39
       20   1.2130       1591                2498.7             2908.2                 1.1639         1827.93
       21   1.2247       1595                2505.0             2934.2                 1.1713         1839.60
       22   1.2366       1599                2511.3             2960.4                 1.1788         1851.40
       23   1.2486       1603                2517.6             2986.9                 1.1864         1863.34
       24   1.2607       1609                2527.0             3013.8                 1.1926         1873.08
       25   1.2729       1615                2536.4             3041.0                 1.1989         1882.94
       26   1.2853       1621                2545.9             3068.4                 1.2053         1892.93
       27   1.2978       1629                2558.4             3096.2                 1.2102         1900.70
       28   1.3103       1637                2571.0             3124.4                 1.2152         1908.59
       29   1.3231       1645                2583.5             3152.8                 1.2203         1916.60
       30   1.3359       1653                2596.1             3181.6                 1.2255         1924.74
       31   1.3488       1661                2608.7             3210.7                 1.2308         1932.99
       32   1.3619       1669                2621.2             3240.2                 1.2361         1941.37
       33   1.3751       1677                2633.8             3269.9                 1.2415         1949.87
       34   1.3885       1685                2646.4             3300.1                 1.2470         1958.49
       35   1.4019       1693                2658.9             3330.5                 1.2526         1967.23
       36   1.4155       1702                2673.1             3361.3                 1.2575         1974.92
       37   1.4293       1711                2687.2             3392.5                 1.2625         1982.74
       38   1.4431       1720                2701.3             3424.0                 1.2675         1990.69
       39   1.4571       1730                2717.0             3455.9                 1.2719         1997.60
       40   1.4713       1740                2732.7             3488.1                 1.2764         2004.65
    block   dwellings  floor price  tax a dwelling
    (1, 1)        257       1.2223         1959.95
    (2, 1)        263       1.2517         2007.10
    (3, 1)        254       1.2099         1940.04
    (1, 2)        268       1.2596         2019.75
    (1, 3)        257       1.2223         1959.95
    (2, 3)        187       1.4209         2278.47
    (3, 3)        254       1.2096         1939.66

Development runs 27 rounds, the workers rising 0.97% a round, and the priced roll's tax a dwelling
grows from 1570.54 to 1900.70.

Re-read at 23b9022e. A dwelling's tax as founded is 1076.11 2025 dollars; after 40 rounds the
priced roll takes 2390.0 thousand against 1872.4 at one value, 1.2764 of it, each ratio as with
the single-family base, as the base scales every value alike.
