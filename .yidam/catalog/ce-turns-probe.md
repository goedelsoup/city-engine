---
name: city-engine turns probe
description: An example that runs the starter city on the lens and counts the turns micro's vehicles take, their lane changes and missed turns, and how far their turning shares are from meso's.
type: report
location:
  - kind: file
    value: crates/game/examples/turns-probe.rs
---

Run with `cargo run --release -p game --example turns-probe`. It "Runs the starter city on the
lens, counting the turns micro's vehicles take, their lane changes and the turns they miss, and
how far their turning shares are from meso's". "A probe; output is evidence about the engine,
never about cities."

At main 487c62a it printed "lane changes 55784, for routes 1692, missed turns 14; micro's turns
differ from meso's by 0.047". On sim-core at dfcefb5, "lane changes 71220, for routes 1778,
missed turns 20; micro's turns differ from meso's by 0.047".
On sim-core at e750323, "lane changes 3195, for routes 1768, missed turns 17; micro's turns
differ from meso's by 0.047".

On sim-core at 5233803 the course rule was tried two other ways, uncommitted, in
MicroSim::onward. Trial A, one link: `leads_on` replaced by `|_l: LaneId| true`, so a lane is
on course if it leads to the link the route takes next at all. Trial B, one change back:
`let direct = |l: LaneId| after.is_none_or(...)` as `leads_on` was, and `leads_on` replaced by
`|l: LaneId| direct(l) || self.beside(l).any(direct)`, so a lane is on course too if it leads
onto a lane of the next link beside one that leads on. The probe printed, for A then B: "lane changes 4317, for routes 2195,
missed turns 118; micro's turns differ from meso's by 0.055" and "lane changes 3584, for routes
1898, missed turns 76; micro's turns differ from meso's by 0.049", against "3195, for routes
1768, missed turns 17" and 0.047 as committed.

On sim-core at 73b90df, with the trial of a lane change asking s0 of room described in
[the close probe](ce-close-probe.md): "lane changes 3223, for routes 1873,
missed turns 17; micro's turns differ from meso's by 0.043", against "3195, for routes 1768,
missed turns 17" and 0.047 as committed.

The probe runs from the city's busiest hour, 17:00, without walkers, over 30 minutes unless
given more; it has done so since 9721d23, so every count above is of 30 minutes, though the two
trials above were recorded as over 60. At 48c7089, on sim-core at 3e87e5c, over 30 minutes it
printed "lane changes 3195, for routes 1768, missed turns 17; micro's turns differ from meso's
by 0.047", and over 60 "lane changes 6398, for routes 3606, missed turns 43; micro's turns
differ from meso's by 0.052" and "60 min: micro 105.5 s; meso on its own shares 104.9 s, on
micro's 102.8 s". Trial A re-run there, uncommitted, gave "lane changes 4317, for routes 2195,
missed turns 118; micro's turns differ from meso's by 0.055" over 30 minutes, as recorded, and
"lane changes 8675, for routes 4393, missed turns 260; micro's turns differ from meso's by
0.061" over 60.

At 7b8e678 the probe also prints how far micro's turns are "against the shares in force as each
vehicle left its link", for the game sets the next hour's shares at the hour turn, so a run of
60 minutes from 17:00 ends on 18:00's. Over 30 minutes it printed "micro's turns differ from
meso's by 0.047" and "against the shares in force as each vehicle left its link: 0.047"; over
59, "lane changes 6300, for routes 3550, missed turns 40; micro's turns differ from meso's by
0.032" and 0.032 against those in force; over 60, "lane changes 6398, for routes 3606, missed
turns 43; micro's turns differ from meso's by 0.052" and "against the shares in force as each
vehicle left its link: 0.032". Over 59 minutes with SEED 2, 3 and 4 it printed 0.029, 0.038 and
0.029, both ways, and 40, 21 and 29 missed turns. Its first line, by left, straight and right,
gives micro took, meso's shares of what micro turned, and drawn; over 59 minutes, seed 1,
"(3592.0, 3675.41…, 3699.0), (4307.0, 4110.95…, 4363.0), (3540.0, 3652.63…, 3639.0)", and with
seeds 2 to 4 drawn straight on exceeded meso's shares by 83, 113 and 87, against 252.

The drawn column above sat beside meso's shares of what micro turned, which weights each link
by the vehicles micro turned out of it, not by the routes drawn through it. At 53a5af9 the probe
also prints "meso's shares of what was drawn" and "drawn routes against meso's shares:
chi-square", Pearson's over each link's movements. Over 59 minutes with SEED 1 to 6, drawn
straight on against meso's shares of what was drawn was 4363 against 4202.5, 4265 against
4265.1, 4227 against 4200.9, 4251 against 4244.3, 4222 against 4258.9 and 4172 against 4180.8,
and the chi-square 86.6, 84.6, 111.1, 77.3, 82.8 and 91.4, each "on 72 degrees of freedom";
over 30 minutes, 89.8 on 72.

Trials, uncommitted, on the same runs. The draws pooled over the six seeds, with each seed's
expected counts summed, gave a chi-square of 69.1 on 72. Split by a draw's place in its path,
the six seeds summed to 166.8 on 144 for the first movement, 292.3 on 240 for the second and
333.8 on 288 for the third. A count added to Lens::spawn, of routes inserted and of routes
drawn and thrown away when MicroSim::insert found no room, gave "spawns kept, discarded:
(3786, 0)" with SEED 1, 2 and 3. Taking each link's expected draws from the shares in force
when each route was drawn, rather than at the run's end, left every chi-square as it was.

At 5188514 the probe draws each link's vehicles again by the shares in force as they left it,
400 times, and prints the distance "by sampling alone" with its 5th and 95th percentiles. Over
30 minutes: "against the shares in force as each vehicle left its link: 0.047" and "by sampling
alone: 0.042, 5th to 95th percentile 0.036 to 0.048". Over 60: 0.032 and "0.029, 5th to 95th
percentile 0.025 to 0.034". Over 59 with SEED 1 to 6, against the shares in force, 0.032,
0.029, 0.038, 0.029, 0.031 and 0.035, and by sampling alone 0.030, 0.029, 0.029, 0.029, 0.029
and 0.030, each "5th to 95th percentile 0.025 to 0.034".

At 5188514, over 59 minutes with SEED 7 to 26: "drawn routes against meso's shares:
chi-square" 66.9, 57.0, 43.2, 65.5, 76.2, 85.4, 80.8, 69.2, 67.5, 70.7, 70.6, 76.8, 61.6, 90.1,
64.3, 62.7, 70.9, 73.5, 85.5 and 59.1, each on 72 degrees of freedom, a mean of 69.9; against
the shares in force, 0.027, 0.026, 0.022, 0.028, 0.033, 0.033, 0.030, 0.028, 0.027, 0.028,
0.031, 0.030, 0.027, 0.035, 0.030, 0.028, 0.029, 0.028, 0.034 and 0.025, a mean of 0.029; by
sampling alone 0.029 for all but one, 0.030, with the 5th to 95th percentile 0.025 to 0.034 for
sixteen; and 40, 29, 32, 34, 31, 35, 45, 17, 34, 39, 30, 41, 30, 27, 38, 42, 34, 29, 33 and 21
missed turns.

At 357a9ca, over 30 minutes with SEED 1 to 8, the committed course rule and trials A and B,
re-applied uncommitted to MicroSim::onward as described above, printed missed turns of 17, 16,
13, 16, 20, 13, 19 and 12 as committed; 118, 120, 133, 134, 119, 133, 124 and 137 with A; and
76, 68, 68, 65, 69, 54, 62 and 68 with B, means of 15.8, 127.3 and 66.3. Against the shares in
force they printed 0.047, 0.037, 0.047, 0.039, 0.041, 0.044, 0.042 and 0.040 as committed; 0.055,
0.049, 0.045, 0.045, 0.051, 0.054, 0.056 and 0.045 with A; and 0.049, 0.042, 0.043, 0.044, 0.050,
0.047, 0.047 and 0.041 with B, means of 0.042, 0.050 and 0.045.

At 21f7f24, over 60 minutes with SEED 1 to 12, it printed "drawn routes against meso's shares:
chi-square" 307.6, 365.2, 336.2, 292.0, 263.9, 321.7, 280.5, 283.4, 313.5, 281.2, 300.6 and
213.1 on 72 degrees of freedom; "missed turns" 43, 41, 22, 29, 35, 19, 40, 30, 32, 37, 32 and
35; "micro's turns differ from meso's by" 0.052, 0.055, 0.059, 0.050, 0.048, 0.057, 0.053,
0.049, 0.051, 0.050, 0.053 and 0.047, and against the shares in force 0.032, 0.028, 0.038,
0.030, 0.031, 0.035, 0.027, 0.026, 0.023, 0.028, 0.033 and 0.032. With the lens holding back a
vehicle whose start lane does not lead on to the next lane of its drawn path, the trial the
[first probe](ce-first-probe.md)'s entry records, re-applied uncommitted to sim-core's `spawn`,
every line was the same at every seed. The same build gave the first probe, which has walkers,
"off course 0" from 17:00 with SEED 4, against 22 without the trial.

At 6e0b5f3 it takes WALKERS, which puts walkers on the lens's crossings as the game does; without
it the output is as before. Over 59 minutes with SEED 1 to 12 it printed, without walkers, "drawn
routes against meso's shares: chi-square" 86.6, 84.6, 111.1, 77.3, 82.8, 91.4, 66.9, 57.0, 43.2,
65.5, 76.2 and 85.4, a mean of 77.3; against the shares in force 0.032, 0.029, 0.038, 0.029,
0.031, 0.035, 0.027, 0.026, 0.022, 0.028, 0.033 and 0.033, a mean of 0.030; and 40, 40, 21, 29,
33, 19, 40, 29, 32, 34, 31 and 35 missed turns. With WALKERS, chi-square 61.4, 77.4, 58.6, 83.3,
66.1, 68.0, 81.7, 65.7, 74.6, 51.8, 69.4 and 65.8, a mean of 68.7; against the shares in force
0.037, 0.035, 0.035, 0.040, 0.037, 0.035, 0.040, 0.033, 0.036, 0.034, 0.040 and 0.037, a mean of
0.037; and 132, 175, 162, 213, 137, 173, 169, 171, 186, 160, 145 and 165 missed turns. By sampling
alone it printed 0.029 or 0.030 at every seed with walkers or without, with the 5th to 95th
percentile 0.024 to 0.026 and 0.034 to 0.035. With WALKERS and the hold re-applied uncommitted,
as above, chi-square 64.8, 92.5, 94.2, 63.6, 66.1, 66.3, 78.9, 103.6, 67.2, 53.7, 73.9 and 94.1,
a mean of 76.6; against the shares in force 0.039, 0.039, 0.039, 0.035, 0.037, 0.035, 0.034,
0.038, 0.034, 0.035, 0.042 and 0.042, a mean of 0.037; and 133, 171, 131, 147, 137, 136, 163,
165, 113, 143, 134 and 159 missed turns. Seed by seed, the hold less the run without it is a
mean of 7.9 in chi-square, with a standard error of 5.1, 0.0008 against the shares in force,
with a standard error of 0.0011, and −21.3 missed turns, with a standard error of 7.3. Over 60
minutes from 17:00 the probe weighs the run against 18:00's shares, which the game sets at the
hour turn; over 59 its two distances are the same.

At 8640509, over 59 minutes with WALKERS and SEED 13 to 36, it printed missed turns of 147, 138,
145, 176, 125, 176, 172, 163, 190, 167, 190, 175, 137, 154, 148, 188, 127, 178, 182, 188, 128,
173, 135 and 152, a mean of 160.6; against the shares in force 0.031, 0.035, 0.037, 0.034,
0.039, 0.035, 0.043, 0.039, 0.040, 0.037, 0.032, 0.034, 0.038, 0.037, 0.036, 0.033, 0.030,
0.036, 0.036, 0.039, 0.030, 0.035, 0.040 and 0.034; and "drawn routes against meso's shares:
chi-square" 71.4, 73.7, 79.4, 57.6, 70.4, 52.4, 94.3, 63.3, 71.4, 76.4, 62.9, 80.9, 80.0, 65.4,
65.3, 66.0, 70.4, 76.3, 65.2, 60.4, 43.2, 76.6, 79.3 and 63.7. With the hold re-applied
uncommitted, as above: missed turns 169, 136, 135, 150, 146, 145, 136, 139, 146, 176, 170, 160,
132, 140, 138, 172, 120, 173, 173, 141, 138, 143, 135 and 148, a mean of 148.4; against the
shares in force 0.034, 0.037, 0.040, 0.032, 0.041, 0.040, 0.042, 0.035, 0.036, 0.040, 0.034,
0.032, 0.037, 0.036, 0.036, 0.040, 0.030, 0.035, 0.039, 0.041, 0.030, 0.035, 0.040 and 0.036;
chi-square 70.7, 64.0, 93.1, 64.2, 86.8, 83.3, 103.1, 63.7, 65.6, 84.7, 72.9, 69.1, 64.3, 58.1,
83.8, 102.2, 53.4, 67.8, 84.0, 100.7, 52.5, 59.4, 79.3 and 67.0. Seed by seed over these 24, the
hold less the run without it is −12.2 missed turns, with a standard error of 3.7; 0.0008 against
the shares in force, 0.0005; and 5.3 in chi-square, 3.3. Pooled with SEED 1 to 12 above, over
36: −15.3 missed turns, with a standard error of 3.5, fewer at 29 seeds and more at 5; 0.0008
against the shares in force, 0.0005; 6.2 in chi-square on a mean of 69.2 without the hold,
2.7.

At 7a0b346 it prints too how far the turns micro's vehicles meant to take, their paths' next
links as they left each link, are from the shares in force as they left it, as "the turns they
meant to take against the same"; the other lines are unchanged. Over 59 minutes with SEED 1 to
36, without walkers, against the shares in force 0.032, 0.029, 0.038, 0.029, 0.031, 0.035, 0.027, 0.026, 0.022, 0.028, 0.033, 0.033, 0.030, 0.028, 0.027, 0.028, 0.031, 0.030, 0.027, 0.035, 0.030, 0.028, 0.029, 0.028, 0.034, 0.025, 0.026, 0.028, 0.027, 0.034, 0.025, 0.032, 0.030, 0.029, 0.027, 0.028, a mean of 0.029; the turns meant
0.031, 0.031, 0.038, 0.030, 0.031, 0.035, 0.027, 0.027, 0.022, 0.027, 0.031, 0.032, 0.031, 0.028, 0.027, 0.028, 0.030, 0.029, 0.028, 0.035, 0.029, 0.028, 0.029, 0.029, 0.034, 0.025, 0.025, 0.029, 0.027, 0.033, 0.025, 0.031, 0.029, 0.027, 0.028, 0.028, a mean of 0.029; missed turns a mean of 31.9. With WALKERS, against the shares in
force 0.037, 0.035, 0.035, 0.040, 0.037, 0.035, 0.040, 0.033, 0.036, 0.034, 0.040, 0.037, 0.031, 0.035, 0.037, 0.034, 0.039, 0.035, 0.043, 0.039, 0.040, 0.037, 0.032, 0.034, 0.038, 0.037, 0.036, 0.033, 0.030, 0.036, 0.036, 0.039, 0.030, 0.035, 0.040, 0.034, a mean of 0.036, 24 of the 36 above the 95th percentile it printed by
sampling alone, 0.034 or 0.035; the turns meant 0.030, 0.031, 0.027, 0.034, 0.032, 0.028, 0.032, 0.028, 0.029, 0.027, 0.031, 0.030, 0.027, 0.030, 0.030, 0.029, 0.033, 0.024, 0.034, 0.030, 0.031, 0.028, 0.027, 0.030, 0.034, 0.028, 0.030, 0.028, 0.026, 0.029, 0.029, 0.027, 0.023, 0.033, 0.032, 0.027, a mean of 0.029, none above it;
missed turns a mean of 162.3. By sampling alone it printed 0.029 or 0.030 at every seed.
