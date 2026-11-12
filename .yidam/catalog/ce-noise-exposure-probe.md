---
name: city-engine noise exposure probe
description: An example that prints each block's road noise at its façades as a day–evening–night level and the relative risk of ischaemic heart disease there, then round by round as development grows the starter city the level its average dwelling hears, the loudest block's and the risk over its dwellings.
type: report
location:
  - kind: file
    value: crates/game/examples/noise-exposure-probe.rs
---

Run with `cargo run --release -p game --example noise-exposure-probe`, read at commit d0c33d6b,
the game at 64f8f25d. Every vehicle is a light one rolling at the micro set's v0, a weekday
stands for every day, and the streets stay as they are. Its output:

    a façade is 6.6 m from its own way's traffic and 17.4 m from the other way's
    Lden: day from 07:00, evening from 19:00 at +5 dB, night from 23:00 at +10 dB
    road-noise-raises-ihd-incidence: 0.05 more risk per 10 dB above 54 dB
    block   dwellings  south Lden  east Lden  north Lden  west Lden  most exposed  relative risk
    (1, 1)        240        66.8       66.0        66.1       66.5          66.8         1.0646
    (2, 1)        240        67.3       66.1        66.4       66.0          67.3         1.0671
    (3, 1)        240        66.9       66.9        66.2       66.1          66.9         1.0651
    (1, 2)        240        66.1       66.2        66.0       66.9          66.9         1.0652
    (2, 2)          0        66.6       66.4        66.5       66.4          66.6         1.0634
    (3, 2)          0        66.2       67.3        66.1       66.3          67.3         1.0670
    (1, 3)        240        66.0       65.7        66.4       66.3          66.4         1.0624
    (2, 3)        120        66.4       65.8        66.9       65.7          66.9         1.0649
    (3, 3)        240        66.2       66.8        66.5       65.8          66.8         1.0642
    round  workers  dwellings  average dwelling's Lden  loudest block's  dwellings above threshold  relative risk over dwellings
        0   1.0000       1560                    66.86            67.31                       1560                       1.06477
        5   1.1041       1636                    66.88            67.32                       1636                       1.06487
       10   1.2190       1750                    66.92            67.34                       1750                       1.06508
       15   1.3459       1879                    66.96            67.39                       1879                       1.06529
       20   1.4859       2157                    67.04            67.44                       2157                       1.06569
       25   1.6406       2312                    67.08            67.48                       2312                       1.06590
       30   1.8114       2582                    67.15            67.57                       2582                       1.06627
       35   1.9999       2845                    67.22            67.64                       2845                       1.06661
       40   2.2080       3367                    67.35            67.73                       3367                       1.06732

Every façade hears between 65.7 and 67.3 dB, all above the threshold of 54 dB, so every
dwelling's risk is raised, by 1.0624 to 1.0671. Forty rounds of growth to 2.2080 times the
founding workers raise the average dwelling's level from 66.86 to 67.35 dB and the risk over
the dwellings from 1.06477 to 1.06732. The figures are the engine's; they are evidence about
the engine, never about cities.

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    a façade is 6.6 m from its own way's traffic and 17.4 m from the other way's
    Lden: day from 07:00, evening from 19:00 at +5 dB, night from 23:00 at +10 dB
    road-noise-raises-ihd-incidence: 0.05 more risk per 10 dB above 54 dB
    block   dwellings  south Lden  east Lden  north Lden  west Lden  most exposed  relative risk
    (1, 1)        240        66.8       66.0        66.1       66.5          66.8         1.0645
    (2, 1)        240        67.3       66.1        66.4       66.0          67.3         1.0669
    (3, 1)        240        66.9       66.8        66.2       66.1          66.9         1.0651
    (1, 2)        240        66.1       66.2        66.0       66.9          66.9         1.0651
    (2, 2)          0        66.6       66.4        66.5       66.3          66.6         1.0634
    (3, 2)          0        66.2       67.2        66.1       66.2          67.2         1.0668
    (1, 3)        240        66.0       65.7        66.4       66.3          66.4         1.0624
    (2, 3)        120        66.4       65.8        66.8       65.7          66.8         1.0647
    (3, 3)        240        66.2       66.7        66.4       65.8          66.7         1.0641
    round  workers  dwellings  average dwelling's Lden  loudest block's  dwellings above threshold  relative risk over dwellings
        0   1.0000       1560                    66.85            67.28                       1560                       1.06469
        5   1.1041       1636                    66.87            67.29                       1636                       1.06481
       10   1.2190       1750                    66.91            67.31                       1750                       1.06500
       15   1.3459       1927                    66.95            67.37                       1927                       1.06524
       20   1.4859       2124                    67.01            67.41                       2124                       1.06552
       25   1.6406       2342                    67.06            67.45                       2342                       1.06581
       30   1.8114       2582                    67.13            67.52                       2582                       1.06616
       35   1.9999       2889                    67.21            67.59                       2889                       1.06657
       40   2.2080       3231                    67.30            67.67                       3231                       1.06703

The figures that move are those the quantitative city's prices or the development they drive
reach.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    a façade is 6.6 m from its own way's traffic and 17.4 m from the other way's
    Lden: day from 07:00, evening from 19:00 at +5 dB, night from 23:00 at +10 dB
    road-noise-raises-ihd-incidence: 0.05 more risk per 10 dB above 54 dB
    block   dwellings  south Lden  east Lden  north Lden  west Lden  most exposed  relative risk
    (1, 1)        240        66.8       65.9        66.0       66.5          66.8         1.0643
    (2, 1)        240        67.2       66.0        66.4       65.9          67.2         1.0666
    (3, 1)        240        66.9       66.8        66.1       66.0          66.9         1.0648
    (1, 2)        240        66.0       66.1        65.9       66.9          66.9         1.0648
    (2, 2)          0        66.5       66.3        66.4       66.3          66.5         1.0631
    (3, 2)          0        66.1       67.2        66.0       66.2          67.2         1.0664
    (1, 3)        240        65.9       65.6        66.3       66.3          66.3         1.0621
    (2, 3)        120        66.3       65.7        66.8       65.7          66.8         1.0644
    (3, 3)        240        66.1       66.7        66.4       65.7          66.7         1.0638
    round  workers  dwellings  average dwelling's Lden  loudest block's  dwellings above threshold  relative risk over dwellings
        0   1.0000       1560                    66.79            67.22                       1560                       1.06440
        5   1.0495       1565                    66.79            67.22                       1565                       1.06440
       10   1.1013       1570                    66.79            67.23                       1570                       1.06440
       15   1.1558       1577                    66.80            67.23                       1577                       1.06442
       20   1.2130       1591                    66.80            67.23                       1591                       1.06444
       25   1.2729       1615                    66.81            67.23                       1615                       1.06448
       30   1.3359       1653                    66.82            67.25                       1653                       1.06454
       35   1.4019       1693                    66.82            67.25                       1693                       1.06457
       40   1.4713       1740                    66.84            67.27                       1740                       1.06464

The figures that move are those the development round's pace, the regional growth or the
own-block time reach.
