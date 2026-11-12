---
name: city-engine density VKT probe
description: An example that runs rounds of development on a map as the viewer's B does and prints, for each, the dwellings, the floor for work, the day's person trips, vehicle-kilometres, kilometres a person trip and a vehicle trip, and the blocks' trips' vehicle-kilometres and those a dwelling, with arc elasticities against the dwellings, beside the sign and the two elasticities land-use-activity's pack exports for density on vehicle-miles travelled.
type: report
location:
  - kind: file
    value: crates/game/examples/density-vkt-probe.rs
---

Run with `cargo run --release -p game --example density-vkt-probe` for the starter city and
`-- 8 larger-city.toml` for the larger city, read at commit 0c4e66d6. Its output:

    starter-city.toml
    land-use-activity's density effect on VMT: Decrease
    round  dwellings  work floor m²  person trips  vehicle-km  km a person trip  km a vehicle trip  blocks' vehicle-km  a dwelling
        0       1560          42500         48274      157142             3.255              3.682               21763      13.950
        1       1572          42500         48302      157145             3.253              3.680               21843      13.895
        2       1586          42500         48335      157149             3.251              3.678               21937      13.831
        3       1601          44500         48490      157168             3.241              3.670               22395      13.988
        4       1618          44500         48529      157173             3.239              3.668               22508      13.911
        5       1636          44500         48571      157178             3.236              3.666               22628      13.831
        6       1656          46702         48750      157202             3.225              3.657               23152      13.981
    round 7: new floor pays nowhere; nothing grew
    arc elasticities against dwellings: -0.1577 a person trip, -0.1116 a vehicle trip, 0.0363 the blocks' a dwelling

    larger-city.toml
    land-use-activity's density effect on VMT: Decrease
    round  dwellings  work floor m²  person trips  vehicle-km  km a person trip  km a vehicle trip  blocks' vehicle-km  a dwelling
        0       7680         115000         39366       54240             1.378              2.013               44389       5.780
        1       7776         115000         39592       54312             1.372              2.007               44518       5.725
        2       7888         115000         39855       54396             1.365              2.000               44669       5.663
        3       8008         115000         40136       54486             1.358              1.992               44829       5.598
        4       8076         115000         40296       54535             1.353              1.988               44917       5.562
        5       8144         123000         40939       54745             1.337              1.971               45292       5.561
        6       8264         123000         41275       54882             1.330              1.963               45509       5.507
        7       8432         123000         41780       55124             1.319              1.951               45867       5.440
    round 8: new floor pays nowhere; nothing grew
    arc elasticities against dwellings: -0.4639 a person trip, -0.3347 a vehicle trip, -0.6491 the blocks' a dwelling

Each round is a round of development at the gameplay defaults, founded on the map it runs on,
after which the game sets its demand again and splits its trips by mode. The day's figures sum
Game::travel over the 24 hours, each trip its whole length, its cheapest route on empty streets
and its ends' distances beyond the gates; the blocks' vehicle-km are Travel's block_driving, the
trips with an end on a block. The arc elasticities run from the first round to the last. The
sign is the pack's effect density-decreases-vmt, from the node pathway/density-reduces-vmt.yml,
its span "The sign is agreed." and its tier verified. Its doc comment says the city's land is
fixed, so its dwellings and floor for work are its density; that the first two elasticities
average the gates' trips, which do not grow, with the blocks'; that the third counts trips to
and from the blocks' floor for work, which grows too, and to and from the sites, which do not;
that the pack exports a sign and no magnitude, so nothing is fitted to it; and that the output
is evidence about the engine, never about cities.
Read before at b8c9e1f3, on the starter city alone, when its four rounds grew its dwellings
from 1560 to 1618 and its kilometres a person trip fell from 3.258 to 3.249.

Re-read at 42b63e84, after the re-pin at land-use-activity d1f781c. Under the sign it now prints the
pack's two density elasticities, labelled as the corpus's with their tier and basis,
density-decreases-vmt-ewing-cervero-2010 at −0.04 and density-decreases-vmt-stevens-2017 at
−0.22, both verified. Its rounds and arc elasticities on the starter city are unchanged, −0.1577
a person trip, −0.1116 a vehicle trip and 0.0363 the blocks' a dwelling. Its doc comment says the
corpus holds neither as governing, so the probe prints both and chooses neither, that each is a
household's vehicle-miles against its surroundings' density, that none of the engine's three is
that, and that nothing is fitted.

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    starter-city.toml
    land-use-activity's density effect on VMT: Decrease
      density-decreases-vmt-ewing-cervero-2010: elasticity -0.04 (Verified), the corpus's, elasticity of household or individual VMT with respect to household/population density; weighted average of 9 studies, 1 controlling for self-selection (Ewing and Cervero 2010, Table 3)
      density-decreases-vmt-stevens-2017: elasticity -0.22 (Verified), the corpus's, elasticity of household or individual VMT with respect to household/population density; meta-regression controlling for self-selection and publication bias (Stevens 2017, as reprinted in Ewing and Cervero 2017, Table 1, column D)
    round  dwellings  work floor m²  person trips  vehicle-km  km a person trip  km a vehicle trip  blocks' vehicle-km  a dwelling
        0       1560          42500         48270      157146             3.256              3.682               21658      13.883
        1       1572          42500         48298      157149             3.254              3.681               21738      13.828
        2       1586          44500         48450      157168             3.244              3.673               22187      13.989
        3       1601          44500         48485      157172             3.242              3.671               22287      13.920
        4       1618          44500         48524      157177             3.239              3.669               22400      13.844
        5       1636          46702         48698      157200             3.228              3.660               22908      14.002
        6       1656          46702         48744      157207             3.225              3.658               23041      13.913
        7       1678          46702         48796      157214             3.222              3.655               23187      13.818
    round 8: new floor pays nowhere; nothing grew
    arc elasticities against dwellings: -0.1427 a person trip, -0.1009 a vehicle trip, -0.0645 the blocks' a dwelling

The figures that move are those the quantitative city's prices or the development they drive
reach.

Read again at 9ab98070 on larger-city.toml, run with 8 rounds and the map as arguments. Its output:

    larger-city.toml
    land-use-activity's density effect on VMT: Decrease
      density-decreases-vmt-ewing-cervero-2010: elasticity -0.04 (Verified), the corpus's, elasticity of household or individual VMT with respect to household/population density; weighted average of 9 studies, 1 controlling for self-selection (Ewing and Cervero 2010, Table 3)
      density-decreases-vmt-stevens-2017: elasticity -0.22 (Verified), the corpus's, elasticity of household or individual VMT with respect to household/population density; meta-regression controlling for self-selection and publication bias (Stevens 2017, as reprinted in Ewing and Cervero 2017, Table 1, column D)
    round  dwellings  work floor m²  person trips  vehicle-km  km a person trip  km a vehicle trip  blocks' vehicle-km  a dwelling
        0       7680         115000         39347       54225             1.378              2.014               44333       5.772
        1       7776         115000         39573       54297             1.372              2.008               44463       5.718
        2       7888         115000         39836       54381             1.365              2.000               44615       5.656
        3       8008         115000         40117       54472             1.358              1.993               44776       5.591
        4       8076         115000         40277       54520             1.354              1.988               44865       5.555
        5       8144         123000         40918       54730             1.338              1.972               45237       5.555
        6       8336         123000         41507       55007             1.325              1.958               45654       5.477
    round 7: new floor pays nowhere; nothing grew
    arc elasticities against dwellings: -0.4772 a person trip, -0.3436 a vehicle trip, -0.6418 the blocks' a dwelling

The larger city grows from 7680 dwellings to 8336 over six rounds, against 8432 before.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    starter-city.toml
    land-use-activity's density effect on VMT: Decrease
      density-decreases-vmt-ewing-cervero-2010: elasticity -0.04 (Verified), the corpus's, elasticity of household or individual VMT with respect to household/population density; weighted average of 9 studies, 1 controlling for self-selection (Ewing and Cervero 2010, Table 3)
      density-decreases-vmt-stevens-2017: elasticity -0.22 (Verified), the corpus's, elasticity of household or individual VMT with respect to household/population density; meta-regression controlling for self-selection and publication bias (Stevens 2017, as reprinted in Ewing and Cervero 2017, Table 1, column D)
    round  dwellings  work floor m²  person trips  vehicle-km  km a person trip  km a vehicle trip  blocks' vehicle-km  a dwelling
        0       1560          42500         46671      155432             3.330              3.689               21257      13.626
        1       1561          42500         46673      155432             3.330              3.689               21263      13.622
        2       1562          42500         46675      155432             3.330              3.689               21270      13.617
        3       1563          42500         46678      155432             3.330              3.689               21276      13.613
        4       1564          42500         46680      155432             3.330              3.689               21283      13.608
        5       1565          42504         46682      155433             3.330              3.689               21290      13.604
        6       1566          42514         46685      155433             3.329              3.689               21299      13.601
        7       1567          42531         46688      155433             3.329              3.688               21308      13.598
        8       1568          42555         46692      155433             3.329              3.688               21319      13.596
        9       1569          42585         46696      155434             3.329              3.688               21331      13.595
       10       1570          42622         46700      155434             3.328              3.688               21344      13.595
       11       1571          42665         46705      155435             3.328              3.688               21358      13.595
       12       1572          42714         46710      155435             3.328              3.687               21373      13.596
    arc elasticities against dwellings: -0.1062 a person trip, -0.0733 a vehicle trip, -0.2896 the blocks' a dwelling

Where the probe ran to the round in which nothing grew, at 10, its twelve rounds now all grow,
about one dwelling each.
