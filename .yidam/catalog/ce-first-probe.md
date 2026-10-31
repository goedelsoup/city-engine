---
name: city-engine first probe
description: An example that runs the starter city on the lens and reads, from micro's own record, the lane changes vehicles make in the step they come on to micro, the gaps ahead in each lane, what the vehicle did next on that link, and how its first change on a later link was made.
type: report
location:
  - kind: file
    value: crates/game/examples/first-probe.rs
---

Run with `[SEED=n] cargo run --release -p game --example first-probe -- [minutes]`. It takes
"the lane changes micro's vehicles make in the starter city in their first step on micro", each
"from micro's own record, with whether it was made for the vehicle's route, whether the vehicle
was on course in the lane it left and in the lane it took, its speed, the gap to and speed of the
vehicle ahead in each lane, and whether each lane's line was green; then what the vehicle did
next on that link", and "how its first change on a later link was made, beside the same for
every vehicle that made no change in its first step". On course means a lane leads on to the
link of the next lane of the vehicle's path; the lens's own test of a start lane looks over the
whole drawn route. With `SEED` set "the lens draws its routes from that seed rather than the
game's; seed 1 gives the game's own run". "A probe; output is evidence about the engine, never
about cities."

At e44c4ea, on sim-core as at a71d4dd, seed 1 over 60 minutes printed what the game's own run
prints: "60 min: 3000 vehicles came on to micro; 105 changed lane in their first step, 0 for
their route"; "on course in the lane left 105, in the lane taken 105"; "gap ahead in the lane
left median 191.0 m, the one ahead's speed median 0.00 m/s, standing 67, nothing ahead 21; in
the lane taken median 183.1 m, the one ahead's speed median 2.99 m/s, standing 2, nothing ahead
60; nothing ahead in either 21; speed median 19.84 m/s"; "from a lane not green to one not green
63, from a lane green to one green 42"; "first change on a later link: of those by MOBIL alone,
for its route 64, by MOBIL 16, none 25; of every vehicle that made no change in its first step,
for its route 1141, by MOBIL 872, none 882"; "back to the lane it came on 28, 0 for its route,
the median after 15.25 s; to another lane 0 … left the link 77; still on it 0".

Over 60 minutes with SEED 1 to 12, 3000 vehicles came on to micro at every seed; changes in the
first step 105, 69, 89, 86, 91, 81, 87, 81, 75, 73, 82 and 98, 1,017 in all, none for a route
and every one on course in both lanes; the vehicle ahead in the lane left standing 67, 38, 55,
52, 58, 53, 50, 48, 44, 44, 47 and 52, at a median gap of 183.0 to 191.0 m; nothing ahead in the
lane taken 60, 52, 55, 53, 45, 49, 57, 44, 45, 47, 53 and 67, and where there was, its speed
median 2.22 to 5.46 m/s; nothing ahead in either lane 11 to 26; every change between lanes whose
lines were both green or both not; the speed median 19.84 m/s at every seed. Next on that link,
back to the lane it came on 28, 17, 17, 18, 31, 15, 19, 18, 15, 17, 10 and 15, none for a route,
the median after 3.60 to 17.60 s; to another lane none; the rest left the link but for up to two
still on it at the end. First change on a later link for its route: of the first-step changers
64, 44, 56, 53, 50, 49, 56, 46, 49, 50, 53 and 69, 639 of 1,017 in all, 54.9% to 70.4% a seed;
of the vehicles that made no change in their first step 1141, 1214, 1183, 1199, 1227, 1187,
1252, 1204, 1254, 1159, 1181 and 1159, 39.4% to 43.0%.

At 3d4e63b the probe tests too whether each lane "leads on through the rest of `veh`'s path
without a lane change, as the lens judges a start lane: back from the path's end, the lanes of
each link that lead on to a lane so judged on the next link, or all its lanes where none does".
The other lines were unchanged at all twelve seeds, and seed 1 printed what the game's own run
prints. Over 60 minutes with SEED 1 to 12, "through the whole drawn path: from the lane left"
105, 69, 89, 86, 91, 81, 87, 81, 75, 73, 82 and 98, every first-step change; "from the lane
taken" 45, 25, 32, 32, 39, 32, 28, 26, 27, 24, 20 and 21, 351 in all; "from the lane left but not
the one taken" 60, 44, 57, 54, 52, 49, 59, 55, 48, 49, 62 and 77, 666 in all, "of which first
change on a later link for its route" 43, 29, 42, 36, 34, 35, 44, 34, 34, 36, 45 and 60, 472 in
all, 70.9%; so of the 351 that took a lane through the whole path, 167, 47.6%.

At 0d0bea9 it counts too whether each vehicle "missed a turn in micro, a miss being a crossing
from a link to one other than its path's next", read step by step. The other lines were
unchanged at all twelve seeds, and seed 1 printed what the game's own run prints. Over 60
minutes with SEED 1 to 12, misses seen 52, 70, 62, 60, 63, 71, 63, 68, 56, 61, 71 and 66, each
equal to "micro's log"; of the first-step changes through the whole path from the lane taken, the
vehicles that missed 0 of 45, 4 of 25, 3 of 32, 1 of 32, 1 of 39, 3 of 32, 0 of 28, 2 of 26, 0
of 27, 3 of 24, 1 of 20 and 0 of 21, 18 of 351 in all, 5.1%; "from the lane left only" 9 of 60,
7 of 44, 7 of 57, 10 of 54, 6 of 52, 9 of 49, 10 of 59, 14 of 55, 5 of 48, 10 of 49, 12 of 62
and 13 of 77, 112 of 666, 16.8%; of every vehicle that made no change in its first step 42 of
2895, 56 of 2931, 49 of 2911, 48 of 2914, 53 of 2909, 57 of 2919, 51 of 2913, 50 of 2919, 50 of
2925, 46 of 2927, 51 of 2918 and 51 of 2902, 604 of 35,083, 1.7%.

At 78a160d the probe takes START, which "starts the city at that hour of the day rather than the
game's"; without it, seed 1 and seed 3 printed what they had. Over 60 minutes from 17:00 with
SEED 1 to 12, 3849 vehicles came on to micro at every seed; changes in the first step 155, 146,
130, 173, 131, 155, 158, 115, 145, 149, 151 and 155, 1,763 in all, of them for a route 12, 4, 22,
26, 0, 9, 7, 11, 13, 18, 2 and 10, 134 in all; of those by MOBIL alone, every one on course in
both lanes and through the whole drawn path from the lane left; from the lane taken 51, 67, 45,
61, 50, 73, 63, 40, 64, 58, 74 and 60, 706 in all; from the lane left only 92, 75, 63, 86, 81,
73, 88, 64, 68, 73, 75 and 85, 923 in all, of which first change on a later link for its route
530, 57.4%, against 238 of the 706, 33.7%. The vehicle ahead in the lane left standing 67 to 116
a seed at a median gap of 183.0 to 191.0 m; in the lane taken, where there was one, its speed
median 7.40 to 8.98 m/s. Misses seen 135, 179, 163, 215, 138, 174, 169, 176, 189, 162, 146 and
168, each equal to micro's log; the vehicles that missed, of the first-step changes through the
whole path from the lane taken, 0, 6, 2, 5, 6, 5, 4, 5, 6, 3, 5 and 2, 49 of 706, 6.9%; from the
lane left only 20, 16, 15, 26, 15, 18, 23, 20, 17, 18, 20 and 24, 232 of 923, 25.1%; of every
vehicle that made no change in its first step 96, 147, 122, 148, 114, 134, 131, 136, 144, 120,
113 and 132, 1,537 of 44,425, 3.5%. Back to the lane it came on, 28 to 64 a seed, none for a
route, the median after 3.75 to 6.95 s.

At 041256f it prints, where there are any, "of those for their route": how many were on course in
the lane left and taken, through the whole drawn path from each, and "missed a turn in micro".
The other lines were unchanged at all twelve seeds from 07:00, where there are none, and from
17:00. Over 60 minutes from 17:00 with SEED 1 to 12, of the 134: "on course in the lane left" 0
at every seed; "in the lane taken" 4, 2, 6, 5, none at seed 5, 1, 3, 4, 7, 4, 1 and 4, 41 in
all; "through the whole drawn path from the lane left" 12 in all, "from the lane taken" 35;
"missed a turn in micro" 8 of 12, 3 of 4, 18 of 22, 24 of 26, 9 of 9, 7 of 7, 10 of 11, 11 of
13, 13 of 18, 2 of 2 and 5 of 10, 110 of 134, 82.1%. The 12 counted through the whole path from
a lane left off course were not traced.

At 4c6de69 it prints too, for each group, how many changes were on a link where "no lane of the
link" led "through the whole path", so that the test took every lane. The other lines were
unchanged at all twelve seeds from 07:00 and 17:00. Over 60 minutes with SEED 1 to 12, none of
the changes by MOBIL at either hour; of the changes for a route from 17:00, 2, 0, 2, 4, none at
seed 5, 2, 0, 0, 0, 2, 0 and 0, 12 in all, and "of those off course in the lane left and through
it" the same 12, every one of those the entry at 041256f left untraced.

At 00a94b2 it prints every vehicle by whether it "came on to micro on a lane through the whole path",
"on course but not through it" or "off course", a vehicle that changed lane in its first step
counted by the lane it left, with how many of each "missed a turn". The other lines were
unchanged at all twelve seeds from 07:00 and 17:00. Over 60 minutes with SEED 1 to 12 from
07:00, every vehicle came on through the whole path, 3000 a seed. From 17:00, off course 11, 4,
20, 22, 0, 7, 8, 13, 13, 16, 3 and 13, 130 in all, of which missed a turn 7, 3, 16, 20, 0, 7, 8,
12, 11, 11, 3 and 8, 106 in all, 81.5%; on course but not through 1 at seeds 4 and 11, neither
missing; the rest through, missing 117, 169, 141, 183, 135, 159, 157, 159, 167, 143, 137 and 155.
Of the 130 off course, 122 changed lane for their route in their first step, the 134 such less
the 12 on links with no lane through. The miss probe at the same commit, from 17:00 on the
game's draw, printed "came on to micro off course: 14", of 3,784 it saw leave their link, 9 of
them missing, against this probe's 11 of 3,849 came on, 7 missing: the miss probe judges on
course as micro does, to the route's next lane or to one of its link leading on to the link
after, and counts a vehicle when it leaves its link.

Tried at 00a94b2 on sim-core at 3177444, uncommitted, with the lens holding back a vehicle
whose start lane does not lead on to the next lane of its drawn path: in `spawn`,
before `insert`, "if path.len() > 1 && !self.micro.graph().successors(path[0]).contains(&path[1])
{ continue; }", so it stays pending at the cordon and has its route drawn again at the next
step; and with this probe printing meso's count pending at the cordon at the end, the vehicle-
seconds held there over the run, and micro's count of vehicles inserted. The tests passed with
it. Over 60 minutes with SEED 1 to 12 from 07:00 every line was unchanged at every seed, held
14 vehicle-seconds a seed. From 17:00, inserted 3849 and pending at the end 1.0 at every seed
with and without it; held 21 vehicle-seconds at every seed without it, and with it 24, 25, 22,
22, 21, 24, 24, 27, 25, 23, 25 and 29; off course 0 at every seed, and no first-step change for
a route; "missed a turn in micro" 135, 172, 134, 147, 138, 139, 163, 170, 117, 147, 136 and 162,
1,760 in all, against 135, 179, 163, 215, 138, 174, 169, 176, 189, 162, 146 and 168 without it,
2,014; of vehicles that came on through the whole path, missing 131, 168, 125, 146, 135, 132,
160, 165, 111, 139, 132 and 159, 1,703, against 1,822 without it. Seed 5, which had no vehicle
off course, was unchanged in every line. At the other seeds a held vehicle's route is drawn
again, which moves the draw on, so each run after the first hold is a different draw from the
run without it.

At 8467a5c it prints too, beside how many of each start class "missed a turn", how many misses
they made, since a vehicle can miss more than once; the other lines are unchanged. Over 60
minutes from 17:00 with SEED 1 to 36, "missed a turn in micro, of" 135, 179, 163, 215, 138, 174, 169, 176, 189, 162, 146, 168, 150, 140, 147, 176, 127, 178, 173, 166, 192, 169, 191, 176, 140, 154, 153, 190, 131, 178, 184, 195, 129, 173, 137, 153 seen, 5,916 in
all; of vehicles that came on through the whole path, misses 127, 175, 146, 189, 138, 165, 160, 163, 176, 149, 143, 158, 133, 128, 139, 165, 126, 154, 159, 158, 151, 159, 162, 160, 135, 146, 139, 174, 124, 162, 162, 156, 120, 169, 137, 135, 5,442 in all, by
5,260 vehicles; on course but not through it, 2 misses by 2 vehicles; off course 11, 4, 20, 22, 0, 7, 8, 13, 13, 16, 3, 13, 19, 15, 9, 11, 4, 21, 17, 11, 41, 11, 30, 15, 5, 8, 14, 12, 7, 17, 20, 29, 8, 5, 0, 18
vehicles, 477 in all, of which missed a turn 7, 3, 16, 20, 0, 7, 8, 12, 11, 11, 3, 8, 13, 11, 7, 8, 1, 18, 13, 6, 34, 9, 22, 13, 4, 6, 10, 10, 5, 14, 18, 24, 5, 4, 0, 16, 377 in all, making 8, 4, 17, 26, 0, 9, 9, 13, 13, 13, 3, 10, 17, 12, 8, 11, 1, 24, 14, 8, 41, 10, 29, 16, 5, 8, 13, 16, 7, 16, 22, 39, 9, 4, 0, 17 misses,
472 in all. With the hold re-applied uncommitted, as above: no vehicle off course or on course
but not through at any seed, and misses 135, 172, 134, 147, 138, 139, 163, 170, 117, 147, 136, 162, 171, 137, 138, 153, 147, 147, 138, 141, 146, 178, 172, 165, 135, 140, 140, 179, 121, 173, 174, 145, 138, 144, 137, 149, 5,368 in all, every one by a vehicle that
came on through the whole path, by 5,201 vehicles. Seed by seed, the hold less the run without it is
−15.2 misses, with a standard error of 3.5, and among vehicles that came on through the whole
path −2.1, with a standard error of 3.0, fewer at 17 seeds and more at 16.

At 737fb4c, over 60 minutes from 07:00 with SEED 1 to 36, "missed a turn in micro, of" 52, 70,
62, 60, 63, 71, 63, 68, 56, 61, 71, 66, 66, 49, 56, 72, 62, 58, 51, 52, 73, 84, 67, 70, 55, 60,
53, 64, 74, 53, 71, 59, 71, 56, 47 and 57 seen, a mean of 62.3, with a standard deviation of 8.4.
