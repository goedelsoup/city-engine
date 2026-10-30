---
name: city-engine close probe
description: An example that runs the starter city on the lens and puts each pair of micro vehicles found closer than the follower's s0 down to what happened to the pair just before.
type: report
location:
  - kind: file
    value: crates/game/examples/close-probe.rs
---

Run with `cargo run --release -p game --example close-probe -- [minutes]`. "An episode is a
follower and leader micro finds closer than the follower's s0 at the start of consecutive
steps. Each is put down to what last happened to the pair within `WINDOW` s before it began:
the follower changed lane in behind the leader, the leader changed lane in front of it, the
leader came onto the follower's lane from a lane other than the follower's own at a lane's end,
the leader is on a lane ahead of the follower's, or none of those." WINDOW is 5 s and DEEP,
how far inside s0 a pair must come to be listed, 0.01 m. "A probe; output is evidence about
the engine, never about cities." It reads micro's close_gaps record, sim-core at 73b90df.

At 62ab46f, over 10 minutes: "10 min: smallest gap 2.65 m, 689 lane changes (411 for routes)".
Over 60 minutes: "60 min: smallest gap 2.42 m, 4885 lane changes (2632 for routes)";
"follower changed lane in behind: 37 episodes, 5600 steps, least 2.4236 m, follower at 1.28 m/s
as it began", "leader changed lane in front: 2 episodes, 3 steps, least 2.6275 m", "leader came
on from another lane at a lane's end: 0 episodes", "leader on a lane ahead: 4 episodes, 477
steps, least 2.4456 m, follower at 0.00 m/s as it began", "none of those: following: 5312
episodes, 2444325 steps, least 2.9824 m, follower at 0.00 m/s as it began"; "21 pairs more than
0.01 m inside s0", "of those pairs: follower changed lane in behind 15, leader changed lane in
front 2, leader came on from another lane at a lane's end 0, leader on a lane ahead 4, none of
those: following 0", "of the follower's changes, 10 for its route, 5 by MOBIL alone, 0 untold".
The closest: "1210 behind 1189 from 1624.7 s: 2.424 m, at 0.00 and 5.24 m/s, follower changed
lane in behind, for its route"; "634 behind 599 from 812.9 s: 2.446 m, at 0.00 and 5.41 m/s,
leader on a lane ahead"; "1083 behind 1095 from 1367.5 s: 2.490 m, at 0.00 and 0.58 m/s,
follower changed lane in behind, by MOBIL alone".

On sim-core at 73b90df, a trial, uncommitted: in MicroSim::change_lanes the room check, that
"neither neighbour may overlap it", was swapped for one asking s0 of room:
`new_leader.is_some_and(|j| self.vehicles[j].s - veh.s - self.vehicles[j].driver.length < veh.driver.s0)`,
`|| new_follower.is_some_and(|j| veh.s - self.vehicles[j].s - veh.driver.length < self.vehicles[j].driver.s0)`,
`|| across.iter().any(|&(j, gap)| gap < self.vehicles[j].driver.s0)`, in place of `<= 0.0` on
each. Over 60 minutes: "60 min: smallest gap 2.45 m, 4779 lane changes (2666 for routes)",
"follower changed lane in behind: 11 episodes, 2321 steps, least 2.9824 m", "leader changed lane
in front: 0 episodes", "leader on a lane ahead: 1 episodes, 2 steps, least 2.4456 m", "1 pairs
more than 0.01 m inside s0", that one "634 behind 599 from 812.9 s: 2.446 m, at 0.00 and 5.41
m/s, leader on a lane ahead".
