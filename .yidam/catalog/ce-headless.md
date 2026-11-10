---
name: city-engine headless runs
description: The game crate's headless example driving the starter city, or a named map from 581a5dde, at 60 frames a second.
type: report
location:
  - kind: file
    value: crates/game/examples/headless.rs
---

Run with `cargo run --release -p game --example headless`, read at commit 86ba7d0, with the
5 s amber and 1 s all-red. At speed 10 for 10 game minutes it printed 228 vehicles in the
city after minute 1 and 252 from minute 2 on; 2,424 entered and 2,172 left by minute 10, none
waited at the edge, 480 crossings came on amber and none on red, there were no lane changes,
and the smallest gap was 2.98 m. The latest crossing on amber came 4.40 s into the 5 s amber.
At the conflict points, 2,736 arrivals followed the crossing stream; their post-encroachment
times had a least of 2.70 s and a median of 5.20 s, and 896 were under SSAM's 5.0 s screen. It
ran 3,600 frames and 12,000 steps and dropped no game time. At speed 2,000 it ran 30 frames,
dropped 400 game seconds, and printed the same city.
At c3b13c3, with no amber and a 4 s all-red, it printed 240 vehicles from minute 2, 720
crossings on red and a latest crossing 3.30 s into red; with a 3 s all-red before that, 3.35 s.
Wall-clock speed varies by machine, about 4,600–5,700 game seconds a real second on the one it
was run on. Its output is evidence about the engine, never about cities.
At 7780604, with protected left turns and right turns, a 90 s cycle and a 12 s through headway,
it printed 154 vehicles in the city after minute 1 and between 212 and 238 from minute 2;
1,585 entered and 1,352 left by minute 10, none waited at the edge, 402 crossings came on amber
and none on red, and the smallest gap was 2.98 m. There were 155 left turns, 3 on amber and none
on red, and 54 lane changes, all on links out to the edge, the only ones where a path lets a
vehicle change. The latest crossing on amber came 4.45 s into its phase's amber. At the conflict
points, 3,679 arrivals followed the crossing stream, with a least post-encroachment time of
2.60 s and a median of 20.30 s; 214 were under SSAM's 5.0 s screen. It dropped no game time.
Before ad4546d, the same city's smallest gap fell to −4.60 m: two vehicles overlapped after a
lane change into a lane another was about to enter across the junction.
At a4f910c the example drives the lens with the whole city in view and prints "the lens holds
the whole city at speed 10 (top speed 20)". Vehicles now enter on meso's steady flow and are
counted fractionally: 109.2 in the city after minute 1, all but the fraction on micro, and
185.5–233.5 from minute 2; 1,524.5 entered and 1,322.0 left by minute 10, none waited at the
edge, 368 crossings came on amber and none on red, 89 lane changes, and the smallest gap was
2.98 m. There were 143 left turns, 4 on amber and none on red. The latest crossing on amber came
4.45 s into its amber. At the conflict points, 3,108 arrivals followed the crossing stream, with
a least post-encroachment time of 2.60 s and a median of 21.50 s; 148 were under SSAM's 5.0 s
screen. Routes are drawn from meso's turning shares, not the streams' fixed paths, so these
differ from the micro-only runs. At a8daa56, before a4f910c, the same run's smallest gap fell to
1.12 m in minute 8: a car came off a junction and changed lane in front of one about to cross
into that lane, which went uncounted because a car standing at a red on a left-turn lane into
the same lane was nearer the junction. At speed 2,000 it printed "the lens is empty", no
vehicle on micro, and 1,524.5 entered and 1,314.5 left by minute 10, as meso alone does in the
meso example; it ran 30 frames and dropped 400 game seconds.
At a27490d the example first prints "assignment (user equilibrium on BPR set barka-2021,
gameplay default; again every 300 s): relative gap 8.2e-5 after 2 iterations; busiest movement
at v/c 0.62". At speed 10 over ten minutes, 1,524.5 entered and 1,299.0 left, none waited at
the edge, 289 crossings came on amber and none on red, 212 lane changes, and the smallest gap
was 2.98 m. There were 278 left turns, 7 on amber and none on red; the latest crossing on amber
came 4.50 s into its amber. At the conflict points, 3,558 arrivals followed the crossing
stream, with a least post-encroachment time of 2.55 s and a median of 22.35 s; 159 were under
SSAM's 5.0 s screen. Turning shares now come from the equilibrium rather than the streams'
paths, so these differ from a4f910c's: twice the left turns and more than twice the lane
changes. At speed 2,000, 1,524.5 entered and 1,277.5 left by minute 10, against 1,314.5 at
a4f910c, with no vehicle on micro.
At b2b0b16 the example prints "the game starts at 07:00; demand follows start-time shares
dft-nts-2025/all_purposes (pick a gameplay default), at 0.47 of the busiest hour's", and each
minute's line gives the time of day and the demand. The assignment reports a relative gap of
5.1e-5 after 0 iterations and the busiest movement at v/c 0.41. At speed 10 over ten minutes,
720.9 entered and 628.0 left, none waited at the edge, 99 crossings came on amber and none on
red, 70 lane changes, the smallest gap 2.98 m; 81 left turns, 1 on amber; least
post-encroachment time 2.60 s, 25 under SSAM's 5.0 s screen. Run for 65 minutes, the demand
stays 0.47 to 07:59 and is 1.00 from 08:00, with 89.3 vehicles in the city at 08:00 and 249.3
at 08:05. Started at 07:00, the run carries 0.47 of a27490d's demand, so these differ from it.
At 2813fda vehicles enter at the city's gates and go where the trip distribution sends them, with
no turning streams. The assignment reports a relative gap of 8.4e-5 after 4 iterations and the
busiest movement at v/c 0.48. At speed 10 over ten minutes, 567.4 entered and 463.0 left, none
waited at the edge, 52 crossings came on amber and none on red, 103 lane changes, the smallest
gap 2.98 m; 190 left turns, 2 on amber, none on red; least post-encroachment time 2.65 s, 34
under SSAM's 5.0 s screen. With no turning streams, fewer enter than at b2b0b16 and more than
twice as many turn left.
At 7294455 a movement counts each lane once, so macro's arcs for a through movement into a
block carry 2 lanes' capacity where they carried 3. The assignment reports a relative gap of
5.3e-5 after 6 iterations and the busiest movement at v/c 0.49. At speed 10 over ten minutes,
567.4 entered and 478.0 left, none waited at the edge, 52 crossings came on amber and none on
red, 115 lane changes, the smallest gap 2.98 m; 187 left turns, 4 on amber, none on red; latest
crossing on amber 4.45 s into the 5 s amber; least post-encroachment time 2.60 s, 21 under
SSAM's 5.0 s screen.
At 6492e4f macro prices each movement for its green and the amber meso uses. The assignment
reports a relative gap of 5.9e-5 after 3 iterations and the busiest movement at v/c 0.39. At
speed 10 over ten minutes, 567.4 entered and 458.0 left, none waited at the edge, 50 crossings
came on amber and none on red, 113 lane changes, the smallest gap 2.98 m; 211 left turns, 7 on
amber, none on red; latest crossing on amber 4.40 s into the 5 s amber; least
post-encroachment time 2.65 s, 25 under SSAM's 5.0 s screen.
At 1712b00 the lens's vehicles change lane to reach their turns, by the gameplay default
micro-lane-change-for-route. The assignment reports a relative gap of 5.9e-5 after 3 iterations
and the busiest movement at v/c 0.39. At speed 10 over ten minutes, 567.4 entered and 457.0
left, none waited at the edge, 53 crossings came on amber and none on red, 332 lane changes, the
smallest gap 2.98 m; 305 left turns, 9 on amber, none on red; latest crossing on amber 4.50 s
into the 5 s amber; least post-encroachment time 2.55 s, 36 under SSAM's 5.0 s screen.

Run as `-- 10 10` at main 487c62a and on sim-core at dfcefb5, minute 10: "113.1 vehicles in the
city, 114 on micro; entered 500.1, left 387.0", "lane changes 15455; smallest gap 2.98 m",
against "105.1 vehicles in the city, 106 on micro; entered 500.1, left 395.0", "lane changes
19082; smallest gap 2.70 m"; left turns 414 against 416, 76 against 88 under SSAM's 5.0 s screen.

Run as `-- 10 10` on sim-core at e750323, minute 10: "110.1 vehicles in the city, 111 on micro;
entered 500.1, left 390.0", "lane changes  689; smallest gap 2.65 m", against main e412d84's
"lane changes 19082; smallest gap 2.70 m"; left turns 416 against 416, 89 against 88 under
SSAM's 5.0 s screen.

Run as `-- 10 10` at main e89e4cf: "post-encroachment time least 1.25 s, median 32.85 s; 89
under SSAM's 5.0 s screen". Bisected between 1712b00 and e89e4cf on whether the least
post-encroachment time falls below 2.0 s, each commit built and run as `-- 10 10`: 1ba0f86,
09ba6db and 944a531 gave 2.65 s; 4d28028, 76d5dd1, d413924, 88cc2db, 94f67fe, b087244 and
21217f3 gave 1.30 s. The first below is 4d28028, "game: the starter city's left turns are
permissive, giving way by Fambro's headways", whose parent is 1ba0f86.

Run as `-- 10 10` at 915d272, where micro's vehicles let in by the gameplay default
micro-let-in, minute 10: "110.1 vehicles in the city, 111 on micro; entered 500.1, left 390.0",
"lane changes  688; smallest gap 2.52 m", against main 6fd4830's "lane changes  689; smallest
gap 2.65 m"; "3048 arrivals after the crossing stream; post-encroachment time least 1.25 s, median
32.85 s; 89 under SSAM's 5.0 s screen", against 3046 arrivals and the same least, median and 89.

Run as `-- 10 10` at 30b8e38, where micro's vehicles fall in by the gameplay default
micro-fall-in, minute 10: "110.1 vehicles in the city, 111 on micro; entered 500.1, left 390.0",
"lane changes  690; smallest gap 2.52 m", against main 3803a89's "lane changes  688; smallest
gap 2.52 m"; "3048 arrivals after the crossing stream; post-encroachment time least 1.25 s, median
32.65 s; 89 under SSAM's 5.0 s screen", against main's same arrivals, least and 89 and a median
of 32.85 s.

Run as `-- 10 10` at 95a501bc, where the starter city's blocks hold uses whose trips start and
end at their kerbs: "dft-nts-2025/all_purposes for 130, 710, 820", "relative gap 6.9e-5 after
0 iterations; busiest movement at v/c 0.31", minute 10 "134.6 vehicles in the city, 133 on
micro; entered 538.6, left 404.0", "lane changes  832; smallest gap 2.46 m", "left turns: 477,
12 on amber, 0 on red", and "3162 arrivals after the crossing stream; post-encroachment time
least 1.25 s, median 30.85 s; 110 under SSAM's 5.0 s screen", against main f8c1e6bc's gap
5.4e-5 and v/c 0.27, "110.1 vehicles in the city, 111 on micro; entered 500.1, left 390.0",
703 lane changes and a smallest gap of 2.49 m, 416 left turns with 16 on amber, and 3036
arrivals, least 1.25 s, median 32.50 s and 86 under the screen.

Run as `-- 10 10` on the city before the bigger grid, at 9841bfa6's averaging against its
parent: "relative gap 0.0e0 after 1 iterations" against "6.9e-5 after 0 iterations"; minute 10
"128.6 vehicles in the city, 127 on micro; entered 538.6, left 410.0", 792 lane changes and a
smallest gap of 2.43 m, against 134.6, 133, 404.0, 832 and 2.46 m; "left turns: 447, 9 on
amber", against 477 and 12; and 3178 arrivals, least 1.25 s, median 31.75 s and 104 under the
screen, against 3162, 1.25 s, 30.85 s and 110.

Run as `-- 10 10` at 64a23f70, the bigger grid: "relative gap 5.1e-7 after 1 iterations;
busiest movement at v/c 0.31", minute 10 "157.7 vehicles in the city, 158 on micro; entered
579.7, left 422.0", "lane changes 1088; smallest gap 2.45 m", "left turns: 637, 22 on amber, 0
on red", and "4807 arrivals after the crossing stream; post-encroachment time least 1.10 s,
median 34.45 s; 124 under SSAM's 5.0 s screen", at 115 game s per real s.

Run with no arguments at ecdce135, with the HCM control delay at flow and giving way at
b_safe: "relative gap 8.8e-5 after 4 iterations; busiest movement at v/c 0.20", minute 10
"151.7 vehicles in the city, 152 on micro; entered 579.7, left 428.0", "lane changes 1093;
smallest gap 2.43 m", "left turns: 587, 17 on amber, 0 on red", and "5118 arrivals after the
crossing stream; post-encroachment time least 1.25 s, median 34.45 s; 119 under SSAM's 5.0 s
screen", at 108 game s per real s.

At 581a5dde a third argument names a map under the repository. Run as
`-- 10 10 larger-city.toml`: "relative gap 9.2e-5 after 3 iterations; busiest movement at v/c
0.10" and "the lens holds the whole city at speed 10 (top speed 20)". Minute 1 gives "31.7
vehicles in the city, 11 on micro", the rest waiting at the cordon to spawn in micro, 20.7 after
minute 1 and 59.0 after minute 3, and 2.3 after minute 5; minute 10 gives "93.7 vehicles in the
city, 119 on micro; entered 316.7, left 223.0". It printed "left turns: 419, 6 on amber, 0 on
red" and "2819 arrivals after the crossing stream; post-encroachment time least 1.30 s, median
44.80 s; 32 under SSAM's 5.0 s screen", and ran 3600 frames and 12000 steps with no game time
dropped, at 37 game s per real s, against 114 for the starter city with no arguments on the same
machine.

At eaedb311, with the social force's neighbours found by sorted cells, the headless run's
output is unchanged but for its last line on both maps. With no arguments the starter city ran
at 412 game s per real s against 116 at 2284b5f3 on the same machine, and with
`-- 10 10 larger-city.toml` the larger city at 101 against 37. Sampled at 2284b5f3, the larger
city's time went mostly to Crowd::step, where the grid was built, and little to the forces
between walkers.

At caef109c, with one cheapest-route tree an origin, the headless run's output is unchanged
but for its last line on both maps. Run with `-- 10 0`, which loads the city and steps none of
it, the larger city took 2.68 s of real time against 5.78 to 6.06 s at 74603e8f on the same
machine, and the starter city 0.33 s against 0.37 s.
