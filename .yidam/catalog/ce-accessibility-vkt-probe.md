---
name: city-engine accessibility VKT probe
description: An example that prints, for each of a map's blocks with dwellings, the floor-weighted mean free drive time to the other blocks' floor for work and the kilometres a vehicle trip its trips drive on the map, with the slope and rank correlation across the blocks, beside the sign and the elasticity land-use-activity's pack exports for destination accessibility on vehicle-miles travelled.
type: report
location:
  - kind: file
    value: crates/game/examples/accessibility-vkt-probe.rs
---

Run with `cargo run --release -p game --example accessibility-vkt-probe` for the larger city
and `-- starter-city.toml` for the starter city, read at commit 8ee9260e. A block's mean time to
work is the free drive time on the empty streets from its first kerb to each other block's
first, weighted by that block's floor for work. Its trips are the day's vehicle trips leaving
its kerbs as the game splits them, each its cheapest route on the empty streets, counted on
the map alone. The slopes are of the log of the km a vehicle trip on the log of the mean time
to work, across the blocks with dwellings, for all their trips and for those to other blocks
alone. Its output, the larger city's rows cut after the seventh:

    larger-city.toml
    land-use-activity's destination-accessibility-decreases-vmt: Decrease
    block        dwellings  work floor m²  mean time to work s  vehicle trips a day  km a vehicle trip  to blocks alone
    1,1 Whole          120              0                 54.0                  273              1.045            1.031
    2,1 Whole          120              0                 48.0                  268              0.968            0.944
    3,1 Whole          120              0                 42.0                  263              0.915            0.884
    4,1 Whole          120              0                 36.0                  262              0.895            0.862
    5,1 Whole          120              0                 33.1                  264              0.925            0.884
    6,1 Whole          120              0                 36.0                  268              0.984            0.944
    7,1 Whole          120              0                 42.0                  273              1.067            1.031
    ...
    48 blocks with dwellings; slope of log km a vehicle trip on log mean time to work 0.1580, to blocks alone 0.2154; Spearman 0.3813, to blocks alone 0.5245

    starter-city.toml
    land-use-activity's destination-accessibility-decreases-vmt: Decrease
    block        dwellings  work floor m²  mean time to work s  vehicle trips a day  km a vehicle trip  to blocks alone
    1,1 Whole          240              0                 42.0                  410              0.680            0.624
    2,1 Whole          240              0                 36.0                  408              0.658            0.601
    3,1 Whole          240              0                 23.7                  409              0.682            0.624
    1,2 Whole          240              0                 38.8                  409              0.653            0.601
    1,3 Whole          240              0                 42.0                  411              0.673            0.620
    2,3 Whole          120          10000                 37.9                  649              0.646            0.600
    3,3 Whole          240              0                 20.8                  411              0.675            0.622
    7 blocks with dwellings; slope of log km a vehicle trip on log mean time to work -0.0315, to blocks alone -0.0283; Spearman -0.1802, to blocks alone -0.1802

On the larger city the 48 blocks with dwellings give a slope of 0.1580, and 0.2154 for their
trips to other blocks, with Spearman correlations 0.3813 and 0.5245. On the starter city the 7
blocks give −0.0315 and −0.0283, and Spearman −0.1802 for both. The probe's doc comment says the
slopes compare blocks of one city and are not a household's elasticity, that the gates' trips
do not depend on where work lies, and that the pack exports a sign and no magnitude, so
nothing is fitted to it.

Re-read at 42b63e84, after the re-pin at land-use-activity d1f781c. Beside the sign it now prints the
pack's elasticity, −0.2 at verified, labelled as the corpus's, against job accessibility by
auto. On the larger city the slope of log km a vehicle trip on log mean time to work is 0.1580,
0.2154 to blocks alone, Spearman 0.3813 and 0.5245. Its doc comment says the slopes are against
time to work, which falls as access to it rises, so their sign runs the other way to the pack's
elasticity, and that nothing is fitted to it.
