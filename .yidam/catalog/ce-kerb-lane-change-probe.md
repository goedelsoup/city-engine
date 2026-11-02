---
name: city-engine kerb-lane-change probe
description: An example that counts the seconds micro's straight-on vehicles stand in a kerb lane on its green behind a standing right-turner, by why MOBIL kept each in its lane or did not weigh the lane beside it, and by its turn at the next link's end.
type: report
location:
  - kind: file
    value: crates/game/examples/kerb-lane-change-probe.rs
---

Run with `cargo run --release -p game --example kerb-lane-change-probe -- [minutes]`, read at
commit fdd8954. "Each step, each vehicle on a link from a gate to a signal or between signals that
goes straight on over the link's end, stands, below 0.1 m/s, in the link's kerb lane while that
lane's line is green, with a standing vehicle ahead of it in the lane that turns right there, is
counted. Its second is named by the lane beside it: whether that lane is on its course, leading on
to the link its route takes next onto a lane there that leads on to the link after, as micro's lane
changes read a course; whether no vehicle there overlaps it; and why it kept its lane, as micro's
log gives MOBIL's reason, or that MOBIL did not weigh the lane. Each second is also named by how
the vehicle turns at the end of the next link." It also prints the lane changes straight-on
vehicles made out of a kerb lane into a signal, and the lanes each lane of the three links with
the most such seconds leads to. The game sets MOBIL's symmetric rules with lane changes for the
route, and micro never weighs a lane farther off a vehicle's course than its own.

At fdd8954, on the game's defaults with walkers, over 60 minutes:

| | from a gate to a signal | between signals |
|---|---|---|
| seconds standing so | 5878 | 5584 |
| vehicles that stood so, of those leaving straight on | 266 of 1476 | 306 of 2944 |
| seconds each that stood | 22.10 | 18.25 |
| lane beside off course, not weighed | 5843 | 5326 |
| on course, no room | 26 | 198 |
| on course, new follower past b_safe | 4 | 27 |
| on course, safe, incentive not above 0 | 4 | 33 |
| median incentive there, m/s² | −0.756 | −0.101 |
| no vehicle beside overlapping it | 5525 | 5213 |
| turning right at the next link's end | 5843 | 5326 |
| straight on there | 35 | 37 |
| leaving the lens there | 0 | 220 |
| straight-on changes out of a kerb lane, by incentive / for the route | 223 / 0 | 755 / 103 |

The links with the most such seconds were 4 (2118 s), 41 (1616), 21 (1344), 1 (1009), 40 (993),
24 (861), 29 (720) and 44 (501). On links 4, 41 and 21 the kerb lane leads to the next link's
kerb lane, straight on, and to a kerb lane to the right; lane 1 leads only to the next link's
lanes 1 and 2; lane 2 only to a lane to the left.

Its output is evidence about the engine, never about cities.
