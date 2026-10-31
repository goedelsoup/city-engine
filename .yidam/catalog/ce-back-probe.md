---
name: city-engine back probe
description: An example that runs the starter city on the lens and splits each micro lane change that went back to the lane left within 10 s by how its two changes were made and what the vehicles around it did.
type: report
location:
  - kind: file
    value: crates/game/examples/back-probe.rs
---

Run with `cargo run --release -p game --example back-probe -- [minutes]`. "Each change is taken
from micro's own record, with whether it was made for the vehicle's route or by MOBIL's
incentive. Each reversal is split by how its two changes were made, by whether the vehicle's
route beyond its link changed between them, and by whether each lane's line was green as it
was taken, and by whether the vehicle that had been behind it in the lane it left changed into
the lane it took before it went back, and how". A reversal is a change whose lanes are the
vehicle's last change's, swapped, within 10 s. "A probe; output is evidence about the engine,
never about cities." It reads micro's changed_lanes record, sim-core at 3e87e5c. It counts
from the record all 4885 changes micro's log holds over the hour, where the churn probe, which
compares each vehicle's lane step to step, sees 4778, so the two probes' reversals differ: 237
here against the churn probe's 227.

At ec2a911, over 60 minutes: "60 min: 4885 lane changes, 2632 for routes; 237 went back within
10 s". By kind, each line ending with how many first changed within 10 s of coming on to micro
and how many went back with the same vehicles ahead in each lane as when they left:
"MOBIL into a lane green, then MOBIL into a lane green; none behind: 111, the median after
0.75 s; 3 …; 104 with the same vehicles ahead"; "… green, then … green; the one behind followed
by MOBIL: 4, the median after 1.95 s; 0 …; 4 …"; "… green, then … green; the one behind stayed:
13, the median after 5.70 s; 0 …; 0 …"; "MOBIL into a lane not green, then MOBIL into a lane
green; none behind: 3, the median after 8.55 s; 3 …; 1 …"; "… not green, then … not green; none
behind: 49, the median after 2.65 s; 6 …; 48 …"; "… not green, then … not green; the one behind
followed for its route: 47, the median after 0.30 s; 0 …; 47 …"; "… not green, then … not
green; the one behind stayed: 10, the median after 5.20 s; 0 …; 9 …". No reversal had a change
for the route in it, and none a route that changed beyond the link between its two changes.
The quickest, each 0.10 s: "432 after 0.10 s at 548.1 s: MOBIL 70->69 at 14.66 m/s, nothing
ahead; MOBIL back at 14.62 m/s, nothing ahead; the one behind followed for its route", and
eleven more, ten of them "the one behind followed for its route". Over 10 minutes: "10 min: 689
lane changes, 411 for routes; 26 went back within 10 s", 4 of them "the one behind followed for
its route".

On sim-core at 3e87e5c, the terms of MOBIL's incentive were printed for vehicles 22, 28, 49,
230, 432 and 447 near their reversals, uncommitted. Vehicle 432 at 548.00 s in lane 70: "a_c_new
-0.328 judged_c -0.328 gain_n 0.000 gain_o 0.340 inc 0.070 nf None of Some(447)", and it moved
to 69; at 548.05 s vehicle 447 moved from 70 to 69 "urged true"; at 548.10 s 432, in 69: "gain_o
0.336 inc 0.068 nf None of Some(447)", and it moved back to 70. Vehicle 22, standing 3.0 m from
its line, did the same at 67.25 s and 67.35 s around vehicle 49, which moved for its route at
67.30 s. Vehicle 230 at 304.75 s moved from 97 to 98 by "a_c_new 3.146 judged_c 3.009 … inc
0.038", 30.3 m behind a vehicle at 12.18 m/s, from behind one 15 m ahead at 14.00 m/s, and at
305.25 s moved back by "inc 0.003", with no follower in either lane.

A trial on sim-core at 3e87e5c, uncommitted: in MicroSim::change_lanes, a vehicle's old
follower was left out of its incentive if the follower's route would move it into the target
lane, `let follower_bound = old_follower.is_some_and(|j| { let f = &self.vehicles[j]; let fc =
self.course(&f.route, f.leg, f.lane); self.for_route && Self::off_course(fc,
self.graph.lane(target).index) < Self::off_course(fc, self.graph.lane(f.lane).index) });`, with
`if let Some(j) = old_follower.filter(|_| !follower_bound)` in place of `if let Some(j) =
old_follower`. Over 60 minutes: "60 min: 4786 lane changes, 2632 for routes; 184 went back
within 10 s", with no reversal of "the one behind followed for its route" and "the one behind
stayed" down from 10 to 4 among lanes not green; every other kind as committed. The turns probe
gave "lane changes 3111, for routes 1768, missed turns 17; micro's turns differ from meso's by
0.047" against 3195 committed, and every other line of it the same; the headless run's last
four lines over 10 minutes but its timing, and the walk probe's last four over 60, were the same
as committed to the last digit.

At 42c5766 the probe takes SEED, drawing the lens's routes from that seed rather than the
game's, with the game's walkers; seed 1 printed what the game's own run prints over 10 minutes,
on sim-core as at d65ebc7: "10 min: 689 lane changes, 411 for routes; 26 went back within 10 s".
Over 60 minutes with SEED 1 to 12 the first lines gave 237, 216, 237, 223, 255, 248, 253, 243,
233, 243, 250 and 228 reversals, 2,866 in all, every one "MOBIL …, then MOBIL …". Five, at seeds
6, 7, 8 and 10, were split as "route changed". On them an uncommitted copy of the probe printed
the vehicle's onward links at each change, and an uncommitted example printed its lane, leg and
path each step: seed 10's vehicle 1311 at "1905.75 lane 39@14 s 119.9/120.0 … leg 3" after
"change 40->39", then at "1905.80 lane 43@15 s 0.1/200.0 v 3.61 leg 4" with "change 39->40" in
the same step, and the other four likewise left their link in the step of their second change,
3.1 m or less from the lane's end. The probe had read such a change from where the vehicle
ended the step, a leg on; at 198c4ab it reads it as on the lane taken, past that lane's end.
Then no reversal at any seed was "route changed"; seeds 1 to 5, 9, 11 and 12 printed as before,
and the five went to the kinds without, seed 10's 1311 now "MOBIL back at 3.61 m/s, nothing
ahead". Summed over the twelve at 198c4ab: "MOBIL into a lane green, then MOBIL into a lane
green; none behind" 1,404 (102 to 131 a seed, medians 0.60 to 0.75 s); "MOBIL into a lane not
green, then MOBIL into a lane not green; the one behind followed for its route" 595 (41 to 57,
medians 0.25 to 0.30 s, every one with the same vehicles ahead) and the same into lanes green 17
(0 to 3); not green, none behind, 512 (33 to 50, medians 1.90 to 2.90 s); not green, "the one
behind stayed", 174; green, "the one behind stayed", 122 (medians 5.00 to 5.80 s); and 47 of
four other kinds. 2,614 of the 2,866 went back "with the same vehicles ahead".
