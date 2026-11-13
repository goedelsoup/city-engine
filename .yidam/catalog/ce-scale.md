---
name: city-engine scale runs
description: The game crate's scale example timing the starter city's grid, made larger, against the multi-rate clocks' sizing targets.
type: report
location:
  - kind: file
    value: crates/game/examples/scale.rs
---

Run with `cargo run --release -p game --example scale -- [junctions [lens-blocks [warm-up
[minutes [demand]]]]]`, read at commit 1d2984c, on an Apple M4 Pro. The city is
starter-city.toml with its grid made `junctions` across and up, and each street's gate given
the sites of the first street on its side, times `demand`; so demand comes in at the edge
only and grows with the edge, not the area. It times building the city and one assignment,
then `warm-up` game minutes at speed 100 on meso alone, then `minutes` at speed 1 with the
camera on a box `lens-blocks` blocks across at the centre. Frames are 1/60 s; those that ran
an assignment are counted apart. Times vary by machine. Its output is evidence about the
engine, never about cities.

At 70 by 70 junctions, demand ×1: 280 gates, 238,000 dwellings beyond them, 19,880 links and
59,360 lanes, built and assigned in 159.9 s. One assignment of the busiest hour's 78,120
origin–destination pairs took 108.24 s, relative gap 9.6e-5 after 35 iterations (an earlier
run, 100.88 s). Over 20 game minutes at speed 100 on meso alone, frames took 61.65 ms on
average, 99th percentile 81.7 ms, worst 100.0 ms; the 4 that ran an assignment took 79.7 s on
average; 10,528 vehicles were in the city. Over 5 game minutes at speed 1 with a lens of 6,240
links, frames took 1.42 ms on average, 99th percentile 17.5 ms, worst 23.9 ms, with at most 330
vehicles on micro; the one assignment frame took 78.2 s. No game time was dropped.

At 30 by 30 junctions, 120 gates, 3,720 links and 11,040 lanes:

| Demand | Build | One assignment | Meso, speed 100, mean / 99th / worst | Lens | Micro, speed 1, mean / 99th / worst | Most on micro |
|---|---|---|---|---|---|---|
| ×1 | 3.0 s | 2.01 s, 9.5e-5 after 7 | — | 1,520 links | — | 372 |
| ×1.2 | 4.0 s | 3.55 s, 9.9e-5 after 13 | 9.88 / 13.0 / 14.9 ms | 3,480 links, the whole city | 5.53 / 28.9 / 123.0 ms | 3,658 |
| ×3 | 63.3 s | 45.44 s, 2.0e-4 after 200 | 10.72 / 13.1 / 16.1 ms | 3,480 links | 18.38 / 85.7 / 331.4 ms | 8,272 |
| ×6 | 93.5 s | 47.64 s, 4.4e-3 after 200 | 10.79 / 13.6 / 17.4 ms | 3,480 links | 36.44 / 161.0 / 677.9 ms | 15,396 |

At ×3 and ×6 the assignment stopped at the 200-iteration cap, not the gap. Frames that ran an
assignment took about 2.0 s at ×1.2, 31.6 s at ×3 and 46.8 s at ×6. The ×1 row is from an
earlier version of the example that did not split frames or take a 99th percentile. No game
time was dropped in any run.

At b087244 each assignment runs on a thread of its own and its routes take effect 300 game
seconds after it starts, the frame that reaches that time waiting for the thread if it is not
done. Read at 86890f1, where at speed 1 the example waits out each frame's 1/60 s and `EACH`
prints each frame routes took effect in. At 70 by 70 junctions, demand ×1, one assignment
took 103.98 s. Over 20 game minutes at speed 100 on meso alone, frames took 59.75 ms on
average, 99th percentile 74.2 ms, worst 85.9 ms, and the three in which routes took effect, at
game 600, 900 and 1,200 s, took 66.1, 65.8 and 65.7 s, waiting for the thread. Over 11 game
minutes at speed 1 with a lens of 6,240 links, frames took 3.97 ms on average, 99th percentile
34.3 ms, worst 45.4 ms, with at most 598 vehicles on micro, and the two in which routes took
effect, at game 1,500 and 1,800 s, took 27 and 24 ms. At 30 by 30 junctions, demand ×1.2, over
10 game minutes at speed 1 with the whole city in the lens, frames took 8.22 ms on average,
99th percentile 40.9 ms, worst 129.9 ms, with at most 4,234 vehicles on micro, and the two in
which routes took effect 26 ms each; at speed 100 the one at game 600 s took 148 ms. Paced
frames ran slower on average than the same runs back to back, 3.97 against 2.12 ms at 70 by 70
and 8.22 against 6.25 ms at 30 by 30, on runs of 11 and 10 game minutes against 12 and 10.
Unpaced at b087244, the speed-1 frames in which routes took effect at 70 by 70 took about 43 s
on average, because 300 game seconds passed in a few real seconds; an instrumented run put each
thread at 77.7 s.

At 4009981 the game's assignment of the hour's trips starts from the routes in effect, and the
example also times the first assignment again from its own routes. At 70 by 70 junctions,
demand ×1, the first took 101.94 s, 35 iterations, and again from its own routes 1.35 s, a
relative gap of 9.6e-5 after 0 iterations. Over 65 game minutes at speed 100 on meso alone,
from 07:00, frames took 63.54 ms on average, 99th percentile 78.4 ms, worst 88.0 ms; the ten
in which routes took effect at game 600 to 3,300 s took 58–66 ms, and the one at 3,600 s, as
the hour turned to 08:00, took 241,081 ms, waiting for an assignment of the new hour's trips
started from nothing. Over 5 game minutes after it at speed 1, paced, with a lens of 6,240
links, frames took 18.56 ms on average, 99th percentile 81.7 ms, worst 281.0 ms, with at most
2,596 vehicles on micro; the frame routes took effect in at 4,200 s took 63 ms. At 30 by 30
junctions, demand ×3, the first assignment stopped at the 200-iteration cap, gap 2.0e-4, in
43.66 s, and again from its own routes reached 9.9e-5 after 3 iterations in 3.64 s; at speed
100 the frame routes took effect in at 600 s took 11 ms. Over 2 game minutes at speed 1, paced,
with the whole city in the lens, frames took 17.74 ms on average, 99th percentile 80.6 ms,
worst 310.3 ms, with at most 7,826 vehicles on micro.

At 9919116 a micro step reuses its per-lane lists, an insert finds the first vehicle only on
the lanes it looks into, a yielding lane reads which points are occupied from one pass over the
vehicles, and the lens counts vehicles near each link's start and finds each lane's rear in one
pass, where each had scanned every vehicle per lane or per link. A profile before it, at 30 by
30 junctions, demand ×3, whole-city lens, speed 1, paced, put the most samples outside the
pacing sleep in MicroSim::step (18,198 of about 28,000), then by_lane, the allocator and
insert_as. The conformance report, and a hash of every micro vehicle's id, lane, position and
speed over 4 game minutes of the starter city with the whole city in the lens, were the same
before and after. At 30 by 30, demand ×3, over 4 game minutes at speed 1, paced, with the
whole city in the lens, frames took 3.45 ms on average, 99th percentile 16.2 ms, worst 51.1 ms,
against 19.08, 85.6 and 308.6 ms at 98d40e5, with at most 8,150 vehicles on micro in
both. At 70 by 70, demand ×1, after 65 game minutes at speed 100, over 5 game minutes at speed
1, paced, with a lens of 6,240 links, frames took 2.98 ms on average, 99th percentile 31.6 ms,
worst 79.0 ms, against 18.56, 81.7 and 281.0 ms, with at most 2,596 vehicles on micro in both;
the frame routes took effect in took 25 ms. Meso alone at speed 100 took 58.39 ms a frame on
average over the 65 minutes.

At d28d0b9 the next hour's assignment starts as the hour before begins, not five game-minutes
before it turns; what an assignment reads, the network, its signals' open shares and the
flow–density curve, does not change during a game, so its routes are the same. At a767d08 the
example prints each applied assignment's gap and iterations. At 70 by 70 junctions, demand ×1,
from 07:00 over 65 game minutes at speed 100 on meso alone, the frame at 3,600 s, as the hour
turned to 08:00, took 20,906 ms against 241,081 ms at 6fd3e58; the ten in which this hour's
routes took effect took 52–64 ms; frames took 60.87 ms on average, 99th percentile 75.4 ms,
so the 65 minutes took about 142 s. The 08:00 assignment had from the end of the city's
building, through the example's two timed assignments of 105.90 and 1.40 s, to the turn, about
249 s, so it took about 270 s. A second run over 61 game minutes waited 18,588 ms at the turn,
and printed the 08:00 assignment's last round at a relative gap of 9.5e-5 after 92
iterations, against 35 for the busiest hour's from nothing and 0 for each of this hour's from
its own routes. Over 5 game minutes after the turn at speed 1, paced, with a lens of 6,240
links, frames took 3.06 ms on average, 99th percentile 32.6 ms, worst 72.2 ms; the frame routes
took effect in at 4,200 s took 25 ms.

At 0cd535c each round of an assignment at the capacities its flows give starts from the last
round's flows, where it had started from nothing again. A throwaway probe, not kept, timed
game::route from nothing on each city's meso, at b7c8ac1 and at 0cd535c, and compared their arc
flows; the iterations it printed are the last round's. At 70 by 70 junctions, demand ×1, the
07:00 trips took 73.67 s, 25 iterations, gap 9.8e-5, against 8.80 s, 0, 8.9e-5; the 08:00
trips 248.61 s, 92, 9.5e-5, against 23.46 s, 0, 9.9e-5. At 30 by 30, demand ×3, 07:00, 29.06 s,
142, 9.9e-5, against 2.94 s, 0, 9.9e-5. On the starter city each took under 0.01 s. The new
run's arc flows differed from the old's, as a share of all flow, by 4.3e-3, 4.5e-3 and 3.2e-3
on the starter city at 07:00, 08:00 and 17:00; by 2.1e-2 at 30 by 30; and by 2.6e-1 and 6.1e-2
at 70 by 70 at 07:00 and 08:00, at most 6.7e-2 vehicles a second on one arc. The scale example
at 0cd535c, at 70 by 70 junctions, built and assigned the city in 18.1 s
against 149.8 s; one assignment of the busiest hour from nothing took 11.50 s, gap 9.6e-5, and
from its own routes 1.38 s. Over 65 game minutes from 07:00 at speed 100 on meso alone, frames
took 60.81 ms on average, 99th percentile 75.2 ms, and the eleven in which routes took effect
took 59 ms on average, the one at 3,600 s, as the hour turned to 08:00, 73 ms against 20,906 ms
at d28d0b9. Over 5 game minutes after it at speed 1, paced, with a lens of 6,240 links, frames
took 3.19 ms on average, 99th percentile 32.8 ms, worst 70.7 ms, with at most 2,612 vehicles on
micro.

At 38f0c1d a micro step with no vehicles only moves its clock and feeds its sources, and at
817cb4e a meso step refills buffers kept on the sim rather than allocating its working
figures, keeps the network's vehicle count between the steps, holds and releases that change
it, and looks up greens' amber only after a line is added. A sample of the scale example at
70 by 70 junctions over 40 s of speed 100 on meso alone, at 180c35a, put 12,272 of the frame's
27,620 samples in the empty micro's steps, most of them in fmod under its noting of every
yield, and 10,360 in meso's step, much of it allocating and freeing. A throwaway probe, not
kept, ran a 20 by 20 grid for 600 frames at speed 100 and 3,600 at speed 1 with a lens 8 blocks
across, and hashed every link's meso densities and vehicles and every micro vehicle's lane,
position and speed; the hashes at 180c35a and at 817cb4e were the same at each of six frames.
The scale example at 817cb4e, at 70 by 70 junctions: over 65 game minutes from 07:00 at speed
100 on meso alone, frames took 10.68 ms on average, 99th percentile 14.7 ms, worst 17.2 ms,
against 60.81, 75.2 at 0cd535c; the eleven in which routes took effect took 14 ms on average,
the one at 3,600 s, as the hour turned to 08:00, 20 ms. Over 5 game minutes after it at speed
1, paced, with a lens of 6,240 links, frames took 2.41 ms on average, 99th percentile 18.3 ms,
worst 65.6 ms, with at most 2,612 vehicles on micro. At 30 by 30 junctions, demand ×3, over 10
game minutes at speed 100 on meso alone, frames took 1.63 ms on average, 99th percentile 2.8
ms, against 9.61 ms, 11.9 ms at 77099f8 in the same session, each ending with 8,563 vehicles in
the city.

At fb65686 extending a micro vehicle's path checks the new lanes from its last lane only: a
throwaway probe that moved the lens's view at speed 1 on a 20 by 20 grid panicked in
extend_route at 16d4397, as a lane change had rewritten the vehicle's path so that its earlier
lanes no longer passed the check. At e325736 micro notes yields only on lanes in the lens and
only across lanes with a vehicle on or before them, and asks whether those lanes are open only
when a vehicle asks whether to give way; at 6cef747 a stop line asks whether it is green once
when asked whether it is red. The same probe, extended to a second view 3,600 frames later,
hashed the same at each of nine frames at fb65686 and at 6cef747. Logging each speed-1 frame
over 8 ms at 70 by 70, at e325736, found them all in frames a meso step fell in, once a game
second, at 11 to 22 ms, but for the first, 63 ms, in which the lens filled; run back to back
the same frames took about 6.5 ms. The scale example at b9d797e, at 70 by 70 junctions: over 65
game minutes from 07:00 at speed 100 on meso alone, frames took 10.92 ms on average, 99th
percentile 15.1 ms; over 5 game minutes after it at speed 1 with a lens of 6,240 links, at most
2,612 vehicles on micro, frames waited out by sleeping took 1.82 ms on average, 99th percentile
19.2 ms, worst 63.5 ms, against 2.41, 18.3, 65.6 at 817cb4e, and waited out by spinning 0.29
ms, 99th percentile 6.1 ms, worst 63.7 ms. At 30 by 30 junctions, demand ×3, over 4 game
minutes at speed 1 with a lens of 3,480 links, at most 8,394 vehicles on micro, frames waited
out by sleeping took 3.90 ms on average, 99th percentile 15.4 ms, worst 49.7 ms.

At 7784856 meso counts its vehicles after a hold or a release only when asked, rather than
after each; at bed7d9f a lens that moves takes its leaving links' vehicles off micro in one
pass; at b3d506f an insertion looks only at the vehicles on the lanes it reads; at d3890c0 a
lens routes from each link's ways found once and places a link's vehicles by its own lanes'
positions. A throwaway probe at 70 by 70 that, after 65 game minutes at speed 100, opened a
lens 40 blocks across at speed 1, moved it 10 blocks and emptied it, timed opening it at about
1,000 ms at 3875025 and about 7 ms at 7784856, emptying it at about 1.2 ms at bed7d9f; the
frame after opening, in which about 1,850 vehicles owed came onto micro, at 58 to 64 ms at
bed7d9f and 22 to 28 ms at d3890c0, and moving it at about 33 ms and about 17 ms. The
probe that hashes nine frames across two views hashed the same at 7784856, bed7d9f, b3d506f
and d3890c0 as at 6cef747. The scale example at 251e0b6, which times the lens's opening, at
70 by 70 junctions: over 65 game minutes from 07:00 at speed 100 on meso alone, frames took
11.39 ms on average, 99th percentile 15.7 ms; the lens of 6,240 links opened in 5.4 ms with
473 vehicles on micro; over 5 game minutes after it at speed 1, at most 2,612 vehicles on
micro, frames waited out by sleeping took 1.75 ms on average, 99th percentile 17.3 ms, worst
26.6 ms, against 1.82, 19.2, 63.5 at b9d797e, and waited out by spinning 0.33 ms, 99th
percentile 6.1 ms, worst 27.1 ms.

At 98d4d11 a lens draws a route two of micro's lookaheads, about 2.5 km, past the link it
starts on rather than to the cordon, and carries it on once less than one and a half are left
ahead of its vehicle, choosing again the lanes from the link after next. It draws its routes
in another order, so the probe that hashes nine frames hashes differently, by design. A
throwaway probe at 70 by 70 that opened a lens 40 blocks across after 65 game minutes at speed
100 timed opening it at 3.1 to 4.0 ms, the frame after, with about 1,850 owed vehicles coming
onto micro, at 13 to 15 ms, against 22 to 28 ms at d3890c0, moving it 10 blocks at 6.3 to 7.0
ms, against about 17, and emptying it at about 0.9 ms. Another, over 10 game minutes at speed 1
with that lens, logged 4,977 vehicles inserted, 7 turns missed, the smallest gap 2.57 m and the
hardest braking 7.64 m/s², against 4,975, 9, 2.64 m and 7.66 m/s² at bda41e5; carrying a route
on from its last lane alone, without choosing the lanes ahead again, it missed 57 turns. The
scale example at 98d4d11, at 70 by 70 junctions: the lens of 6,240 links opened in 4.0 ms with
473 vehicles on micro; over 5 game minutes after it at speed 1, at most 2,608 vehicles on micro,
frames waited out by sleeping took 1.87 ms on average, 99th percentile 18.1 ms, worst 26.6 ms,
against 1.75, 17.3, 26.6 at 251e0b6, and waited out by spinning 0.35 ms, 99th percentile 6.2
ms, worst 14.0 ms, against 0.33, 6.1, 27.1.

For how far ahead to draw routes, a throwaway probe at 70 by 70 opened a lens 40 blocks across
after 65 game minutes at speed 100, five times at each setting, with the lookaheads a route is
drawn ahead set by a probe run and reverted and the route carried on once half a lookahead less
is left. The frame after the lens opened, with about 1,850 owed vehicles coming onto micro,
took 13.5 to 15.1 ms at 2 lookaheads, 13.8 to 15.7 at 2.5, 14.2 to 15.4 at 3, 15.1 to 17.0 at
4, and 25.6 to 27.7 with routes drawn whole; moving the lens 10 blocks, 6.7 to 7.1, 7.0 to
7.3, 7.2 to 7.4, 7.4 to 7.9 and 11.0 to 11.6 ms. The scale example at 9f1e177, which draws
routes 3 lookaheads ahead, at 70 by 70 junctions: the lens of 6,240 links opened in 4.8 ms
with 473 vehicles on micro; over 5 game minutes after it at speed 1, at most 2,612 vehicles on
micro, frames waited out by sleeping took 1.87 ms on average, 99th percentile 17.6 ms, worst
28.4 ms, and waited out by spinning 0.36 ms, 99th percentile 6.2 ms, worst 15.6 ms, against
1.87, 18.1, 26.6 and 0.35, 6.2, 14.0 at 98d4d11.

At b7bb931 the example, with `KINDS` set, splits the speed-1 frames in which no routes took
effect by what they ran: no step, micro steps only, or a meso step as well; at cd0f885 `QOS`
asks, on macOS, that the thread be scheduled as user-interactive work, and `SPIN_LAST` sleeps
a frame until that many ms are left of it and spins out the rest. At 70 by 70 junctions, after
65 game minutes from 07:00 at speed 100 on meso alone, over 5 game minutes at speed 1 with a
lens of 6,240 links, at most 2,612 vehicles on micro, the 17,999 frames were 12,000 with no
step, 5,699 with micro steps only and 300 with a meso step, one a game second. Waited out by
sleeping, frames took 2.02 ms on average, 99th percentile 19.7 ms, worst 25.9 ms; those with
micro only 5.32 ms, 99th percentile 8.3 ms, worst 18.9 ms, and those with a meso step 19.89
ms, 99th percentile 25.3 ms, worst 25.9 ms. Waited out by spinning, 0.33 ms, 6.3 ms, 16.7 ms;
micro only 0.72 ms, 1.2 ms, 5.7 ms; with a meso step 6.47 ms, 8.4 ms, 16.7 ms. Sleeping with
`QOS`, micro only 5.29 ms and with a meso step 19.94 ms, 99th percentile 24.9 ms; with
`SPIN_LAST` 1, 5.28 and 19.85 ms, 99th percentile 26.3 ms; with `SPIN_LAST` 4, 4.72 and
18.51 ms, 99th percentile 24.3 ms. Frames with no step took under 0.01 ms in every run. A
throwaway program, not kept, timed a fixed loop of integer multiplies and adds that touches no
memory once every third 1/60 s frame over 3,000 frames, paced by spinning or sleeping: at the
median, 0.71 against 2.13 ms, 4.48 against 9.68 ms, 6.25 against 14.23 ms and 17.92 against
25.82 ms. All on one machine, an Apple M4 Pro.

At 705b52d, with meso's step spread over the cores at 4,096 links or more, the same runs at 70
by 70, `70 40 65 5`. Speed 100, meso alone: 2,329 frames, 6.63 ms on average, 99th percentile
9.6 ms, worst 13.1 ms; the 11 frames routes took effect in took 275 ms on average, waiting for
an assignment not yet done, since run back to back 300 game seconds passed in about 1.2 s.
Speed 1, a lens of 6,240 links, sleeping: 1.97 ms on average, 99th percentile 14.9 ms, worst
20.3 ms; micro only 5.42 ms, 8.2 ms, 20.3 ms; with a meso step 14.93 ms, 18.9 ms, 19.0 ms.
Spinning: 0.29 ms, 3.9 ms, 13.3 ms; micro only 0.71 ms, 1.2 ms, 5.7 ms; with a meso step 4.05
ms, 5.2 ms, 13.3 ms. Before it, temporary timers, not kept, put the step at about 5.2 ms spinning
at speed 1: queues 0.60, entry speed, demand and supply 0.82, intake 0.10, offers 0.69,
yielding, sources and inbound 0.66, arrivals 0.38, the cells' update 1.44, counting and peak
0.51. A variant handing out four runs a core as threads claimed them, not kept, took 15.03 ms,
99th percentile 21.9 ms, sleeping and 3.93 ms, 4.8 ms, spinning. A throwaway probe, not kept,
hashed meso's per-link and log figures and micro's vehicles at nine points over speed 100,
speed 1 with a lens and a moved lens, at 20 by 20 and 30 by 30 three times the demand and 45 by
45 twice it, the last over 4,096 links: every hash matched the run before the change.

Temporary timers, not kept, put a step at 705b52d at 70 by 70, `70 40 65 5`, speed 1, at
these ms sleeping and spinning: the first pass over the cores 4.15 and 0.68; gathering offers
in link order 1.73 and 0.22; the 13,359 offers of movements that give way 3.21 and 0.91;
sources, vehicles handed back and the intake 1.00 and 0.35; the second pass over the cores
1.19 and 0.44; the log 0.29 and 0.12; the lens's work before and after the step 0.95 and
0.28. At a8f1b6b, with each link gathering its own intake on the cores, the same runs: speed
100, meso alone, 4.64 ms on average, 99th percentile 6.2 ms, worst 15.2 ms, and the 11 frames
routes took effect in 553 ms. Speed 1 sleeping, 1.92 ms, 12.8 ms, 18.5 ms; micro only 5.40 ms;
with a meso step 12.80 ms, 99th percentile 16.8 ms, worst 17.4 ms. Spinning, 0.28 ms, 3.3 ms,
12.2 ms; micro only 0.72 ms; with a meso step 3.40 ms, 4.1 ms, 12.2 ms. With timers the meso-step
frames sleeping had a 99th percentile of 17.1 ms, and 16.3 and 16.2 ms in two runs that also
ran one run of links on the calling thread. Summed over its three passes, the step's work over the cores took 8.7 ms sleeping and 1.8
ms spinning, the last thread starting 6.2 and 1.0 ms after its pass began though spawning them
took 0.77 and 0.30 ms. Running one run on the calling thread, or dealing out runs of an eighth
of a core's share as threads claimed them, left that at 8.8 and 8.5 ms sleeping. A throwaway
program, not kept, started 12 threads three times once every 60 frames: the last started about
0.5 ms after its spawn sleeping and 0.2 ms spinning. The probe's nine hashes at 20, 30 and 45
blocks a side again matched the run before 705b52d.

A single-threaded build, not kept, sampled at speed 100 at 70 by 70 before 0379bce put meso at
about 83% of the frame: its first pass 34%, the intake 19% and the second pass 46%, with the
cycle's remainder about 19% of it. At t=600 no link was empty. Its meso-alone frame took 12.0
ms before the change and 11.1 ms after it, about 8% less. Reusing the first pass's per-cell
totals in the second, not kept, took 11.9 ms against 11.5. At 0379bce, `70 40 65 5`: speed
100, meso alone, 4.34 ms on average, 99th percentile 6.3 ms, worst 16.7 ms, sleeping, and
4.13 ms, 5.4 ms, 15.8 ms spinning. Speed 1 sleeping, 1.87 ms, 12.7 ms, 18.5 ms; micro only
5.26 ms, 99th percentile 8.0 ms; with a meso step 12.55 ms, 99th percentile 16.5 ms, worst
17.7 ms. Spinning, 0.29 ms, 3.1 ms, 11.8 ms; micro only 0.74 ms; with a meso step 3.18 ms,
4.0 ms, 11.8 ms. The probe's nine hashes again matched the run before the change.

At 97906ed, `70 40 65 5`: speed 100, meso alone, 4.45 ms on average, 99th percentile 5.6 ms,
worst 16.6 ms, sleeping, and 4.47 ms, 5.6 ms, 16.7 ms spinning. Run alternately with a build
of 0379bce at `70 40 65 0.2`, the first build of the change took 5.43 and 5.50 ms against 4.10
and 4.17 ms; timers, not kept, put 0.55 ms a step in working out which links to redo and
0.17 ms in taking on the state serially, against 0.08 ms, and after both were cut, 4.46 ms
against 4.21 ms. Speed 1 sleeping, 2.24 ms, 99th percentile 10.6 ms, worst 19.2 ms; micro only
6.53 ms, 99th percentile 10.3 ms; with a meso step 10.28 ms, 99th percentile 17.0 ms, worst
18.8 ms. Spinning, 0.37 ms, 2.0 ms, 12.3 ms; micro only 1.05 ms; with a meso step 2.02 ms, 2.6
ms, 12.3 ms. Timers in the lens, not kept, found a meso step with the next one worked out ahead
redoing 280 to 360 links, the sources' and those they feed, and taking 1.6 to 4.2 ms: about
0.2 ms working out which, 0.7 ms or more in the pass that takes on each link's state, 0.45 ms
adding each link to the log, the rest under 0.2 ms. Before rooms set unchanged were left
unmarked, every held link's room marked it changed, and in two runs at `70 40 65 1` meso-step
frames sleeping took 9.77 ms against 8.66 ms after. The probe's nine hashes at 20, 30 and 45
blocks a side matched the run before the change.

At 09c977a, `70 40 65 5`: speed 100, meso alone, 4.46 ms on average, 99th percentile 5.7 ms,
worst 16.2 ms, sleeping, and 4.48 ms, 5.7 ms, 16.6 ms spinning; run alternately with a build
of 97906ed at `70 40 65 0.2`, 4.45 and 4.43 ms against 4.37 and 4.51 ms. Speed 1 sleeping,
1.99 ms, 99th percentile 10.2 ms, worst 19.7 ms; micro only 5.87 ms, 99th percentile 10.6 ms;
with a meso step 7.85 ms, 99th percentile 13.2 ms, worst 13.8 ms. Spinning, 0.42 ms, 1.8 ms,
11.8 ms; micro only 1.23 ms; with a meso step 1.91 ms, 2.5 ms, 11.8 ms. Run alternately at
`70 40 65 1`, meso-step frames took 7.58 ms against 8.60 ms sleeping and 2.00 ms against 2.23
ms spinning, and micro-only frames 5.23 against 5.06 ms and 1.10 against 1.12 ms. Timers in the
step, not kept, found a meso step with the next one worked out ahead taking 0.35 ms on average
over 59 steps spinning: 0.07 ms working out which links to redo, 0.01 ms the first pass,
0.05 ms the intake, 0.19 ms the second pass, and 0.03 ms taking on the state and summing the
tallies. The probe's nine hashes at 20, 30 and 45 blocks a side matched the run before the
change.

At 216f428, `70 40 65 5` with `KINDS=1`: speed 100, meso alone, 4.46 ms on average, 99th
percentile 5.6 ms, worst 16.9 ms, sleeping, and 4.38 ms, 5.6 ms, 15.9 ms spinning. Speed 1
sleeping, 1.84 ms, 99th percentile 8.5 ms, worst 19.0 ms; micro only 5.37 ms, 99th percentile
8.0 ms, worst 19.0 ms; with a meso step 8.45 ms, 99th percentile 11.6 ms, worst 11.8 ms.
Spinning, 0.25 ms, 1.4 ms, 10.4 ms; micro only 0.73 ms, 99th percentile 1.0 ms; with a meso step
1.47 ms, 2.1 ms, 10.4 ms. Run alternately with a build of 5bb24e0 at `70 40 65 1`, micro-only
frames took 4.26 and 4.34 ms against 5.38 ms sleeping and 0.78 ms against 1.09 and 1.10 ms
spinning. A profile of micro-only frames spinning at 5bb24e0 found about 600 samples in the
micro step, 443 in the meso step worked out ahead and 108 in carrying routes on; at 216f428 the
threads working out ahead held about 107 samples against about 119 in the scope that runs both,
so each waits on the other. Visiting only occupied lanes in the micro step, and noting yields
only for lanes a vehicle is near, left the probe's hashes unchanged and frames no faster, and
was not kept. The probe's nine hashes at 20, 30 and 45 blocks a side matched the run before the
change.

At b72fd11, `70 40 65 5` with `KINDS=1`: speed 100, meso alone, 4.41 ms on average, 99th
percentile 5.5 ms, worst 16.2 ms, sleeping, and 4.38 ms, 5.5 ms, 16.2 ms spinning. Speed 1
sleeping, 1.82 ms, 99th percentile 8.5 ms, worst 13.3 ms; micro only 5.31 ms, 99th percentile
8.3 ms, worst 10.5 ms; with a meso step 8.53 ms, 99th percentile 12.2 ms, worst 13.3 ms.
Spinning, 0.26 ms, 1.4 ms, 10.5 ms; micro only 0.75 ms, 99th percentile 1.0 ms, worst 1.3 ms;
with a meso step 1.51 ms, 2.1 ms, 10.5 ms. A build that printed each speed-1 frame over a
threshold, not kept, found at 216f428 the micro-only frames over 12 ms sleeping at game 3930.3,
4020.3, 4065.3, 4110.3 and 4155.3 s, 13.1 to 19.4 ms, 15.3 or 60.3 s into the city's 90 s
cycle, about 1.3 s after its through greens start, which every signal shares with offset 0;
spinning, the frame at 3930.3 s took 6.1 ms, and the worst, 10.6 ms, was the frame the lens
opens in. Timers in the step, not kept, found 5.2 ms of that frame in `watch_conflicts`, with
1,747 vehicles, each on its own lane, crossing a line watched for conflicts in one step; at
b72fd11 no micro-only frame spinning took over 3 ms. In the frame the lens opens in, spawning
1,854 vehicles took 8.9 ms spinning, 3.7 ms drawing their routes and 4.8 ms inserting them;
in other steps spawning took 0.023 ms and carrying routes on 0.077 ms on average. The probe's
nine hashes at 20, 30 and 45 blocks a side matched the run before the change.

At 0577a42, 30 by 30 at three times the demand with a lens of 3,480 links over the whole city,
holding up to 15,176 vehicles, 4 game minutes at speed 1 after 65 at speed 100: micro-only
frames sleeping 10.78 ms, 99th percentile 16.0 ms, worst 20.5 ms; with a meso step 11.80 ms,
17.2 ms, 17.7 ms. Spinning, micro only 2.67 ms, 99th percentile 3.2 ms, worst 7.1 ms; with a
meso step 2.93 ms, 3.5 ms, 9.4 ms. Timers in the step, not kept, found about 1.08 ms a step in
spawning, which drew routes for 120 to 180 vehicles a step whose inserts all failed, each for
a vehicle on a lane leading in, none for the gap ahead; 0.64 ms in lane changes, over about
15,000 vehicles and 19,800 lanes beside them, of which 2,200 were not farther off course and
224 had room; and 0.36 ms in yields, 3,477 yielding lanes and 6,019 lanes given way evaluated.
At 39853b6: micro-only frames sleeping 9.52 ms, 99th percentile 13.6 ms, worst 15.2 ms; with a
meso step 10.42 ms, 16.3 ms, 17.0 ms; all frames 3.19 ms, 99th percentile 13.3 ms. Spinning,
micro only 1.86 ms, 99th percentile 2.3 ms, worst 4.0 ms; with a meso step 2.12 ms, 2.6 ms,
8.8 ms; all frames 0.63 ms, 99th percentile 2.2 ms. At 70 by 70, a lens of 6,240 links, 5
minutes: micro only sleeping 5.11 ms, 99th percentile 7.8 ms, worst 9.5 ms; with a meso step
8.28 ms, 11.8 ms, 12.9 ms; spinning 0.68 ms, 0.9 ms, 1.2 ms and 1.40 ms, 2.0 ms, 12.0 ms; meso
alone at speed 100 4.42 ms.

At 107d9ec, the same dense run: micro-only frames sleeping 9.51 ms, 99th percentile 13.7 ms,
worst 22.9 ms; with a meso step 10.10 ms, 15.7 ms, 16.3 ms; spinning 1.87 ms, 2.3 ms, 5.6 ms
and 2.16 ms, 2.6 ms, 9.0 ms; the lens filled in 70.6 to 73.9 ms. Timers in the step, not kept,
found `step_meso` 1.37 ms sleeping and 0.25 ms spinning, its count of vehicles near each link's
start 0.45 ms and 0.07 ms; spawn 0.45 ms spinning, of which 0.30 ms was the spawn speed's
bisection for about 140 links a step. Reading the near counts through micro's lanes instead
of one pass took 1.0 ms sleeping against 0.5 ms, and was not kept; nor was running the meso
work ahead after micro rather than beside it, which took the micro-only frames' worst sleeping
to 18.9 ms. At 860b045: micro-only frames sleeping 8.86 ms, 99th percentile 13.1 ms, worst
15.1 ms; with a meso step 9.36 ms, 14.1 ms, 14.6 ms; spinning 1.64 ms, 2.0 ms, 4.0 ms and
1.94 ms, 2.6 ms, 9.3 ms; filled in 34.9 ms. At 70 by 70, micro only sleeping 5.07 ms, 7.5 ms,
9.3 ms; with a meso step 8.29 ms, 11.5 ms, 11.9 ms; spinning 0.66 ms and 1.39 ms, worst
11.3 ms; filled in 3.3 ms. A build at 1d263c3, which found the spawn speed at each change of
density, took 1.77 ms on meso-step frames spinning at 70 by 70 against 1.42 ms at 107d9ec and
at 860b045, run back to back.

At 8c48463, at 70 by 70 with the speed-100 frames run back to back, the 11 frames routes took
effect in took 589 ms on average; timers, not kept, found each of the ten within the hour
waiting 609 to 656 ms in `join` on an assignment not yet finished, and 1.1 ms applying its
routes, the hour's turn not waiting. The assignment from the routes in effect took 1.38 s: 392
ms in `arcs_at` at its start and as much in settle's check, 225 ms in its one all-or-nothing,
the rest in finding the turns. At 62c7878 it took 0.44 to 0.46 s, the assignment from nothing
9.99 s against 11.44 s; run back to back the ten frames within the hour took 13 to 15 ms, about
10 ms of it copying meso in `start`, and the hour's turn 3,862 ms, waiting on the next hour's
assignment, which had taken 24.4 s beside the frames. With the speed-100 frames paced (`PACE`,
at 20eec69), the frames routes took effect in took 14 to 20 ms and 25 ms at the hour's turn at
8c48463, and 15 to 19 ms and 26 ms at 62c7878, but for 6 ms at game 3300 s, the one after which
no assignment within the hour starts; at 5eac1b4 4 to 6 ms and 16 ms, meso alone 5.47
ms a frame, 99th percentile 7.7 ms. Unpaced at 5eac1b4 the hour's turn took 3,876 ms and the
others under 10 ms; the speed-1 lens of 6,240 links, sleeping, took 4.90 ms on micro-only
frames and 7.07 ms on frames with a meso step, its frame with routes taking effect 10 ms.

At b30e0d6, at 70 by 70, timers not kept found the assignment from nothing in 35 rounds of
Frank–Wolfe over its three settling runs, 7.58 s of it in all-or-nothing, about 215 ms each,
0.65 s in the line search, and about 105 ms in each arcs_at. It took 8.40 s at cb8873b, 3.42 s
at 7f21ceb, where all-or-nothing took about 59 ms, of which about 24 ms was adding the flows
on one thread and the line search 0.71 s in all, and 3.29 s at dd76c19, against 3.47 s at
7f21ceb run beside it; the assignment from the routes in effect 0.27 s. With 2, 8 and 16
origins a core at a time it took 3.44, 3.48 and 3.70 s against 3.42 s at 4. Built and
assigned, the city took 5.3 s against 14.5 s. At cb8873b and 7f21ceb, run back to back, at
speed 100 unpaced the hour's turn took 2,367 ms and 10 ms; frames with a meso step 4.41 and
4.49 ms, 99th percentile 5.7 and 8.1 ms, worst 16.4 and 18.2 ms. Paced (`PACE`), the frames
took 5.53 and 6.22 ms, worst 17.1 and 15.6 ms, the hour's turn 14 and 16 ms. At speed 1 with
the lens of 6,240 links, sleeping, while the next hour's assignment ran from the hour's turn,
micro-only frames took 4.67 and 5.02 ms, worst 9.4 and 10.0 ms, and frames with a meso step
6.83 and 7.79 ms, worst 11.5 and 12.0 ms. The machine has 12 cores, 8 of them performance
cores.

At 5b67bbb the crowd example times 5,000 walkers on the micro tier after 30 game seconds of
settling, over 60 game seconds of 0.05 s steps on the game's pedestrian defaults. On all 12
cores a plaza at 0.5, 1 and 2 a square metre took 0.65, 1.11 and 1.73 ms a step on average,
99th percentile 0.80, 1.36 and 2.08 ms, worst 0.86, 1.42 and 2.18 ms; a 4 m corridor at 1, 2
and 3 took 0.65, 1.06 and 1.32 ms, worst 0.85, 1.45 and 1.76 ms. On one thread the plaza at
0.5 and 2 took 3.85 and 11.61 ms, worst 4.24 and 12.24 ms, and the corridor at 1 and 3 took
3.89 and 8.79 ms, worst 4.45 and 9.84 ms. No step was stopped at a wall, and no walker ended
outside. With the ellipse step at 2 s and walls held, 1,276,524 steps were stopped at a wall
in the corridor at 3, and 4,261 in the plaza at 1; at 0.5 s, 20,547 and 2. Before walls were
held, at 2 s, 20 s after settling, the corridor at 2 had 3,519 walkers outside and the plaza
at 1 had 997; at 0.25 s none in any layout.

At 9a7d4ae the scale example steps 5,000 walkers in a plaza 71 m across at 1 a square metre,
settled for 30 game seconds, beside the lens, once for each micro step a frame carries, the
walkers' step counted in the frame's time. At 30 by 30 with a whole-city lens of 3,480 links
and up to 2,599 vehicles on micro, at speed 1 for 3 game minutes, sleeping, frames of micro
alone took 2.88 ms without walkers, 99th percentile 4.4 ms, worst 5.3 ms, and 7.82 ms with
them, 99th percentile 11.7 ms, worst 13.4 ms; frames with a meso step 3.90 ms, worst 7.3 ms,
and 8.29 ms, worst 12.4 ms; the walkers' step 5.14 ms on average, 99th percentile 8.34 ms,
worst 10.61 ms. Spinning, with walkers, frames of micro alone took 2.09 ms, worst 3.1 ms,
frames with a meso step 2.31 ms, worst 7.3 ms, and the walkers' step 1.71 ms, worst 2.42 ms.
At three times the demand, up to 8,062 vehicles on micro, sleeping, frames of micro alone
took 6.22 ms without walkers, worst 11.4 ms, and 9.45 ms with them, 99th percentile 14.6 ms,
worst 17.5 ms; frames with a meso step 7.18 ms and 9.99 ms, worst 11.4 and 15.1 ms; the
walkers' step 3.67 ms, worst 7.98 ms. Spinning, with walkers, frames of micro alone took
2.65 ms, worst 3.5 ms, frames with a meso step 2.94 ms, worst 9.4 ms, and the walkers' step
1.71 ms, worst 2.44 ms. No step was stopped at a wall, and no walker ended outside.

At 58e49c3 the crowd example runs on the pack's ellipse step, 2 s, with borders' pushes
unweighted. On all 12 cores, over 60 game seconds of 0.05 s steps, a plaza at 0.5 and 1 a
square metre took 1.14 and 1.51 ms a step on average, worst 1.54 and 2.08 ms; a 4 m corridor at
1, 2 and 3 took 0.84, 1.29 and 1.75 ms, worst 1.07, 1.64 and 2.34 ms. Steps stopped at a wall
were 70 and 1,502 in the plaza, and 38,587, 376,203 and 1,200,271 in the corridor; no walker
ended outside. Walkers' mean speeds were 1.04 and 1.30 m/s in the plaza and 1.53, 1.61 and
1.61 m/s in the corridor, where at 0.25 s they were 1.06 and 0.76, and 1.16, 0.86 and 0.52.

At 1d062a6d sim-core routes by conjugate Frank–Wolfe. The scale example with 1 warm-up and 1
speed-1 minute, run at 4ee17453 and then at 1d062a6d one after the other: at 70 by 70 junctions,
19,880 links, 178,500 dwellings beyond the gates and 99,432 origin–destination pairs in the
busiest hour, built and assigned in 329.4 s against 316.1 s; one assignment from nothing 35.36 s,
gap 1.8e-4 at the 200-iteration cap, against 35.94 s, 1.3e-4 at the cap; from its own routes
16.24 s, 1.1e-4 at the cap, against 8.32 s, 9.9e-5 after 91 iterations. At 30 by 30, 3,720
links and 24,072 pairs, built and assigned in 29.5 s against 23.4 s; from nothing 8.79 s, 1.1e-4
at the cap, against 6.87 s, 9.9e-5 after 108; from its own routes 0.71 s, 9.9e-5 after 21,
against 0.29 s, 9.6e-5 after 1. At 30 by 30 and demand ×3, built and assigned in 49.3 s against
49.4 s; from nothing 13.44 s, 3.9e-4 at the cap, against 13.40 s, 2.5e-4; from its own routes
4.48 s, 2.8e-4, against 4.48 s, 1.7e-4, both at the cap. Frames at speed 100 and speed 1 took
what they did at 4ee17453 to within 0.1 ms on average.
