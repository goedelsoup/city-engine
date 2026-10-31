---
name: city-engine braking probe
description: An example that runs the starter city on the lens, reads each micro vehicle's braking step by step from its speed, and splits the steps braking harder than the stop decision's deceleration by what held the vehicle.
type: report
location:
  - kind: file
    value: crates/game/examples/brake-probe.rs
---

Run with `cargo run --release -p game --example brake-probe -- [minutes]`. "A vehicle's braking
in a step is the speed it lost over the step's length, read from its speed the step before;
micro's log keeps the hardest acceleration the IDM asked for, which a vehicle that comes to a
stop in the step does not wholly apply, and that is printed beside it." It counts the steps
braking above the IDM set's b, 1.086 m/s², and calls a step hard above the stop decision's
deceleration, 3.07 m/s², both as the game loads them; each hard step is put in the first that
held of "a vehicle changed on to its lane ahead of it" or "it changed lane", each within the
last 1 s, a window the probe chose, "held for walkers", "giving way", "stopping at a line", "its
leader within s0", and "none of those". "A probe; output is evidence about the engine, never
about cities." It reads micro's changed_lanes, held_for_walkers, giving_way and close_gaps
records, sim-core as at 553193a.

At 49648e6, over 60 minutes with SEED 1 to 36, summed over the seeds: from 17:00 with walkers,
504,627,757 vehicle-steps, 53,260,197 above b (10.6%), 52,296 hard (1.04 in 10,000); "stopping
at a line" 38,524 of them, "it changed lane" 4,585, "held for walkers" 4,134, "none of those"
4,065, "giving way" 690, "a vehicle changed on to its lane ahead of it" 298. From 07:00 with
walkers, 345,489,350, 40,724,676 above b (11.8%), 40,568 hard (1.17 in 10,000); "stopping at a
line" 30,937, "held for walkers" 3,795, "it changed lane" 2,968, "none of those" 1,754, "giving
way" 839, the cut-in 275. From 17:00 with NOWALK, 296,764,394, 47,450,918 above b (16.0%), 44,345
hard (1.49 in 10,000); "stopping at a line" 38,694, "it changed lane" 3,047, "giving way" 1,404,
"none of those" 827, the cut-in 373. At SEED 1 from 17:00 with walkers the median speed the step
before was 17.59 m/s for "stopping at a line" and 0.82 m/s for "held for walkers".

The hardest braking in a draw, over the 36: from 17:00 with walkers a median of 19.05 and at
most 26.67 m/s², the hardest the IDM asked for a median of 26.61 and at most 29.64, above the
braking applied at 22 seeds; held at 21 seeds by "held for walkers" and 15 by "stopping at a
line", whose own hardest had a median of 19.05 and 17.68 m/s². From 07:00 with walkers a median
of 19.05 and at most 26.67, the IDM's a median of 26.01 and at most 29.64, above at 21 seeds;
held at 17 by walkers, 18 by a line and 1 by "none of those", their own medians 17.08 and 15.31.
From 17:00 with NOWALK a median of 7.77 and at most 14.84 m/s², the IDM's the same at every seed;
held at 35 by a line and 1 by "giving way".

At c6e12d0 it splits the hard steps "stopping at a line" again, by whether the line is on the
vehicle's own lane ("its line on a lane ahead" if not), whether a vehicle is ahead of it on its
lane and whether micro held that one for walkers, and whether the line is amber; the other lines
are unchanged, as at SEED 5 from 17:00 with and without walkers. Over 60 minutes with SEED 1 to
36, summed: from 17:00 with walkers, of 38,524, "none ahead on its lane, the line amber" 33,411,
"one ahead on its lane not held for walkers, the line amber" 4,632, the same with "the line not
amber" 355, "its line on a lane ahead, the line amber" 126; from 07:00 with walkers, of 30,937,
28,187, 2,562, 30 and 154, with "its line on a lane ahead, the line not amber" 4; from 17:00 with
NOWALK, of 38,694, 38,633, 3, none and 58. No line "one ahead on its lane held for walkers" was
printed. A draw's hardest in "none ahead on its lane, the line amber" had a median of 17.68 and
at most 19.22 m/s² from 17:00 with walkers, above 10 at all 36 seeds; 15.31 and 21.75 from 07:00,
above 10 at all 36; 7.77 and 14.84 without walkers, above 10 at 10. In every other group a
draw's hardest was at most 6.89 m/s² but for one draw's 10.46 from 07:00. The mean over the
seeds of that group's median speed the step before was 17.60, 17.88 and 18.12 m/s, and of its
median braking 3.81, 3.75 and 3.82 m/s².

At be84d07 it splits "none ahead on its lane, the line amber" again by when the vehicle decided
to stop: "before the line was last green", "at the amber's first step" (micro reads a line at the
time a step starts, so that decision shows two steps after the line was last green), or "later
in the amber", with the median speed as it decided, how many decided on the line's own lane and
their distance to the line then over the stop decision's x_c, and the braking and speed before of
the group's hardest step. The other lines are unchanged, as at SEED 5 in all three settings.
Over 60 minutes with SEED 1 to 36, summed: from 17:00 with walkers, of 33,411, at the first step
31,531 (31,358 on the line's lane), before the line was last green 1,866 (72), later 14 in 5
draws; from 07:00 with walkers, of 28,187, 25,645 (25,510), 2,541 (76), 1; from 17:00 with
NOWALK, of 38,633, 36,048 (35,913), 2,585 (none), none. Those deciding at the first step on the
line's lane were then at a median of 1.14 to 1.22 x_c in a draw and at least 1.02, at a mean of
the draws' median speeds of 18.6 to 18.9 m/s. A draw's hardest step in the whole group was above
10 m/s² at all 36 draws with walkers from 17:00 and from 07:00, and every one at a speed the step
before of 1.04 to 1.91 m/s; held by the first-step decisions at 33 and 29 draws, by those from
before the line was last green at 3 and 7. Without walkers it came at 1.33 to 3.34 m/s the step
before at 14 draws, among them all 10 at which it was above 10 m/s², and at 19.35 to 19.98 m/s,
below 10, at the other 22.
Of the decisions from before the line was last green a draw's hardest was at most 18.02 and
18.38 m/s² with walkers and 7.99 without; the 14 later decisions at most 4.99.

At f7137e8 it splits "none ahead on its lane, the line amber" once more by whether micro held
the vehicle for walkers at any step since its line last turned green ("held for walkers"), or
else it gave way since then with a crossing it would drive over in use, as micro's giving_way
record says, or else with none in use, or "neither held nor giving way"; the steps since include
the amber's. The other lines are unchanged, as at SEED 5 in all three settings. Over 60 minutes
with SEED 1 to 36, summed: from 17:00 with walkers, of 33,411, held for walkers 1,020, giving way
with a crossing in use 2,034, with none 3,119, neither 27,238; from 07:00, of 28,187, 1,144,
1,424, 2,451, 23,168; from 17:00 with NOWALK, of 38,633, giving way 3,990 and neither 34,643. The
mean over the draws of the median speed the step before was about 10 m/s held for walkers, 6.8
and 7.3 m/s giving way with a crossing in use, and 16.8 to 18.1 m/s in the other groups. A
draw's hardest in the whole group came from 17:00 with walkers from held for walkers at 9 draws,
giving way with a crossing in use at 25 and with none at 2, every one above 10 m/s²; from 07:00
at 7, 29 and none, every one above 10; without walkers from giving way at 17 draws, all 10 of
those above 10 among them, and from neither at 19, none above 10. Over the 108 draws a draw's
hardest in "neither held nor giving way" was above 10 m/s² once, 18.63 m/s² from 17:00 with
walkers, and otherwise at most 8.00.

The split by when a vehicle decided, at be84d07 and f7137e8, kept the first decision a vehicle
took until it saw that vehicle's decision cleared, so a vehicle whose decision moved from one
line to another without the probe seeing it cleared between was dated by the first; that is what made the group
"before the line was last green" above, and its counts are void. At d4e851f the probe records a
decision afresh whenever its line changes, counts those taken in a step the vehicle changed lane,
and prints the vehicle-steps at which a vehicle kept a decision to stop while its line was green
past the step it turned, micro reading a line at a step's start and so releasing one a step
late. The lines before the split are unchanged, as at SEED 5 in all three settings. Over 60
minutes with SEED 1 to 36: no vehicle-step kept a decision through a green past that step, in
any setting. Of "none ahead on its lane, the line amber", from 17:00 with walkers 33,397 of
33,411 decided at the amber's first step and 14 later; from 07:00 28,186 of 28,187 and 1; from
17:00 with NOWALK all 38,633 at the first step. None decided as it changed lane. Those deciding
at the first step on the line's lane were then at a median of 1.14 to 1.20 x_c in a draw and at
least 1.02. A draw's hardest in the group was above 10 m/s² at all 36 draws in both settings
with walkers and at 10 without, every one at the first-step decisions and at a speed the step
before of at most 1.91 m/s with walkers and 2.85 m/s without.

At b0b10bc it splits "none ahead on its lane, the line amber" again by whether the vehicle was
within the IDM set's s0, 2.983 m, of its line the step before, with the median distance then; a
vehicle on another lane the step before is left out. The other lines are unchanged, as at SEED
5 in all three settings. Over 60 minutes with SEED 1 to 36, summed: from 17:00 with walkers, of
33,411, within s0 1,617 and beyond 31,648, 146 left out; from 07:00, of 28,187, 1,189 and 26,816,
182 left out; from 17:00 with NOWALK, of 38,633, 49 in 13 draws and 38,361, 223 left out. Within
s0 the draws' median distance was 2.49 to 2.98 m and the mean of their median speeds the step
before 0.75, 0.75 and 0.99 m/s; beyond it 78.5 to 91.1 m and 17.7 to 18.1 m/s. A draw's hardest
in the group was within s0 at all 36 draws in both settings with walkers, every one above
10 m/s²; without walkers at 11 draws, 9 of them above 10, and beyond s0 at 25, 1 of them above
10. Beyond s0 a draw's hardest was above 10 m/s² at 3, 1 and 2 draws and at most 12.85, 10.74
and 10.22 m/s².

At a896754 the split by distance to the line against s0 also gives how many came to a stand in
the step, whether the hardest did, and the most of those that did not; a vehicle that came to a
stand lost all its speed the step before over the step's length, so its braking is that speed
over the step. The other lines are unchanged, as at SEED 5 in all three settings. Over 60
minutes with SEED 1 to 36: within s0, of 1,617 from 17:00 with walkers 22 came to a stand, of
1,189 from 07:00 11, of 49 without walkers none; beyond s0 none in any setting. At no draw in any
setting did the hardest come to a stand, so a draw's most among those that did not was its
hardest: within s0 a median of 17.51, 15.31 and 12.17 m/s² and at most 19.22, 21.75 and 14.84.

At 31c3c4f, over the hard lone amber stops that did not come to a stand, on either side of s0,
it gives the median and largest gap between the braking applied and the deceleration the
game's IDM set asks at the vehicle's speed the step before toward a standing obstacle at its
distance to the line then, to four places. The other lines are unchanged, as at SEED 5 in all
three settings. Over 60 minutes with SEED 1 to 36 every one of the 193 lines printed, 72 from
17:00 with walkers, 72 from 07:00 and 49 without walkers, gave a median and a largest gap of
0.0000 m/s². The game's IDM set, read at the probe's start, was v0 19.99 m/s, T 1.114 s, a
3.814 m/s², b 1.086 m/s², δ 4, s0 2.983 m, s1 0 and length 5 m, "lankershim-2005-pooled-fit".

At dfb860e the hard lone amber stops within s0 of the line the step before are split again by
what held them since the line turned green, by the same order as the since-green split, and by
whether that hold lasted to the line's last green step or after it, with the hardest of each.
The other lines are unchanged, as at SEED 5 in all three settings. Over 60 minutes with SEED 1
to 36, from 17:00 with walkers, of 1,617: giving way with a crossing in use 1,085 at all 36
draws, the draw's hardest in it above 10 m/s² at 35; held for walkers 452 at all 36, above 10 at
26; giving way with none in use 74 at 21, above 10 at 10; neither 6 at 3. From 07:00, of 1,189:
744 at 36, above 10 at 34; 439 at 36, above 10 at 20; 6 at 2, none above 10; neither none.
Without walkers all 49 gave way with none in use, at 13 draws, above 10 at 9. In no setting and
no draw did a hold last to the line's last green step: every one had ended while the line was
still green. Both times are the end of the step on the same clock, and a hold going on into the
amber would have counted as lasting.

At 6d8242d, under each split of the stops within s0 by what held them, a line gives how long
before the line's last green step the vehicle was last held or giving way, and how far into the
amber it braked that hard, each as a median, least and most. The other lines are unchanged, as
at SEED 5 in all three settings. Over 60 minutes with SEED 1 to 36: held for walkers, a draw's
median was 0.25 to 0.50 s at 71 of 72 draws with walkers and 12.75 s at the other, least 0.20 and
most 30.70 s; giving way with a crossing in use, draws' medians of 4.75 to 10.25 s from 17:00
and 3.10 to 9.95 s from 07:00, least 2.20 and most 18.60 s; giving way with none in use, draws'
medians of 0.15 to 0.60 s in every setting. In every split and setting the hard step came 0.10 to
0.25 s into the amber, the draws' medians 0.10 to 0.20 s.

At 7b48b27, under each split of the stops within s0 by what held them, a line gives how long
before the line's last green step the vehicle last had a vehicle ahead on its own lane and was
last at a stand, as a median, least and most over those that had, and how many never had. The
other lines are unchanged, as at SEED 5 in all three settings. Over 60 minutes with SEED 1 to
36: giving way with a crossing in use, of 1,085 from 17:00 and 744 from 07:00, the last at a
stand came a draw's median of 0.25 to 0.50 and 0.30 to 0.60 s before, least 0.15 and most 24.90
and 24.25 s, and 25 and 36 never stood; the last with a vehicle ahead on the lane a draw's median
of 23.20 to 59.40 and 23.20 to 168.80 s before, least 12.00 and 13.45 s, and 414 and 335 never
had one. Held for walkers, of 452 and 439, the last stand came a draw's median of 0.25 to 0.45 s
before in both, least 0.20 and 0.15 and most 0.65 and 0.90 s, and 0 and 3 never stood; the last
vehicle ahead at least 8.80 and 13.15 s before, 61 and 115 never. Giving way with none in use,
the last stand came a draw's median of 0.30 to 24.95 s before in all three settings, and the
last vehicle ahead at least 5.15 s before.

At 4cd58ae, under each split of the stops within s0 by what held them, a line counts what was
ahead of each vehicle at its last stand. The other lines are unchanged, as at SEED 5 in all
three settings. Over 60 minutes with SEED 1 to 36, of those that had given way with a crossing
in use, 1,085 from 17:00 and 744 from 07:00: giving way with none in use 1,032 and 686, a vehicle
on the next lane 15 and 9, a vehicle on their own lane 8 and 4, none of those 1 and 3, never at a
stand 29 and 42; held for walkers or giving way with a crossing in use at that stand, none.
Held for walkers, of 452 and 439: still held 351 and 377, giving way with none in use 84 and 56,
a vehicle on the next lane 13 and 3, otherwise 4 and 3. Giving way with none in use, of 74, 6 and
49: still giving way 21, 0 and 14, a vehicle on their own lane 38, 4 and 13, never at a stand 14,
2 and 22. No vehicle in any split had the next lane outside micro.

That voids a reading of the lines at 6d8242d and 7b48b27. Their time "last held" for a split is
the last time of that split's own hold, so for those that had given way with a crossing in use
it is the last time a crossing was in use as they gave way, not the last time they gave way.
Those times are as printed; they do not say the vehicles had stopped giving way.

At 653e3b9, under each split of the stops within s0 by what held them, two lines time the lanes
the vehicle's lane gives way to and place its last stand. The other lines are unchanged, as at
SEED 5 in all three settings. Over 60 minutes with SEED 1 to 36, in every split and setting,
the lanes given way to that have a stop line were last green on the same step as the vehicle's
own line, 0.00 s before it in every draw; none gave way only to lanes with no line. Of those held
for walkers, 356 of 452 from 17:00 and 363 of 439 from 07:00 were on lanes that give way to
none. At their last stand on their line's lane, those held for walkers, 446 and 436 of them,
stood 1.969 to 2.983 m short of the line, and those that had given way with a crossing in use,
1,048 of 1,085 and 698 of 744, 2.122 to 2.982 m short; the rest stood last on another lane or
never. The draws' medians of the time from the last stand to the line's last green step were
0.25 to 0.50 s for both groups in all 36 draws from 17:00 and 0.25 to 0.60 s from 07:00; for
those that had given way with none in use, 0.30 to 24.95 s, 8 of 24 draws within 1.25 s.
