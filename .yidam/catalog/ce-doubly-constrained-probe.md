---
name: city-engine doubly constrained probe
description: An example that settles the starter city, and the city after a hundred rounds of development as played, under the game's gravity model singly and doubly constrained, printing each end's trips sent and drawn in the busiest hour, the feedback's passes and the Fratar balancing's, the mean drive between blocks, the trips to the gates and the busiest hour's assignment.
type: report
location:
  - kind: file
    value: crates/game/examples/doubly-constrained-probe.rs
---

Run with `cargo run --release -p game --example doubly-constrained-probe`, read at commit
6bd194d6. Both forms read NCHRP 365's gamma friction factor for home-based work from the pack
travel-demand is pinned at, b4522b0, through binding::game_trip_distribution; the doubly
constrained one is play's MacroDefaults with TripDistribution::doubly set, so game::city_trips
balances the gravity model's table by sim_core::trips::balance, to what each end's links draw,
until none misses by more than trip-distribution-feedback's share or for BALANCING_PASSES. Each
form settles its own city through game::settled_in, the trips unsplit by mode, and its busiest
hour is assigned as play's settle assigns it. Its output, the gates' sixteen rows left out of
each table:

    gravity model table-14/hbw at b -0.02 c -0.002050/s; feedback settled below 0.001 of the trips; play's form singly constrained
    == starting city
    busiest hour 17:00 both ways; Fratar balancing took 1 of at most 100 passes, misfit 3.39e-5 of an end link's draw
             end    sent/h  singly drew  of sent  doubly drew  of sent
          (1, 1)      51.2         53.2   1.0388         51.2   1.0000
          (2, 1)      51.2         53.3   1.0403         51.2   1.0000
          (3, 1)      51.2         53.2   1.0388         51.2   1.0000
          (1, 2)      51.2         53.3   1.0407         51.2   1.0000
          (2, 2)     157.8        160.7   1.0179        157.8   1.0000
          (3, 2)      57.8         60.0   1.0392         57.8   1.0000
          (1, 3)      51.2         53.2   1.0392         51.2   1.0000
          (2, 3)      83.4         86.1   1.0331         83.4   1.0000
          (3, 3)      51.2         53.2   1.0392         51.2   1.0000
        form  passes   drawn/sent range  mean drive min   to gates/h      veh-h     veh-km   rel gap
      singly       2   0.9893–1.0407              0.611       3830.0      145.6     3290.5    9.2e-5
      doubly       2   1.0000–1.0000              0.610       3850.0      145.7     3292.5    1.0e-4
    doubly against singly: mean drive -0.09%, to the gates +0.52%, vehicle-hours +0.03%, vehicle-kilometres +0.06%
    == after 100 rounds of development as played
    busiest hour 17:00 both ways; Fratar balancing took 1 of at most 100 passes, misfit 2.21e-5 of an end link's draw
             end    sent/h  singly drew  of sent  doubly drew  of sent
          (1, 1)      86.6         88.8   1.0251         86.6   1.0000
          (2, 1)      92.0         94.5   1.0275         92.0   1.0000
          (3, 1)      84.3         86.5   1.0259         84.3   1.0000
          (1, 2)      94.7         97.4   1.0280         94.7   1.0000
          (2, 2)     199.3        201.0   1.0085        199.4   1.0000
          (3, 2)     128.0        130.7   1.0210        128.0   1.0000
          (1, 3)      86.8         89.1   1.0264         86.8   1.0000
          (2, 3)     209.2        209.7   1.0028        209.2   1.0000
          (3, 3)      84.3         86.6   1.0272         84.3   1.0000
        form  passes   drawn/sent range  mean drive min   to gates/h      veh-h     veh-km   rel gap
      singly       2   0.9901–1.0280              0.624       3830.9      159.9     3551.0    8.6e-5
      doubly       2   1.0000–1.0000              0.624       3850.0      159.9     3552.8    8.3e-5
    doubly against singly: mean drive -0.07%, to the gates +0.50%, vehicle-hours +0.02%, vehicle-kilometres +0.05%

What it reads: singly constrained, as play runs, every block draws more than it sends in the
busiest hour, 1.8% to 4.1% on the starter city and 0.3% to 2.8% after development, the busiest
blocks least, and the gates draw from 1.1% less to 0.2% more. Balanced, every end draws what it
sends, one Fratar pass reaching within 3.4e-5, and the feedback settles in two passes either
way. The blocks are under a minute apart, so the friction factor barely sorts them: the mean
drive between blocks moves 0.07% to 0.09%, the trips to the gates rise 0.5%, and the busiest
hour's vehicle-hours and vehicle-kilometres move less than 0.1% on both cities. On this
lattice the form NCHRP 365 describes changes what each end draws by a few percent and almost
nothing the streets carry. The figures are evidence about the engine, never about cities.
