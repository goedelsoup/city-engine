---
name: city-engine meso example
description: An example that loads the starter city on the micro and meso tiers from empty and prints them side by side each game minute.
type: report
location:
  - kind: file
    value: crates/game/examples/meso.rs
---

Run with `cargo run --release -p game --example meso`, read at commit db5ef7e, over ten game
minutes. It printed the meso curve, "the equilibrium of IDM set lankershim-2005-pooled-fit
(gameplay default): 1928 vehicles an hour a lane at 41.3 a km, jam at 125.3 a km". Vehicles in
the city from minute 2 ran 212–238 on micro and 197.9–229.9 on meso; by minute 10 micro had
entered 1,585 and let out 1,352, meso 1,524.5 and 1,314.5. Micro's sources each insert a vehicle
at their start, so its entries run about 60 ahead of meso's steady flow throughout. Neither
tier had a vehicle waiting at the edge. It closed with "time in the city: micro 75.4 s, meso
75.7 s a vehicle; meso's densest cell 100% of jam". Run for five minutes, the same figure was
68.4 s and 67.5 s. Its output is evidence about the engine, never about cities.
At 2813fda the example runs the game's lens with the whole city in view against meso alone,
both from 08:00, "the busiest hour of start-time shares dft-nts-2025/all_purposes (gameplay
default)", with the trips the trip distribution gives. Both entered 1,200 by minute 10, a steady
flow on both. Vehicles in the city from minute 3 ran 196–231 on the lens and 213.0–272.9 on
meso; by minute 10 the lens had let out 970, meso 927.1. Neither had a vehicle waiting at the
edge. It closed with "time in the city: micro 96.5 s, meso 110.3 s a vehicle; meso's densest
cell 100% of jam". Meso held more on every approach, not on one jammed link. With meso's offer
from a cell taken as each movement's own vehicles, up to its lanes' capacity, rather than the
cell's demand shared among its movements, meso fell to 103.6 s; that change was a probe, run and
reverted, and is not the engine's.
At 7294455, with lane groups on meso, both tiers entered 1,200 by minute 10 and neither had a
vehicle waiting at the edge. Vehicles in the city from minute 3 ran 195–230 on the lens and
208.7–242.1 on meso; by minute 10 the lens had let out 970, meso 957.9. It closed with "time
in the city: micro 96.5 s, meso 103.0 s a vehicle; meso's densest cell 100% of jam", where at
2813fda meso took 110.3 s. With meso letting through every amber, as a probe run and reverted,
meso took 99.1 s, and with half of each amber 100.6 s; neither is the engine's.
At 6492e4f, with meso using the amber by micro's stop decision and macro pricing it, both tiers
entered 1,200 by minute 10 and neither had a vehicle waiting at the edge. Vehicles in the city
from minute 3 ran 188–223 on the lens and 201.6–233.2 on meso; by minute 10 the lens had let out
978, meso 966.8. It closed with "time in the city: micro 95.0 s, meso 99.4 s a vehicle; meso's
densest cell 100% of jam". Micro's figure moved from 96.5 s because the assignment, pricing the
amber, routes the trips differently.
Re-read at 530f240 with the probes beside it, for why meso is slower. Over 30 and 60 minutes
the meso example gives micro 106.2 s against meso 109.5 s, and 108.4 s against 112.1 s, a steady
gap of about 3.4%. Probes run and removed showed meso no slower where only its model is at
work: a free link takes meso exactly its length over v0; at one signal it is as fast as micro
or faster; and a queue released onto a 120 m block crosses it in 8.31 s on meso against micro's
8.55 s with 30 queued. The example link-probe, over minutes 10 to 40, gives "mean vehicles in
the city, minutes 10-40: micro 222.9, meso 229.1"; meso holds 1.0 to 1.8 more on each interior
120 m block, all in the cell before the line, and on link 33 its left turn holds 1.98 vehicles
against 0.94 in micro's left lane. There micro's vehicles turned left at 0.094 of those
leaving the link, and their routes as drawn at 0.104, against meso's share of 0.215; on links
34 and 14, 0.124 and 0.153 against 0.217 and 0.226. Of the routes drawn onto link 33, the 100
that turned onto it, from links 1 and 5, went on through or right and none left; the 236 that
came straight along the street from link 32, a link in from a gate, went left 35 times, 0.148.
On the links in from the gates micro's left shares were 0.324 and 0.313 against meso's 0.277
and 0.279. With one through lane (LANES=1) micro's left share at link 33 was 0.137 against 0.239.
The example turns-probe runs meso on the shares micro's vehicles took: "10 min: micro 95.0 s;
meso on its own shares 99.4 s, on micro's 86.6 s" and "30 min: micro 106.2 s; meso on its own
shares 109.5 s, on micro's 94.7 s"; with one through lane, "10 min: micro 100.0 s; meso on its
own shares 103.7 s, on micro's 90.1 s". Its output is evidence about the engine, never about
cities.
Re-run at 1712b00, the lens's vehicles changing lane for their routes. turns-probe: "lane
changes 714, for routes 399, missed turns 2; micro's turns differ from meso's by 0.057" and "10
min: micro 101.1 s; meso on its own shares 99.4 s, on micro's 96.6 s"; over 30 minutes "lane
changes 2396, for routes 1321, missed turns 13; micro's turns differ from meso's by 0.036" and
"30 min: micro 113.2 s; meso on its own shares 109.5 s, on micro's 105.5 s". The same measure on
the code before, at 4f284b9, gives 0.097 over 10 minutes and 0.094 over 30. Over 30 minutes,
left, straight and right turns taken were 2003, 6378 and 2158, against 2180, 6174 and 2184 by
meso's final shares of what micro turned, and 2194, 6628 and 2276 drawn. At link 33 link-probe
gives micro's left share as 0.215 against meso's 0.215 and 0.210 drawn, and of the routes drawn
onto it from links 1 and 5, 31 go on left; mean vehicles in the city over minutes 10 to 40,
micro 243.2, meso 229.1. Its output is evidence about the engine, never about cities.
Re-run at 895065b and b41cc4e, the lens-meso-gap probes. link-probe with WATCH, over minutes 10
to 40: micro's surplus of 14.1 vehicles over meso is 9.5 on the 11 links in from the gates, 3.5
on the 23 interior links and 1.1 on the 6 exit links; across the 34 approaches, 8.6 of it is in
left-only lanes and 4.4 in the others. On link 28, in from a gate, micro's left lane holds 7.47
vehicles against 2.15 in meso's left movement, at a left flow of 174 per hour; on links 26, 6
and 33, 3.90, 3.57 and 2.35 against 2.62, 2.60 and 1.98. turns-probe with LEFT and ACCEL, micro
against meso on its own shares: over 10 minutes LEFT=8 101.1 s and 99.4 s, LEFT=10 103.0 s and
101.1 s, LEFT=12 106.7 s and 103.6 s; ACCEL=1.5 99.0 s, ACCEL=2 98.5 s, ACCEL=3 97.6 s, meso
99.4 s in each. Over 30 minutes LEFT=10 "lane changes 2458, for routes 1395, missed turns 7;
micro's turns differ from meso's by 0.035", micro 113.4 s, meso 111.5 s; ACCEL=1.5 "lane
changes 2499, for routes 1348, missed turns 16; ... by 0.032", micro 109.9 s, meso 109.5 s, on
micro's shares 106.2 s; ACCEL=1.5 with LEFT=10 "lane changes 2548, for routes 1383, missed
turns 20; ... by 0.034", micro 111.5 s, meso 111.5 s, on micro's shares 107.6 s. Its output is
evidence about the engine, never about cities.
Re-run at 4e28d95, meso charging each start by the gameplay default meso-start-up. turns-probe
over 10 minutes: "lane changes 714, for routes 399, missed turns 2; micro's turns differ from
meso's by 0.057" and "10 min: micro 101.1 s; meso on its own shares 101.2 s, on micro's 98.3 s".
Over 30 minutes: "lane changes 2396, for routes 1321, missed turns 13; micro's turns differ from
meso's by 0.036" and "30 min: micro 113.2 s; meso on its own shares 111.6 s, on micro's 107.7 s".
With LEFT=10 over 30 minutes: "lane changes 2458, for routes 1395, missed turns 7; micro's turns
differ from meso's by 0.035" and "30 min: micro 113.4 s; meso on its own shares 113.6 s, on
micro's 110.0 s". Its output is evidence about the engine, never about cities.
Re-run at b5594b6, meso judging a queue still leaving at the amber on its curve's wave. meso over
10 minutes: "time in the city: micro 101.1 s, meso 101.2 s a vehicle"; over 30, "micro 113.2 s,
meso 111.6 s". turns-probe gives the figures read at 4e28d95 over 10 and 30 minutes and with
LEFT=10, unchanged. A trace at the amber's onset on the city's 8 s left arrows over 30 minutes,
not committed, found no more than 0.03 vehicles of the left movement still queued in any of 1440
onsets: meso's left queues have cleared by then. Its output is evidence about the engine, never
about cities.
At bcafec5 SEED draws the lens's routes from another seed. Re-run at 7b64047 over seeds 1 to 12,
meso unchanged at 101.2 s over 10 minutes and 111.6 s over 30. Micro over 10 minutes: 101.1,
105.7, 104.8, 106.6, 106.6, 105.6, 102.5, 106.6, 106.6, 102.2, 106.0 and 107.3 s a vehicle, a
mean of 105.1. Over 30 minutes: 113.2, 118.8, 117.2, 117.9, 119.3, 120.8, 117.0, 117.9, 118.9,
117.1, 116.3 and 118.5 s, a mean of 117.7. The game's seed, 1, gives micro's fastest run at
both lengths. Its output is evidence about the engine, never about cities.
At 3fadbf7 the example ends by printing what each tier drove and the non-exhaust PM2.5 that
comes to. Run over 10 minutes on the game's seed: "driven: micro 686.1, meso 692.9 vehicle-km;
non-exhaust PM2.5 at set tier-1 (gameplay default): micro 9.19 g, meso 9.28 g". With SEED 1 to
12 micro drove 686.1, 687.0, 693.3, 697.7, 691.0, 686.6, 679.3, 692.4, 686.9, 677.3, 693.2 and
694.5 vehicle-km, a mean of 688.8, meso 692.9 under every seed, so meso drove 1.006 of micro's
mean where it took 0.962 of its time. Its output is evidence about the engine, never about
cities.

At bdcd655 its last line gives non-exhaust PM2.5 at set tier-2: micro 6.51 g by Game::pm25, and
meso 6.76 g "at its mean speed of 20.5 km/h", over 366.2 and 370.5 vehicle-km.

At 05493be, with permissive left turns, its last lines on the game's seed give micro 87.0 s and
meso 84.8 s a vehicle over 10 minutes, 378.4 vehicle-km each, and non-exhaust PM2.5 of 6.71 g
and 6.90 g "at its mean speed of 25.0 km/h". Over seeds 1 to 12 micro averaged 86.8 s over 10
minutes and 94.6 over 30, against meso's 84.8 and 91.7, where at 5f05669 it was 103.1 and 114.4
against 101.4 and 112.0.

At 0454681 it takes CRITICAL_GAP, setting the left turns' critical gap on both tiers. Over seeds
1 to 12 meso stays at 84.8 s over 10 minutes and 91.7 over 30 at every gap, while micro
averages 85.9 and 93.5 at 0 s, 86.6 and 94.4 at 2.5 s, and 86.8 and 94.6 at Fambro's 4.5 s:
slower than meso by 1.3% and 1.9%, 2.2% and 2.9%, and 2.4% and 3.2%.

Re-run at 61e3a87, routes drawn about 2.5 km ahead and carried on, against bda41e5 before it.
turns-probe on the game's seed gives the same at both: over 10 minutes "lane changes 475, for
routes 329, missed turns 0; micro's turns differ from meso's by 0.068" and "10 min: micro 86.2
s; meso on its own shares 84.8 s, on micro's 84.1 s"; over 30, "lane changes 1645, for routes
1102, missed turns 1; micro's turns differ from meso's by 0.047" and "30 min: micro 94.5 s; meso
on its own shares 91.7 s, on micro's 91.4 s". At 31b3429 GRID=30 runs it on a 30 by 30 grid,
each street's gate given the first street's sites, all of it in view. Over seeds 1 to 6 and 30
minutes, before and after: turns differing by 0.053 to 0.055 at both; missed turns 206, 241,
241, 241, 248 and 284 before, a mean of 243.5, and 270, 293, 286, 312, 251 and 270 after, a mean
of 280.3, of about 75,000 to 78,000 lane changes for routes; micro 369.7 to 375.8 s before and
369.0 to 375.6 s after, meso on its own shares 352.0 s at both. Over 10 minutes missed turns
averaged 22.8 before and 29.3 after, turns differing by 0.108 to 0.111 at both. On seed 2, a
trace not committed sorted the 293 misses after by where the lane missed lay when its route
was last carried on: 184 on lanes no carrying-on touched, 62 on lanes added or changed 1,000 m
or more ahead of the vehicle, and 47 on lanes changed under 1,000 m ahead, 25 of them under
200 m. Probes run and reverted missed as many or more: choosing the lanes again from the next
link rather than the one after, 281.7 on average over the same seeds, and only from beyond 500
m or 1,260 m ahead, about 321 and 560. Its output is evidence about the engine, never about cities.

Re-run at 9fe725f with GRID=30 over 30 minutes, for where the extra missed turns of lazy routes
come from. Over seeds 7 to 12 missed turns were 254, 250, 251, 229, 263 and 253 with routes
drawn whole and 275, 241, 310, 267, 293 and 304 lazily, so over seeds 1 to 12 a mean of 246.8
against 281.0, standard deviations 18.7 and 22.6. Probes run and reverted, none the engine's:
with routes drawn 100 lookaheads ahead, so that none was carried on, every figure on seeds 1 to
6 matched bda41e5's; drawn 4 and 8 lookaheads ahead, missed turns averaged 263.0 and 262.8 over
seeds 1 to 6. A trace on seeds 1 to 6 counted about 21,000 routes carried on in a run, about
7,250 of them on a lane the lane before them did not lead to, so that the vehicle had to change
lane on the link before the first lane chosen again; of 280.3 missed turns on average, 29.5 were
on that link after such a carrying-on, 1.7 there after one that needed no change, 135.7 on
vehicles carried on elsewhere and 113.5 on vehicles never carried on. Choosing the lanes again
from the next link, the next link's lane kept unless one that leads on needs no more changes to
reach, missed 282.5 on average. Choosing them by the fewest lane changes to the route's end,
each made as late as it could be, missed 2,234 on average, turns differing by 0.053 to 0.055.
Its output is evidence about the engine, never about cities.

Re-run with GRID=30 over 30 minutes for how far ahead to draw routes, with the lookaheads a
route is drawn ahead set by a probe run and reverted, and carried on once half a lookahead less
is left. Over seeds 1 to 12, missed turns were 250, 232, 237, 260, 275, 278, 250, 271, 272, 230,
228 and 211 at 2.5 lookaheads, a mean of 249.5; 277, 218, 244, 256, 294, 220, 259, 205, 228,
273, 247 and 254 at 3, a mean of 247.9; and 244, 238, 225, 260, 214, 276, 243, 238, 242, 269,
219 and 277 at 4, a mean of 245.4; against 281.0 at 2 and 246.8 drawn whole. Turns differed
from meso's by 0.053 to 0.055 and micro took 368.1 to 378.7 s a vehicle at each. At 9f1e177,
which draws routes 3 lookaheads ahead and carries them on below 2.5, seed 1 gives the probe's
figures at 3: "lane changes 79455, for routes 75676, missed turns 277; micro's turns differ
from meso's by 0.054" and "30 min: micro 370.8 s; meso on its own shares 352.0 s, on micro's
350.7 s". The starter city over 30 minutes gives what it gave at 61e3a87. Its output is
evidence about the engine, never about cities.

Run over seeds 1 to 12 at 9a634cc, the example's mean time in the city at 10 minutes was
micro 88.54 s and meso 86.60, micro the slower by 2.24% where it had been 2.36%; with
CRITICAL_GAP 0, 87.25 against 86.50, as before. At 30 minutes micro 96.71 and meso 93.90, 2.99%
where it had been 3.21%. Charging the wait with every later vehicle onto the link ordered
behind it, as 0594917 did, gave meso 169.2 s at 10 minutes, its densest cell at jam; ordered by
crossing but charging vehicles in a queue too, 86.80. Its output is evidence about the engine,
never about cities.

Run over seeds 1 to 12 at a011932, the example's mean time in the city at 10 minutes was
micro 83.29 s and meso 78.90, micro the slower by 5.57% where it had been 2.24% (per seed
-0.13% to 8.37%); at 30 minutes micro 88.52 and meso 84.40, 4.89% where it had been 2.99%
(2.73% to 7.23%). With CRITICAL_GAP 0 the figures are as before, 0.87% and 1.17%, since Adams'
delay is nothing at a zero gap. A probe of the busiest hour's assignment at a011932 put waits of
0.32 to 0.92 s on the 36 permissive arcs, moved turning shares by up to 0.34 and the flow giving
way from 3,157 to 2,453 vehicles an hour, and raised macro's own mean time from 32.75 s to
33.08. Its output is evidence about the engine, never about cities.

Run over seeds 1 to 12 at f710947, the example's mean time in the city at 10 minutes was
micro 95.39 s and meso 94.20, micro the slower by 1.27% where it had been 5.57%; at 30 minutes
micro 104.13 and meso 102.80, 1.30% where it had been 4.89%. With CRITICAL_GAP 0, 1.50% and
1.51%, where they had been 0.87% and 1.17%. A probe of the busiest hour's assignment at f710947
put waits of 12.4 to 21.3 s on 108 of the 120 arcs, raised macro's own mean time from 33.08 s to
91.07 while its BPR part stayed 32.75, moved turning shares by up to 0.53, and moved the flow on
the left turns open on their arrows and permissive greens from 2,453 to 3,849 vehicles an hour;
no arc passed 0.35 of its capacity.

Run at d329f93 over twelve seeds, with drivers charged by when they crossed the line before:
micro 94.02 s and meso 91.20 over ten minutes, so micro is 3.09% slower, and 102.70 and 99.50
over thirty, 3.22%; with micro's critical gap at 0, 2.08% and 0.46%. Its output is evidence
about the engine, never about cities.

Run over seeds 1 to 12 at eede6e3, the example's mean time in the city at 10 minutes was
micro 95.76 s and meso 94.20, micro the slower by 1.65% (per seed -0.74% to 3.82%); at 30
minutes micro 104.41 and meso 102.80, 1.56% (0.19% to 3.11%). With CRITICAL_GAP 0, 1.83% and
1.51%. The same seeds on the example built, uncommitted, at earlier commits and run on the
same data: at 487c62a, before micro took a vehicle's course by link, micro 95.39 and 104.13,
as at f710947; at e412d84, with the course by link, 95.12 and 103.63, 0.98% and 0.81%, faster
on 11 of 12 seeds at 10 minutes; at 75c24ac, judging a lane change by the set's a, 95.76 and
104.41, slower than at e412d84 on all 12 seeds at both lengths. Meso gave 94.20 and 102.80 at
every build. Its output is evidence about the engine, never about cities.

At 3f16612, built uncommitted to print time in the city to three decimals, over 10 minutes:
meso took 94.217 s a vehicle on the game's defaults; 94.183 with `meso-head-lag` set to
`none` in gameplay-defaults.toml, uncommitted; 92.645 with `meso-start-up` set to
`micro-idm-free-acceleration`; 92.558 with both. Micro took 95.825 on the game's seed and
95.767 on the mean of SEED 1 to 12 (93.535 to 97.847), at every setting, since neither
default reaches micro. The example frames 1/60 s of real time, and the free-start probe one
micro step, so its micro figures differ from that probe's by about 0.1 s. Its output is
evidence about the engine, never about cities.

Run as `-- 10` at ecdce135, with the HCM control delay at flow: "time in the city: micro 115.7
s, meso 107.8 s a vehicle; meso's densest cell 87% of jam". With macro-red-wait set to
lone-driver-uniform-arrival on the same commit: "micro 114.3 s, meso 107.9 s a vehicle; meso's
densest cell 100% of jam". Both on the game's seed. Its output is evidence about the engine,
never about cities.

Run as `-- 10` at f1004db5, with the HCM pedestrian adjustment on the macro: "micro 109.5 s,
meso 108.1 s a vehicle", 457.1 and 453.6 vehicle-km. With macro-pedestrian-turns set to none on
the same commit, uncommitted: micro 115.7 s and meso 107.8 s, 466.7 and 453.8 vehicle-km. Both
on the game's seed; micro and meso do not read the adjustment, only the routes it gives. Its
output is evidence about the engine, never about cities.
