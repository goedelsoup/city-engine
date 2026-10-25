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
