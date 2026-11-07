---
name: city-engine density VKT probe
description: An example that runs rounds of development on the starter city as the viewer's B does and prints, for each, the dwellings, the floor for work, the day's person trips, vehicle-kilometres and kilometres a person trip, beside the sign land-use-activity's pack exports for density on vehicle-miles travelled.
type: report
location:
  - kind: file
    value: crates/game/examples/density-vkt-probe.rs
---

Run with `cargo run --release -p game --example density-vkt-probe`, read at commit b8c9e1f3.
Its output:

    land-use-activity's density effect on VMT: Decrease
    round  dwellings  work floor m²  person trips  vehicle-km  km a person trip  km a vehicle trip
        0       1560          42500         48274      157282             3.258              3.678
        1       1572          42500         48302      157286             3.256              3.677
        2       1586          42500         48335      157291             3.254              3.675
        3       1601          42500         48370      157296             3.252              3.673
        4       1618          42500         48410      157302             3.249              3.671
    round 5: new floor pays nowhere; nothing grew

Each round is a round of development at the gameplay defaults, after which the game sets its
demand again and splits its trips by mode. The day's figures sum Game::travel over the 24
hours, each trip its whole length, its cheapest route on empty streets and its ends' distances
beyond the gates. The sign is the pack's effect density-decreases-vmt, from the node
pathway/density-reduces-vmt.yml, its span "The sign is agreed." and its tier verified. Its doc
comment says the city's land is fixed, so its dwellings and floor for work are its density;
that the pack exports a sign and no magnitude, so nothing is fitted to it; and that the output
is evidence about the engine, never about cities.
