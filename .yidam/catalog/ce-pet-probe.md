---
name: city-engine PET probe
description: An example that runs the starter city on the lens and splits micro's post-encroachment times under SSAM's screen by the two vehicles' movements and how each crossed its line.
type: report
location:
  - kind: file
    value: crates/game/examples/pet-probe.rs
---

Run with `cargo run --release -p game --example pet-probe -- [minutes]`. "For each arrival at a
conflict point under SSAM's 5.0 s screen, the two vehicles' movements, left, straight or right
by their links' directions, whether they went on to the same link, and how each crossed its
line: on green, on amber, on red, or with no line. A left turn on green is on its arrow if
every lane it gives way to is red then, else permissive. For the permissive ones, whether the
turner stood or was moving as the first vehicle was last on the point, and how far it was from
its lane's end." "A probe; output is evidence about the engine, never about cities."

At f0e943c, on main e89e4cf, over 10 minutes: "10 min: 3046 arrivals after the crossing
stream, 89 under 5 s, least 1.25 s"; "right on green, then left on permissive, onto one link:
32, least 1.25 s", "straight on green, then left on permissive: 31, least 1.25 s".
Over 60 minutes: "60 min: 21140 arrivals after the crossing stream, 544 under 5 s, least 1.25
s"; "right on green, then left on permissive, onto one link: 197, least 1.25 s", "straight on
green, then left on permissive: 182, least 1.25 s", "right on amber, then left on arrow: 59,
least 2.90 s", "straight on amber, then left on arrow: 25, least 2.65 s", "straight on amber,
then left on arrow, onto one link: 24, least 2.60 s", "left on amber, then left on arrow: 18,
least 2.85 s", "right on green, then left on amber, onto one link: 14, least 1.30 s",
"straight on green, then left on amber: 7, least 1.30 s", and with a permissive left turn first
"5, least 4.00 s", "5, least 4.35 s", "3, least 4.65 s", "3, least 4.65 s"; "left on arrow,
then left on arrow: 2, least 3.60 s". "of 379 permissive left turns under 5 s, as the first
vehicle was last on the point 169 turners stood, least PET 1.30 s, nearest 2.167 m from their
lane's end, and 210 were moving, least PET 1.25 s; sqrt(2 s0 / a) is 1.251 s". "the moving
turners' shortest: 1.25 s from 0.67 m/s 3.35 m short; 1.25 s from 0.21 m/s 2.97 m short; 1.25 s
from 0.81 m/s 3.50 m short; 1.25 s from 0.44 m/s 3.14 m short; 1.30 s from 0.52 m/s 3.41 m
short; 1.30 s from 1.33 m/s 4.38 m short; 1.30 s from 0.15 m/s 2.94 m short; 1.30 s from 1.77
m/s 5.04 m short".

At 9972149 the probe takes SEED, drawing the lens's routes from that seed rather than the
game's, with the game's walkers; seed 1 prints what the game's own run prints, as checked over
10 minutes. Over 60 minutes with SEED 1 to 24, the first line's least was 1.25 s at seeds 1 to
6, 8, 9, 12 to 15, 17, 19 to 21, 23 and 24, and at the others: seed 7 "60 min: 20683 arrivals
after the crossing stream, 518 under 5 s, least 0.45 s"; seed 10 "least 1.05 s"; seed 11 "60
min: 21391 arrivals after the crossing stream, 570 under 5 s, least 0.20 s"; seed 16 "least
1.20 s"; seed 18 "least 1.20 s"; seed 22 "least 1.00 s". Arrivals under 5 s ran from 516 to
587. The shortest at each: seed 7 "0.45 s at 3184.2 s: 2601 from lane 8 left on permissive,
then 2592 from lane 11 right on green at 3.40 m/s", and "1.10 s at 1351.3 s: 1112 from lane 110
straight on amber, then 1008 from lane 8 left on arrow at 4.93 m/s"; seed 10 "1.05 s at 1486.3
s: 1209 from lane 11 right on amber, then 1205 from lane 112 left on arrow at 4.93 m/s"; seed
11 "0.20 s at 3543.5 s: 2879 from lane 52 left on permissive, then 2945 from lane 55 right on
green at 19.98 m/s"; seed 16 "1.20 s at 2448.0 s: 2005 from lane 17 right on green, then 1989
from lane 2 left on permissive at 4.18 m/s"; seed 18 "1.20 s at 1621.3 s: 1233 from lane 66
right on amber, then 1302 from lane 2 left on arrow at 4.93 m/s"; seed 22 "1.00 s at 1756.3 s:
1423 from lane 11 right on amber, then 1430 from lane 112 left on arrow at 4.93 m/s". Seed 7's
lines included "left on permissive, then right on green, onto one link: 3, least 0.45 s" and
"straight on amber, then left on arrow, onto one link: 21, least 1.10 s".

An uncommitted trace, an example run at 9972149 and then removed, printed each step the
vehicles' lanes, positions and speeds and the lines of lanes 7, 8, 11 and 12, and the micro
stop set: "stop ("nchrp-731-first-to-stop", StopDecision { reaction: 1.0, deceleration: 3.07
})". At seed 7, lane 8 "yields_to Some([LaneId(11), LaneId(12)]) len 120.00"; lanes 7, 8, 11
and 12 were all green from 3164.00 s; vehicle 2592 stood at lane 11 "s 197.06/200.00 v 0.00"
from 3176.15 s to 3182.35 s, first moved at "3182.55 #2592 lane 11 s 197.07/200.00 v 0.19",
and was on lane 113 at 3184.35 s; vehicle 2601 was on lane 7 at "3180.95 … s 73.37/120.00 v
19.31", on lane 8 at "3181.15 … s 77.21/120.00 v 19.06", and on lane 114 at "3183.55 … s
0.47/120.00 v 17.18". At seed 11, vehicle 2879 was on lane 51 at "3539.75 … s 58.00/120.00 v
18.23", on lane 52 at "3539.90 … s 60.74/120.00 v 18.34", and on lane 120 at "3543.05 … s
0.57/200.00 v 19.45"; vehicle 2945 drove lane 55 at 17.6 to 19.98 m/s and was on lane 119 at
"3543.50 … s 1.29/200.00 v 19.98".

At 4d5745a the probe also prints, of every left turn that crossed on its permissive green, how it
came on to its lane, from the link before or the lane beside, and whether it came on inside
the stop set's stopping distance at its speed, with the median speed each group crossed at,
and the arrivals under the screen those inside were in; every earlier line is as at 9972149.
At seed 7 over 60 minutes: "from the link before, outside their stopping distance: 573,
crossing at a median 9.08 m/s", "from the lane beside, outside their stopping distance: 39,
crossing at a median 4.95 m/s", "from the lane beside, inside their stopping distance: 2,
crossing at a median 17.79 m/s", "of those inside, 2 in an arrival under 5 s, first 2, second
0: 0.45 s, 1.90 s". Over SEED 1 to 24, the first of those lines summed to 14,267, the second
to 878 and the third to 23; no line "from the link before, inside" was printed at any seed.
The third line was printed at seeds 1, 2, 4, 7, 8, 10, 11, 12, 14, 15, 16, 18, 21 and 22, with
1, 2, 1, 2, 2, 1, 3, 1, 2, 3, 1, 1, 1 and 2 turners, crossing at medians of 15.50 to 19.86
m/s; the first line's medians ran from 8.02 to 9.57 m/s, and the second's were 4.93 or 4.95
m/s. Those inside were in arrivals under 5 s at seeds 7 (0.45 s, 1.90 s), 8 (4.30 s), 11
(0.20 s, 2.05 s, 4.80 s), 14 (3.25 s), 15 (3.20 s, 4.50 s), 16 (2.90 s) and 21 (2.05 s, 2.95
s), 12 in all, of 13,323 arrivals under 5 s over the 24 seeds.
