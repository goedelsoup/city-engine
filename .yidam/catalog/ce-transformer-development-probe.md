---
name: city-engine transformer development probe
description: An example that runs rounds of development on the starter city and prints, over the transformers serving trip ends, those loaded above and below their founding load, the least and most loaded, the hottest spot and the units lost a year, beside the sign civic-infrastructure's pack exports for peak-load aging on SAIDI.
type: report
location:
  - kind: file
    value: crates/game/examples/transformer-development-probe.rs
---

Run with `cargo run --release -p game --example transformer-development-probe`, read at commit
9205b4d8. Its output:

    civic-infrastructure's peak load aging effect on SAIDI: Increase, tier Inference
    40 transformers, 24 serving trip ends, each rated for 0.85 of rating as founded
    round  dwellings  work floor m²  above  below  least loaded  most loaded  hottest °C  units a year
        0       1560          42500      0      0      0.850000       0.8500        95.5        0.2389
        1       1572          42500      4     20      0.849984       0.8768        97.5        0.2468
        2       1586          42500      4     20      0.849965       0.9080       100.5        0.2584
        3       1601          42500      4     20      0.849945       0.9415       103.9        0.2747
        4       1618          42500      4     20      0.849923       0.9794       107.8        0.2996
    round 5: new floor pays nowhere; nothing grew

The transformers are game::Game::transformers at the gameplay defaults: each rated, as the city is
founded, to carry 0.85 of its rating for the weekday trip ends on its block of street, and
carrying the trip ends there now on that rating. Each round is game::DevelopmentDefaults::develop,
as the viewer's B runs it, and the game sets the grown demand and works its trips out again.
Above and below count units whose load lies above or below 0.85 by more than one part in a
billion. Units a year is the sum over the units serving trip ends of one over a unit's years to
consume one normal life, as if each is replaced new when it does. Development grows only the
mixed block at column 2, row 3, and the four units on its kerbs carry it, the most loaded rising
from 0.8500 to 0.9794 over the four rounds; the other 20 fall below their founding load by under
one part in ten thousand, which the probe does not explain. The effect is the pack's
peak-load-aging-raises-saidi, its tier inference. Its doc comment says the pack holds no outage
duration and no customers a unit serves, so the probe stops at units lost, and that the output is
evidence about the engine, never about cities.


Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    civic-infrastructure's peak load aging effect on SAIDI: Increase, tier Inference
    40 transformers, 24 serving trip ends, each rated for 0.85 of rating as founded
    round  dwellings  work floor m²  above  below  least loaded  most loaded  hottest °C  units a year
        0       1560          42500      0      0      0.850000       0.8500        95.5        0.2389
        1       1572          42500      4     20      0.849983       0.8769        97.5        0.2468
        2       1586          44500      8     16      0.849905       0.9653       106.4        0.3176
        3       1601          44500      8     16      0.849885       0.9989       109.9        0.3441
        4       1618          44500      8     16      0.849864       1.0368       114.0        0.3855
        5       1636          46702      8     16      0.849783       1.1396       125.5        0.6725
        6       1656          46702      8     16      0.849760       1.1841       130.7        0.8603
        7       1678          46702      8     16      0.849737       1.2330       136.6        1.1869
    round 8: new floor pays nowhere; nothing grew

Seven rounds grow the city, the most loaded transformer reaching 1.2330 of rating against 1.0770 at
round 5 before.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    civic-infrastructure's peak load aging effect on SAIDI: Increase, tier Inference
    40 transformers, 24 serving trip ends, each rated for 0.85 of rating as founded
    round  dwellings  work floor m²  above  below  least loaded  most loaded  hottest °C  units a year
        0       1560          42500      0      0      0.850000       0.8500        95.5        0.2389
        1       1561          42500      4     20      0.849999       0.8522        95.6        0.2395
        2       1562          42500      4     20      0.849997       0.8545        95.7        0.2401
        3       1563          42500      4     20      0.849996       0.8567        95.9        0.2407
        4       1564          42500      4     20      0.849994       0.8590        96.0        0.2414
        5       1565          42504      8     16      0.849993       0.8613        96.1        0.2421
        6       1566          42514      8     16      0.849991       0.8638        96.2        0.2429
        7       1567          42531      8     16      0.849989       0.8665        96.5        0.2439
        8       1568          42555      8     16      0.849987       0.8695        96.8        0.2450
        9       1569          42585      8     16      0.849985       0.8726        97.1        0.2463
       10       1570          42622      8     16      0.849982       0.8758        97.4        0.2477
       11       1571          42665      8     16      0.849980       0.8793        97.7        0.2493
       12       1572          42714      8     16      0.849977       0.8829        98.1        0.2511

Where the probe ran to the round in which nothing grew, at 10, its twelve rounds now all grow,
about one dwelling each.
