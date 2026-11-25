---
name: city-engine braking-peak probe
description: An example that finds a run's hardest asked braking under a heavy driver and prints the car asked it and the vehicle ahead step by step around it, or censuses every vehicle the lens puts on a lane's start against the vehicle routed in behind it, under each heavy driver.
type: report
location:
  - kind: file
    value: crates/game/examples/braking-peak-probe.rs
---

Run with `cargo run --release -p game --example braking-peak-probe -- [driver A-F | census]
[minutes] [before s] [after s]`, read at commit dcfcfce8. The trace mode drives the starter city
from hour 17 with the game's heavy share of trip ends and its walkers, as the merge probe does,
twice under one driver. The first pass finds the step whose MicroSim::hardest_asked is largest
and the vehicle nearest ahead then. The second prints both, step by step, from `before` to
`after` seconds around it, with the line ahead's state (amber apart from red, which the merge
probe's label does not keep), the line each has decided to stop at, the lane changes, let-ins and
fall-ins naming either, and each step's hardest ask by term. Within 0.15 s of the peak it prints
every vehicle on the car's link or the lanes after it. The census mode reads drivers A–F. An
insert is a new vehicle with no lane it came from and s within one step's travel of its lane's
start. Its followers are the vehicles on a lane before it, the frame before, whose route goes on
into its lane. For each it gives the IDM's ask of the follower with the new vehicle as leader,
what closing evenly within the gap less s0 needs, whether the new vehicle changed lane in the
step, whether the follower was stopping at its own line, and the engine's hardest ask that step.

Under the simulator's heavy rule (driver C, T × 1.1, a × 0.8, 10 m), 20 minutes, the run's hardest
ask is 115.10 m/s² by the Leader term at t 984.05 s. Car 1188 was on lane 115 (link 41, 120 m),
10.308 m from its end at 16.093 m/s, with no line decided. The line had turned amber at 984.00.
The lens put car 1209 onto s = 0 of lane 31, lane 115's successor, at 13.95 m/s, and its rear was
5.308 m ahead of 1188's front, the measure the ask read. 1188 fell to 10.34 m/s in that step and
followed 1209 at about 10.3 m/s through the amber. In the same step the lens put 1213 onto lane
117 of link 41; lane 31 held four queued vehicles further on, one heavy, and an across leader at
84 m.

The census, 20 minutes from hour 17:

    driver                                       inserts w/ foll     >4     >8   >100 asked max      gap        v   v new even need
    A game: car set, 12 m, v0 x 0.667                183      22      3      1      1    436.52    0.278    1.922  16.056     0.000
    B errata freeway column, 12 m                    199      38      2      0      0      6.81    4.451    3.967   3.943     0.000
    C simulator rule: T x 1.1, a x 0.8, 10 m         178      32      3      1      1    114.65    5.308   16.093  13.950     0.987
    D car set with T 2 s, 12 m                       182      40      2      0      0      6.81    4.451    3.967   3.943     0.000
    E semitrailer: column, 19.8 m, a 0.57            194      37      2      0      0      6.81    4.451    3.967   3.943     0.000
    F game's driving, 19.8 m                         186      20      3      1      1    436.52    0.278    1.922  16.056     0.000

Under A and F the 436.52 is the census's reckoning, not the engine's. The new vehicle changed
lane in the step that moved it, and the follower 0.278 m behind was stopping at its own line, so
the lane change read it as held and the engine asked it its line's term. The step's hardest ask
was another vehicle's. Under C the ask is the engine's own, 115.10 as hardest_asked logged it,
against the census's 114.65 from the frame before. No other insert under any driver asks a
follower over 8 m/s². A probe; output is evidence about the engine, never about cities.
