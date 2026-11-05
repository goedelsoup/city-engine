---
name: city-engine commute probe
description: An example that turns the starter city's busiest-hour ITE trips into person trips at NCHRP 758's baseline, splits them by Model 26W over their routes at equilibrium, and counts the vehicles they would drive against ITE.
type: report
location:
  - kind: file
    value: crates/game/examples/commute-probe.rs
---

Run with `cargo run --release -p game --example commute-probe -- [km beyond the gates]`, read
at commit 574bf62 with 0, 2, 5 and 10 km. It routes the busiest hour's ITE trips to user
equilibrium, gives each its cheapest route there, and "turns each origin and destination's
vehicles into person trips at NCHRP 758's baseline, splits those by Model 26W, and counts the
vehicles they would drive, against the ITE trips they came from", for all trips and for those
between homes (ITE 210, 220, 221) and the industrial park (130). "Employment density is swept,
since the corpus does not settle its scale." "That ITE's trips of every purpose are split by a
model of trips to work is the probe's assumption." The level gives no distance to the sites
beyond the gates, "so a trip runs gate to gate unless given kilometres beyond them, added to
every trip and driven at 30 km/h, a probe's speed."

At 17:00 it found 132 origin–destination pairs, routes of 400 to 880 m, 3,850 ITE vehicles an
hour and 3,985 persons. Gate to gate with no employment density, drive alone took 0.545, walk
0.350 and bike 0.074, and the split drove 2,231 vehicles an hour, 0.580 of ITE; at 100
employees a square mile 0.525 of ITE, and at 1,000 drive alone took 0.113 and walk 0.769, 0.140
of ITE. With 2 km beyond the gates the three densities drove 0.828, 0.793 and 0.382 of ITE;
with 5 km 0.923, 0.904 and 0.620; with 10 km 0.956, 0.943 and 0.736, drive alone taking 0.870
with no density. The trips between homes and the industrial park, 1,439 ITE vehicles an hour,
were within 0.006 of all trips' share of ITE in every run.

At 4c1a9b0 the argument is a scale on the level's distances instead of kilometres: "Each trip
also runs from its origin's site to its gate and from its gate to its destination's site, the
distances the level gives, scaled by the argument (0 for gate to gate), at the free speed of
meso's curve with no one else on the road." That speed is 72.0 km/h. Run at scales 0, 1 and 2,
scale 0 printed the same shares as the gate-to-gate run before. At scale 1 trips ran 2.4 to
6.6 km site to site, 3.8 km and 3.2 min by car on average per vehicle. With no employment
density drive alone took 0.803 and walk 0.066, and the split drove 3,371 vehicles an hour, 0.876
of ITE; the trips between homes and the industrial park drove 0.913. At 100 employees a square
mile 0.849 and 0.891, and at 1,000 0.491 and 0.583. At scale 2, 4.4 to 12.6 km and 6.9 km on
average, the three densities drove 0.934, 0.917 and 0.658 of ITE, and the commute trips 0.954,
0.940 and 0.726.

Run at c010e17, with the density in the variable's own unit at 0, 24 and 1,068, the
estimation data's range. At scale 1 the split drove 0.874, 0.868 and 0.460 of ITE, and the
commute trips 0.912, 0.907 and 0.553. Gate to gate it drove 0.576, 0.563 and 0.122, and the
commute trips 0.582, 0.569 and 0.125.

Run at 95a501bc, where the starter city's blocks hold flats, offices and a shopping centre and
the probe reads the city's ends, a block taking the land use of its use with the most
departures and lying at no distance; the commute trips are now those between homes and the
industrial park or the offices (130 and 710). At 17:00 it found 708 origin–destination pairs,
routes of 240 to 960 m, and 4,128 ITE vehicles an hour. At scale 1 "site to site 0.2 to 6.6
km, 3.6 km and 3.9 min by car on average per vehicle", and the split drove 0.861, 0.855 and
0.437 of ITE at the three densities, the commute trips 0.884, 0.878 and 0.500. Gate to gate it
drove 0.572, 0.559 and 0.120, and the commute trips 0.575, 0.562 and 0.122.

Run at 2fce6f36, on the bigger grid's nine blocks and sixteen sites. At 17:00 it found 2,544
origin–destination pairs, routes of 240 to 1,120 m, and 4,404 ITE vehicles an hour, 1,728 of
them commute trips. At scale 1 "site to site 0.2 to 6.8 km, 3.5 km and 4.2 min by car on average
per vehicle", and the split drove 0.853, 0.846 and 0.427 of ITE at the three densities, the
commute trips 0.874, 0.868 and 0.485. Gate to gate it drove 0.597, 0.584 and 0.134, and the
commute trips 0.603, 0.591 and 0.137.
