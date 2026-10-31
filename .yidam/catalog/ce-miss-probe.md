---
name: city-engine miss probe
description: An example that runs the starter city on the lens and splits each turn a micro vehicle missed by how it came on to the link it missed from, what stood on the lane it needed there, and why micro kept it from that lane, there and on the link before.
type: report
location:
  - kind: file
    value: crates/game/examples/miss-probe.rs
---

Run with `cargo run --release -p game --example miss-probe -- [minutes]`. "A vehicle misses its
turn when it crosses from a link on to one its route did not take next. A lane is on course as
micro finds it: it leads to the route's next lane, or to a lane of that lane's link that leads
on to the link after." "A probe; output is evidence about the engine, never about cities." It
reads micro's changed_lanes and kept_lanes records, sim-core at 3e87e5c, and runs from the
game's start at 07:00, where the turns probe starts at the city's busiest hour.

At ca4d65d, over 60 minutes: "60 min: micro logged 52 missed turns; the probe saw 52 of them
cross on to a link in micro"; "came on to a link off course otherwise, and made it: 848"; "came
on to a link off course by a left turn, and made it: 1173"; "came on to a link off course
otherwise, and missed its turn: 23"; "came on to a link off course by a left turn, and missed
its turn: 29". By how each came on to the link it missed from: "came on left, missed a left
turn, 1 lanes off: 1"; "came on left, missed a right turn, 1 lanes off: 28"; "came on new to
micro, missed a right turn, 1 lanes off: 1"; "came on right, missed a left turn, 2 lanes off:
3"; "came on straight, missed a right turn, 1 lanes off: 19". By whether it stood: "never
stood; none stood beside, its line green: 1, the median most 0 and at 19.99 m/s"; "never stood;
vehicles stood beside, its line green: 18, the median most 5 and at 19.79 m/s"; "stood;
vehicles stood beside, its line not green: 33, the median most 6 and at 3.32 m/s". By why: "came
on off course; off course on the link before from the start of its plan: 37; steps kept from a
lane nearer its course there: a neighbour had moved 4, no room 22378, own braking 2804, the new
follower's braking 119; on the link before: no room 1984, own braking 1132, braking across the
junction 10"; "came on off course; on course on the link before: 14; steps kept from a lane
nearer its course there: no room 9713, own braking 1312, the new follower's braking 200; on the
link before: none"; "came on to micro on the link off course: 1 …". Every link a miss was made
from is 120 m with 3 lanes. Two of them: "161 to link 43: link 42 (120 m, 3 lanes) from 250.9 s,
came on off course: off course by 1 at 250.9 s 119.9 m short; 0 for its route; kept: no room 43,
own braking 81; next Some(19) on lane Some(0), after None; last at 19.80 m/s 0.5 m short", the
link before "link 41 … off course by 1 at 240.8 s 119.9 m short; 0 for its route; kept: no room
141, own braking 59"; and "294 to link 15: link 14 (120 m, 3 lanes) from 409.7 s, came on off
course: off course by 1 … kept: no room 1006, own braking 116; next Some(26) on lane Some(0),
after Some(23); last at 3.32 m/s 0.1 m short". Over 10 minutes: "10 min: micro logged 3 missed
turns", two of them never standing beside vehicles standing on green, one standing.

Traced on sim-core at 3e87e5c, uncommitted, by printing each step's lane, position, speed and path
of chosen vehicles and the lanes micro kept them from with what was in them. The starter city's
lanes as the graph connects them, for link 14: "lane 39:14/0 -> 42:15/0 72:26/0", "lane 40:14/1
-> 43:15/1", "lane 41:14/2 -> 84:30/1"; for link 26: "lane 72:26/0 -> 75:27/0 47:17/0", "lane
73:26/1 -> 76:27/1", "lane 74:26/2 -> 65:23/1"; for link 38: "lane 107:38/2 -> 7:2/1"; for
link 2: "lane 6:2/0 -> 9:3/0 130:47/0", "lane 7:2/1 -> 10:3/1". So a left turn lands on a
link's middle lane, and a right turn leaves from its kerb lane. Vehicle 294's path on link 33
was "93:33/2 40:14/1 72:26/0 65:23/1"; it stood at link 14's red line in lane 40 from about
425 s to 464 s and crossed into lane 43 of link 15 at 465.80 s at 3.42 m/s. Vehicle 161 in lane
114 of link 41 at 241 to 251 s was kept from kerb lane 113, its line green throughout, by
"NoRoom" and from 247.25 s "OwnBraking", with vehicles 144 and 153 in it slowing to a stand
ahead of it, then on link 42 kept from lane 116 by "OwnBraking" and "NoRoom" beside four
and then five vehicles standing there on green, at 15 to 18 m/s.

At 48c7089 the probe takes START, an hour of the day to start the city at, and NOWALK, which
runs it without walkers, as the turns probe does; with neither it prints as at ca4d65d. Over 60
minutes: from 07:00 without walkers "60 min: micro logged 17 missed turns", "never stood; none
stood beside, its line green: 8 …", "stood; vehicles stood beside, its line not green: 9, the
median most 3 and at 3.32 m/s"; from 17:00 with walkers "60 min: micro logged 135 missed
turns", "never stood; vehicles stood beside, its line green: 38, the median most 6 and at 19.70
m/s", "stood; vehicles stood beside, its line not green: 91, the median most 8 and at 3.32
m/s", and 3, 1 and 2 more of other kinds, with "came on off course; on course on the link
before: 52" and "came on to micro on the link off course: 19"; from 17:00 without walkers "60
min: micro logged 43 missed turns", "never stood; none stood beside, its line green: 16 …",
"stood; vehicles stood beside, its line not green: 27, the median most 6 and at 3.32 m/s". From
17:00 without walkers over 30 minutes: "30 min: micro logged 17 missed turns". Without walkers
no miss passed vehicles standing beside it on green.

Until 15b2118 a vehicle's record after a miss held no link before, so the probe read a
vehicle's second miss as one by a vehicle new to micro: the "came on new to micro, missed a
right turn, 1 lanes off: 1" and "came on to micro on the link off course: 1" above at ca4d65d
were vehicle 911's second miss, and of the 19 from 17:00 with walkers at 48c7089, 10 were
second misses, as were both from 17:00 without walkers. At 15b2118 those are "came on after a
miss" and "came on off course, having missed its turn on the link before", and the probe
tallies the vehicles new to micro. Over 60 minutes from 07:00, with walkers and without, and
from 17:00 without, every vehicle new to micro came on on course: "came on to micro on course on
a link of 200 m, and made it: 2959", 2972 and 3813. From 17:00 with walkers: "came on to micro
on course on a link of 200 m, and made it: 3770"; "came on to micro off course on a link of 200
m, and made it: 5"; "came on to micro off course on a link of 200 m, and missed its turn: 9";
"came on to micro off course: 14, the most room on a lane on course least 0.33 m, median 1.27
m, most 1.27 m"; "came on after a miss, missed a right turn, 1 lanes off: 9", and 1 a left;
"came on to micro on the link off course: 9; steps kept from a lane nearer its course there: no
room 11146, own braking 256, the new follower's braking 51". All 9 came on to link 4 and
missed the turn to link 41 from it, between 1047 s and 2898 s. Every other line was as at
48c7089.

At 08ab65e the probe takes SEED, drawing the lens's routes from another seed than the game's; seed 1
gives the game's own run. Its first line, "60 min: micro logged … missed turns", over 60
minutes with SEED 1 to 8, gave from 07:00 without walkers 17, 19, 23, 14, 17, 17, 14 and 19;
from 07:00 with walkers 52, 70, 62, 60, 63, 71, 63 and 68; from 17:00 without walkers 43, 41,
22, 29, 35, 19, 40 and 30; and from 17:00 with walkers 135, 179, 163, 215, 138, 174, 169 and
176: means of 17.5, 63.6, 32.4 and 168.6.

Re-run at 91a41e6, the probe and sim-core as at 08ab65e, over 60 minutes with SEED 1 to 8,
its lines "came on to a link off course otherwise, and made it", "… by a left turn, and made
it", "… otherwise, and missed its turn" and "… by a left turn, and missed its turn" summed to a
mean of 2,215.4 vehicles come on off course from 07:00 without walkers, 2,202.9 with them,
2,846.1 from 17:00 without and 2,814.2 with. "never stood; vehicles stood beside, its line
green" gave none without walkers at either hour; with them, from 07:00, 18, 23, 19, 14, 18, 19,
17 and 18, a mean of 18.2, and from 17:00 38, 27, 32, 41, 27, 34, 37 and 41, 34.6. "stood;
vehicles stood beside, its line not green" gave from 07:00 without walkers 9, 8, 13, 7, 9, 12, 5
and 13, a mean of 9.5, and with them 33, 45, 38, 42, 42, 49, 40 and 46, 41.9; from 17:00
without 27, 30, 14, 18, 21, 15, 20 and 18, 20.4, and with them 91, 142, 125, 158, 108, 133, 122
and 130, 126.1. That line's "the median most" was from 07:00 without walkers 3, 4, 4, 3, 2, 6,
5 and 6, with them 6, 7, 7, 9, 8, 9, 6 and 7; from 17:00 without 6 at every seed, with them 8,
10, 8, 10, 8, 9, 9 and 9. The misses of other kinds were a mean of 8.0, 3.5, 12.0 and 7.9.

At 63cab3b it prints too, after the count of misses, on how many links they fell, how many
"sharing a cycle with another on the same link", counting the city's 90 s cycles from the run's
start, the most in one, and what "as many independent misses spread evenly over the 40 cycles
would leave" sharing; the other lines are unchanged. Over 60 minutes with SEED 1 to 36, from
17:00 with walkers: misses 135, 179, 163, 215, 138, 174, 169, 176, 189, 162, 146, 168, 150, 140, 147, 176, 127, 178, 173, 166, 192, 169, 191, 176, 140, 154, 153, 190, 131, 178, 184, 195, 129, 173, 137, 153, 5,916 in all, every one micro logged; on 24, 21, 23, 24, 19, 23, 23, 21, 23, 22, 21, 21, 22, 23, 21, 22, 21, 23, 23, 23, 23, 22, 23, 21, 23, 24, 24, 23, 22, 23, 25, 24, 21, 23, 22, 23
links; sharing 48, 91, 78, 115, 64, 83, 74, 87, 87, 62, 56, 78, 67, 68, 59, 73, 51, 100, 93, 78, 98, 88, 102, 85, 59, 52, 66, 98, 52, 95, 99, 104, 56, 77, 44, 70, 2,757 in all, 47%; independent misses would leave 23.6, 59.0, 36.7, 68.8, 37.6, 41.6, 51.5, 46.6, 54.6, 35.4, 31.2, 44.6, 30.5, 26.0, 31.2, 50.8, 22.7, 47.6, 53.2, 49.8, 58.6, 44.9, 52.4, 46.9, 33.0, 39.8, 30.3, 69.0, 26.4, 45.1, 43.2, 55.5, 28.1, 40.8, 26.9, 39.5,
1,523.4 in all, 26%; the most in one 7, 7, 6, 6, 5, 7, 7, 5, 5, 4, 5, 4, 6, 3, 5, 6, 7, 6, 4, 6, 8, 6, 6, 7, 7, 4, 6, 7, 5, 6, 4, 5, 5, 5, 3, 7. From 07:00 with walkers: misses 52, 70, 62, 60, 63, 71, 63, 68, 56, 61, 71, 66, 66, 49, 56, 72, 62, 58, 51, 52, 73, 84, 67, 70, 55, 60, 53, 64, 74, 53, 71, 59, 71, 56, 47, 57,
2,243 in all; on 16, 19, 16, 15, 21, 18, 19, 19, 17, 16, 17, 16, 17, 19, 19, 22, 13, 18, 16, 17, 19, 20, 17, 16, 16, 15, 14, 17, 17, 18, 19, 17, 19, 14, 15, 20 links; sharing 12, 23, 14, 17, 17, 30, 18, 14, 19, 16, 25, 15, 21, 12, 9, 17, 25, 25, 9, 13, 35, 21, 30, 18, 12, 17, 10, 23, 23, 9, 21, 10, 14, 10, 9, 9, 622 in all, 28%; independent
7.9, 10.8, 8.1, 10.2, 6.9, 10.5, 5.7, 7.4, 5.1, 6.1, 9.2, 10.5, 8.4, 3.5, 3.8, 7.3, 9.9, 6.8, 4.2, 5.1, 13.9, 11.5, 8.8, 9.1, 7.3, 5.8, 6.3, 9.0, 9.7, 4.5, 6.9, 5.8, 6.7, 6.9, 4.7, 6.3, 270.6 in all, 12%; the most in one 2, 3, 2, 5, 3, 5, 2, 3, 3, 2, 4, 3, 6, 2, 3, 3, 3, 3, 3, 3, 4, 4, 3, 3, 3, 3, 4, 3, 3, 3, 3, 2, 2, 5, 3, 3. From 17:00 with NOWALK: misses
43, 41, 22, 29, 35, 19, 40, 30, 32, 37, 32, 35, 45, 17, 34, 40, 30, 42, 30, 27, 39, 42, 34, 29, 33, 22, 28, 37, 24, 33, 28, 31, 32, 36, 33, 28, 1,169 in all; on 18, 17, 11, 13, 19, 11, 20, 14, 14, 18, 17, 17, 14, 8, 16, 19, 15, 17, 18, 14, 16, 17, 16, 14, 16, 13, 13, 16, 14, 14, 13, 16, 16, 16, 14, 14 links; sharing 16, 5, 6, 4, 4, 3, 10, 6, 0, 4, 2, 2, 16, 2, 6, 14, 0, 6, 2, 6, 4, 8, 8, 8, 6, 0, 2, 4, 2, 2, 7, 6, 0, 9, 4, 6, 190 in all, 16%;
independent 2.6, 2.4, 0.8, 1.3, 1.2, 0.7, 1.4, 1.2, 1.4, 1.5, 1.1, 1.2, 6.9, 0.8, 1.6, 1.6, 1.1, 2.1, 0.8, 1.3, 2.0, 2.6, 1.5, 1.5, 1.3, 0.5, 1.1, 1.7, 0.7, 1.6, 1.3, 1.5, 1.1, 1.8, 1.7, 1.0, 55.9 in all, 5%; the most in one 4, 3, 2, 2, 2, 3, 2, 2, 1, 2, 2, 2, 3, 2, 2, 4, 1, 2, 2, 3, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 3, 2, 1, 3, 2, 2. Sharing was above
independent at every draw with walkers and at 32 of 36 without.

At 3ead20c it prints too, under that line, each kind of miss by whether it stood while off
course, whether any stood beside and that lane's line, with how many of it were "sharing a
cycle" and "independent", the sum over its misses of the chance each would share were all the
misses on its link independent; the kinds' independent figures sum to the line above's, and the
other lines are unchanged. Over 60 minutes with SEED 1 to 36, the totals as at 63cab3b, "stood;
vehicles stood beside, its line not green" gave from 17:00 with walkers 4,300 misses, sharing
2,129 (50%) against independent 1,131.4 (26%), above it at all 36 draws; from 07:00 with them
1,516, sharing 436 (29%) against 155.5 (10%), at all 36; from 17:00 with NOWALK 735, sharing 144
(20%) against 36.2 (5%), at 30 of 36. "never stood; vehicles stood beside, its line green" gave
from 17:00 with walkers 1,327, sharing 485 (37%) against 322.7 (24%), above at 30 of 36; from
07:00 609, sharing 157 (26%) against 101.1 (17%), at 27 of 36; and 7 without walkers. "never
stood; none stood beside, its line green" gave from 17:00 with walkers 140, sharing 27 against
25.4, above at 16 of 36; from 07:00 85, sharing 9 against 9.4, at 7 of 30 that had any; from
17:00 with NOWALK 424, sharing 45 (11%) against 18.7 (4%), at 16 of 36. The other kinds held 149
misses from 17:00 with walkers, 33 from 07:00 and 3 without walkers; among them "never stood;
vehicles stood beside, its line not green" from 17:00 with walkers, 47, sharing 45 against 12.6.

Tried at b7b1b5c, the probe as at 3ead20c, with the lens's hold applied uncommitted as in [the
first-vehicle probe](ce-first-probe.md)'s record: in `spawn`, before `insert`, "if path.len() >
1 && !self.micro.graph().successors(path[0]).contains(&path[1]) { continue; }". Over 60 minutes
with SEED 1 to 36, from 07:00 with walkers every line at every seed was as without it. From 17:00
with walkers: misses 5,368 in all, against 5,916 without, a cut of 15.2 a draw (se 3.5); sharing
a cycle 2,369 (44%), against 2,757, a cut of 10.8 a draw (se 2.9); independent misses would leave
1,360.1 (25%), and sharing was above that at all 36 draws. No line "came on to micro off course
… and missed its turn" was printed. "stood; vehicles stood beside, its line not green" gave
4,006, sharing 1,941 (48%) against independent 1,023.8 (26%); "never stood; vehicles stood
beside, its line green" 1,145, sharing 362 (32%) against 288.5 (25%); "never stood; none stood
beside, its line green" 151, sharing 28 against 29.0; "stood; vehicles stood beside, its line
green" 61, sharing 37 against 17.9; and "never stood; vehicles stood beside, its line not green",
47 without the hold, was not printed.
