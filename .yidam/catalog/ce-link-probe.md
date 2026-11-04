---
name: city-engine link probe
description: An example that runs the meso example's whole-city lens beside meso alone at the busiest hour and sums each tier's vehicle-seconds link by link and by the kind of link, with micro's time stood, lost slowing and not, and lane changes.
type: report
location:
  - kind: file
    value: crates/game/examples/link-probe.rs
---

Run with `[SEED=n] cargo run --release -p game --example link-probe -- [minutes]`. It steps
both tiers as the meso example does, and a gate is a junction beyond the grid. "A probe;
output is evidence about the engine, never about cities."

At 88382ad, over 10 minutes with SEED 1 to 12, per vehicle that entered: micro 95.716 s on
its links (95.767 by the lens, which also counts those pending at a gate), meso 94.217 on its
links and by its log. On the 12 links from a gate to a signal micro took 30.065 s and meso
27.654, micro the slower by 2.411 (1.991 to 3.084, on every seed); between signals, 24 links,
55.768 against 56.117, by -0.349 (-2.432 to 1.145); on the 12 from a signal to a gate 9.883
against 10.445, by -0.562 (-0.769 to -0.398, on every seed). On the links from a gate micro's
vehicles stood, below 0.1 m/s, 13.154 s a vehicle, lost against v0 5.692 s while moving and
slowing (5.605 to 5.887) and 1.478 while moving and not, and changed lane 0.051 times a
vehicle; between signals 29.384, 9.955, 5.409 and 0.546; to a gate 0, 0, 1.633 and 0.176.
Its output is evidence about the engine, never about cities.

At e3a41f8 it also counts micro's stops, a vehicle falling below 0.1 m/s, and prints what the
game's IDM set loses against v0 slowing from v0 to below 0.1 m/s behind something standing on
an empty road, stepped at the micro step: 8.647 s with it 200 m ahead and 9.377 s with it
1000 m ahead, ending 3.04 m short. Over the same twelve seeds and 10 minutes, micro's vehicles
stopped 0.566 times a vehicle on the links from a gate (0.552 to 0.588), 1.180 between signals
and none on the links to a gate, so they lost 10.06 s slowing a stop on the links from a gate
(9.79 to 10.31) and 8.44 between signals (8.35 to 8.50); the other figures are as at 88382ad.
Its output is evidence about the engine, never about cities.

At 23ebf69 it also splits each tier's time on the links into a signal by the vehicle's next turn,
read from the links' directions on the plan, with micro's on the link's outermost lane and
meso's vehicles reaching speed, which are bound for no movement yet, apart. Over the same
twelve seeds and 10 minutes, on the links from a gate: turning left micro 9.024 s a vehicle,
all on the outermost lane, meso 7.832, micro the slower by 1.192 (0.148 to 2.189); straight
on 12.095 against 11.472, by 0.623 (-0.188 to 1.626); turning right 8.946 against 8.350, by
0.596 (-0.218 to 1.270). Between signals: left 13.854 (13.555 on the outermost lane) against
12.218, by 1.636 (0.620 to 2.938); straight on 21.344 against 19.711, by 1.633 (0.393 to
3.193); right 20.570 against 19.750, by 0.820 (-0.589 to 1.576); and meso 4.438 reaching
speed. Micro's figures by turn mix how many of the seed's routes turn each way with how long
each takes. Its output is evidence about the engine, never about cities.

At 23ebf69 over 30 minutes with SEED 1 to 12, per vehicle that entered: micro 104.373 s on its
links (104.391 by the lens), meso 102.796. From a gate to a signal micro 30.665 and meso
28.305, micro the slower by 2.361 (2.138 to 2.613, on every seed); between signals 62.371
against 62.365, by 0.006 (-1.452 to 1.446); from a signal to a gate 11.336 against 12.126, by
-0.790 (-0.852 to -0.700, on every seed). On the links from a gate micro's vehicles stood
13.506 s a vehicle, lost 5.790 slowing and 1.559 not, and stopped 0.576 times, 10.06 s lost
slowing a stop; between signals 33.020, 11.014, 6.217 and 1.330, 8.28 s a stop; to a gate
lost 1.866 not slowing. By next turn on the links from a gate: left 9.171 against 8.020, by
1.151 (0.613 to 1.685); straight on 12.230 against 11.745, by 0.485; right 9.265 against
8.539, by 0.726. Between signals: left by 1.940, straight on by 1.885, right by 1.195, and
meso 5.014 reaching speed. Its output is evidence about the engine, never about cities.

At 82965b0 it also prints meso's time reaching speed on each kind of link. On the game's seed, per
vehicle that entered, over 10 minutes: none on the links from a gate, 4.438 s between signals
and 1.874 on the links to a gate, where micro lost 1.612 moving and not slowing; over 30
minutes 0, 5.014 and 2.262. With `meso-start-up` set to `micro-idm-free-acceleration` in
gameplay-defaults.toml, uncommitted, over 10 minutes meso took 9.391 s on the links to a gate
(0.867 reaching speed) against micro's 9.905, 55.599 between signals (1.950) against 55.998,
and 27.654 from a gate as before, 92.645 in all; over 30 minutes 10.818 (1.043) against
11.322, 61.763 (2.190) against 61.159, and 28.305, 100.885 in all. Micro took 103.176 on the
game's seed over 30 minutes at both settings. Its output is evidence about the engine, never
about cities.

At 04b9358 it also prints each tier's lost time on each kind of link, its vehicle-seconds less
the metres it logged there over v0, micro's metres logged as its vehicles move and meso's a
cell's length as a vehicle leaves a cell. With SEED 1 to 12, per vehicle that entered, over 10
minutes: from a gate to a signal micro lost 20.168 s (19.750 to 20.839) and meso 17.777, micro
the greater by 2.391; between signals 44.742 against 44.972, by -0.230; from a signal to a gate
1.646 against 2.225, by -0.579. Over 30 minutes 20.695 against 18.345, by 2.350; 50.243
against 50.141, by 0.102; 1.876 against 2.675, by -0.799. The vehicle-seconds and the parts of
micro's time are as at 23ebf69 over 30 minutes; over 10 minutes from a gate micro stood 13.154,
lost 5.692 slowing and 1.478 not, and meso took 27.654 with none of it reaching speed. Its
output is evidence about the engine, never about cities.

At 44daa30 it also prints each tier's time on the links from a gate by meso's cells, 20.0 m
long and ten to a link, micro's by where its vehicles are along the link. With SEED 1 to 12,
per vehicle that entered, over 10 minutes, from upstream, micro against meso: 1.001, 1.001,
1.002 against 1.001, 0.999, 0.998; then 1.213 against 0.996, 0.215 to 0.221 apart by seed;
1.046 against 0.994; 1.273, 1.390 and 1.611 against 0.993, 0.991 and 0.989; 2.682 (0.303
stood) against 1.067; and in the last cell, up to the line, 17.845 (12.847 stood) against
18.626, micro the faster by 0.781 (0.035 to 1.178). Upstream of the last cell micro took
12.220 and meso 9.028, micro the slower by 3.192 (3.030 to 3.480). Over 30 minutes the fourth
cell 1.228 against 0.999, the ninth 2.776 (0.333) against 1.082, the last 18.285 (13.168)
against 19.230, micro the faster by 0.945 (0.808 to 1.056), and upstream of it 12.381 against
9.075, by 3.306 (3.166 to 3.469). Its output is evidence about the engine, never about
cities.

Until 5ad1306 it read the lens once a frame of 1/60 s, a third of a game second at the lens's
top speed, so it counted time in each 20 m cell in thirds of a second, and lane changes made
within a frame of another went uncounted: on the game's seed over 10 minutes micro's own log
holds 965 lane changes read either way, the probe counted 488 on its links read once a frame
and 936 read after every step. The run is the same either way. From 5ad1306 it reads the lens
after each of its steps, and prints micro's time lost slowing and lane changes in each cell.
With SEED 1 to 12, per vehicle that entered, over 10 minutes: micro 95.812 s on its links
(95.863 by the lens), meso 94.217. From a gate to a signal micro 30.191 and meso 27.654, lost
against v0 20.293 (19.878 to 20.969) against 17.777, 2.516 apart; micro stood 13.160, lost
5.653 slowing and 1.506 not, stopped 0.566 times and changed lane 0.052 times. Between signals
55.739 against 56.117, lost 44.713 against 44.972; stood 29.323, lost 10.018 slowing and 5.377
not, 1.181 stops, 1.116 lane changes. To a gate 9.883 against 10.445, lost 1.646 against
2.225; 1.649 lost not slowing, 0.262 lane changes. By meso's cells from a gate, micro against
meso: 1.002 against 1.001; then 1.079, 1.084, 1.127, 1.166, 1.236, 1.363 and 1.604 against
0.999 to 0.989, micro losing 0.068 to 0.581 slowing in each and apart by 0.080 to 0.615 on
every seed; 2.739 (0.300 stood, 1.267 lost slowing) against 1.067; and the last cell 17.792
(12.856 stood, 2.720 lost slowing) against 18.626, micro the faster by 0.834 (0.085 to 1.233).
Upstream of the last cell micro the slower by 3.371 (3.206 to 3.658). Over 30 minutes: micro
104.488 (104.506), meso 102.796; from a gate lost 20.827 against 18.345, 2.482 apart, 0.577
stops; between signals lost 50.222 against 50.141, 1.333 stops, 1.248 lane changes; to a gate
1.881 against 2.675, 0.316 lane changes; by cells upstream of the last micro the slower by
3.488 (3.348 to 3.653), and in the last the faster by 0.997 (0.859 to 1.105). Its output is
evidence about the engine, never about cities.

At b43664f it also prints each tier's time by meso's cells on the links from a signal to a
gate, micro's time lost not slowing in each cell, and meso's seconds lost in each cell against
v0 at its curve's speed for the cell's density, q(k)/k. Meso is the same on every seed. Over 10
minutes, per vehicle that entered, on the links to a gate meso took 1.874 s reaching speed and
lost 0.338 at its curve's speed in its cells, 0.061 in the first falling to 0.022 in the last;
its whole loss there against v0 was 2.225. Micro lost 1.650 not slowing there on the mean of
SEED 1 to 12, 0.810 in the first cell and 1.428 in the first four, and changed lane 0.214 times
a vehicle in the first cell. Over 30 minutes meso took 2.262 reaching speed and lost 0.412 at
its curve's speed, 0.073 in the first cell falling to 0.028, against a whole loss of 2.675;
micro lost 1.885 not slowing, 1.628 in the first four cells. On the links from a gate meso lost
8.731 s at its curve's speed in the last cell over 10 minutes and 9.166 over 30, and none to
speak of upstream of it. Its output is evidence about the engine, never about cities.

At ed85d1b it also prints each tier's time by meso's cells on the links between signals, six
cells of 20.0 m to a link. With SEED 1 to 12, per vehicle that entered, over 10 minutes, from
upstream, micro against meso: 3.385 (1.454 lost not slowing, 0.936 lane changes) against
2.053; 2.677 against 1.975; 2.692 against 1.955; 3.442 (0.265 stood) against 1.944; 6.917
(1.943 stood, 2.653 lost slowing) against 3.470; and in the last cell, up to the line, 36.626
(27.111 stood) against 40.282 (25.014 lost at its curve's speed), micro the faster by 3.656
(2.721 to 4.761). Meso took 4.438 reaching speed before its cells; upstream of the last cell
micro took 3.278 more than meso with that counted (2.300 to 4.104), standing 2.212 there. Over
30 minutes upstream micro took 3.611 more (2.701 to 4.299), standing 2.603 there, and in the
last cell meso 3.626 more (2.804 to 4.268). Its output is evidence about the engine, never
about cities.

At 6a0b85e, over 10 minutes on the game's seed, by the default and by a trial with
meso-start-up set to micro-idm-free-acceleration-with-slowing, uncommitted: time in the city
micro 95.867 s a vehicle, meso 94.217 and 97.578; from a gate to a signal meso 27.654 and
27.655 against micro's 29.991; between signals 56.117 (4.438 reaching speed) and 57.212
(10.252) against 55.973; from a signal to a gate 10.445 (1.874) and 12.711 (4.138) against
9.904, lost against v0 there 2.225 and 4.564 against micro's 1.625. The headless run at speed
100 over 30 minutes, all on meso, held 85.1 vehicles in the city on the mean by the default and
88.5 by the trial. Its output is evidence about the engine, never about cities.

At 5d6625b, over 10 minutes on the game's seed, by a trial with meso-stood-slowing set to
micro-idm-slowing-to-a-stand, uncommitted, the start as the game charges it: time in the city
meso 106.448 s a vehicle against micro's 95.867 and 94.217 by the default; from a gate to a
signal meso 27.658 against micro's 29.991; between signals 62.102 (17.532 reaching speed)
against 55.973; from a signal to a gate 16.688 (8.245) against 9.904, lost against v0 there
8.673 against micro's 1.625. The headless run at speed 100 over 30 minutes, all on meso, held
96.2 vehicles in the city on the mean against 85.1 by the default. Its output is evidence about
the engine, never about cities.

At 9a8038a, over 10 minutes on the game's seed, by a trial with meso-approach-slowing set to
micro-idm-slowing-back-from-a-stand, uncommitted: time in the city meso 95.018 s a vehicle
against micro's 95.867 and 94.217 by the default; from a gate to a signal meso 28.066 (1.217
reaching speed) against micro's 29.991 and 27.654 by the default; between signals 56.540 (7.115)
against 55.973 and 56.117; from a signal to a gate 10.411 (1.844) against 9.904 and 10.445. The
headless run at speed 100 over 30 minutes, all on meso, held 85.6 vehicles in the city on the
mean against 85.1 by the default. Its output is evidence about the engine, never about cities.

At 962c84b, over 10 minutes on the game's seed, by a trial with meso-head-lag set to
micro-idm-free-start-head-against-capacity, uncommitted: time in the city meso 95.690 s a vehicle
against micro's 95.867 and 94.217 by the default; from a gate to a signal meso 28.738 against
micro's 29.991 and 27.654 by the default; between signals 56.440 (4.707 reaching speed) against
55.973 and 56.117; from a signal to a gate 10.512 (1.951) against 9.904 and 10.445. The headless
run at speed 100 over 30 minutes, all on meso, held 87.8 vehicles in the city on the mean against
85.1 by the default. Its output is evidence about the engine, never about cities.

At 4c900b2, with WALKERS set so the lens has walkers and meso none, on the game's defaults:
over 10 minutes on seeds 1 to 11, time in the city micro 95.841 s a vehicle on the mean without
walkers and 104.965 with them, the walkers adding 5.749 to 10.456 s on every seed; meso 94.217
on each. On seed 1, the game's: from a gate to a signal micro 33.252 s with walkers against
29.991 without and meso's 27.654; between signals 62.312 against 55.973 and 56.117; from a
signal to a gate 9.701 against 9.904 and 10.445. On the same seed with walkers, micro against
meso, a vehicle over the run: 5 minutes 86.379 and 81.693, 10 minutes 105.264 and 94.217, 15
120.864 and 98.501, 20 138.185 and 100.723, 25 149.716 and 101.941, 30 158.744 and 102.796, 40
167.822 and 103.872, 60 172.921 and 104.943; without walkers at 30 minutes, 103.289 and 102.796.
So the vehicles entering between minutes 40 and 60 take 183.1 s on micro and 107.1 on meso.
Its output is evidence about the engine, never about cities.

At 202555f, with WALKERS set, by a trial with vehicle-yielding-to-walkers set to own-half,
uncommitted: over 10 minutes on seeds 1 to 11, time in the city micro 100.500, 100.392, 101.103,
100.264, 98.347, 98.282, 99.479, 100.400, 102.901, 101.088 and 100.624 s a vehicle, against meso's
94.217; on the game's seed micro 133.818 at 40 minutes and 134.686 at 60, against meso's 103.872
and 104.943 and micro's 104.191 and 105.646 without walkers. So the vehicles entering between
minutes 40 and 60 take 136.4 s on micro with own-half, 183.1 by the default and 108.6 without
walkers. The default's value gives 105.264 on the game's seed at 10 minutes, as at 4c900b2. Its
output is evidence about the engine, never about cities.

At c2fcf23 the probe steps micro until it is past meso and then meso, and with WALKERS set and
meso-walker-holds live-crossings hands meso alone the crossings the walkers have in use, read from
micro, as it steps; by the default it gives what it gave at 4c900b2, micro 95.867 s a vehicle
without walkers, 105.264 with them, and meso 94.217, over 10 minutes on the game's seed. By a
trial with meso-walker-holds set to live-crossings, uncommitted, with WALKERS set: over 10
minutes on seeds 1 to 11, time in the city meso 98.292 s a vehicle on each, against micro's
104.965 on the mean and meso's 94.217 without holds; the seed draws only the lens's routes, and
the walkers are the same on every seed. On the game's seed, micro against meso, a vehicle over
the run: 20 minutes 138.185 and 123.310, 30 158.744 and 141.593, 40 167.822 and 144.539, 60
172.921 and 144.527. So the vehicles entering between minutes 40 and 60 take 183.1 s on micro
and 144.5 on meso, against 107.1 without holds, and those entering between 20 and 40 197.5 and
165.8. At 60 minutes, from a gate to a signal micro 55.124 s against meso's 37.047, between
signals 106.286 against 94.453, and from a signal to a gate 11.511 against 13.028. Its output is
evidence about the engine, never about cities.

At a0b73b3, on the game's defaults, meso-walker-holds live-crossings, over 60 minutes on the
game's seed, each tier's time a vehicle by the way it turns next, micro against meso, with
WALKERS set and without. From a gate to a signal: left 13.102 and 9.468 with walkers, 9.054 and
8.054 without; through 18.700 and 13.547, 12.570 and 11.829; right 23.322 and 14.032, 9.328 and
8.601. Between signals: left 25.340 and 15.770, 15.989 and 13.927; through 28.144 and 27.574,
24.371 and 22.440; right 52.801 and 45.496, 22.672 and 22.413; meso reaching speed 5.613 and
5.158. The outermost lane the probe names is each link's left-turn lane, not its kerb lane. Time
in the city micro 172.921 and meso 144.527 with walkers, 105.646 and 104.943 without. Its output
is evidence about the engine, never about cities.

At 97153e2 LAGWALK, with WALKERS set, turns on meso alone's head lag after walkers, a trial
option of sim-core's meso off in the game. With it, on the game's defaults and seed, time in the
city meso 98.511 s a vehicle at 10 minutes, 126.275 at 20, 158.059 at 40 and 163.001 at 60,
against micro's 105.264, 138.185, 167.822 and 172.921. Over 60 minutes, from a gate to a signal
micro 55.124 s against meso's 38.254, between signals 106.286 against 111.833, from a signal to
a gate 11.511 against 12.914. By the next turn, from a gate to a signal: left micro 13.102 and
meso 9.545, through 18.700 and 13.881, right 23.322 and 14.828; between signals: left 25.340
and 15.720, through 28.144 and 33.655, right 52.801 and 56.741. Without LAGWALK it gives what
it gave at a0b73b3, meso 144.527 at 60 minutes. Its output is evidence about the engine, never
about cities.

At 5cba7ce it also counts the vehicles leaving each kind of link by each turn, micro's by a
vehicle's link changing and meso's from the vehicles each movement sent on, and gives each
tier's seconds on the link by the next turn for each. On the game's defaults with WALKERS set
over 60 minutes on the game's seed, from a gate to a signal: left micro 1292 at 39.043 s each,
meso 1322.6 at 27.561; through 1476 at 48.778 and 1443.7 at 36.126; right 1016 at 88.376 and
1031.4 at 52.378. Between signals: left 2269 at 42.997 and 2420.7 at 25.081; through 2944 at
36.806 and 2750.7 at 38.594; right 2455 at 82.805 and 2678.6 at 65.392. Meso's seconds by turn
leave out its vehicles reaching speed, 0.000 s a vehicle on the links from a gate and 5.613
between signals. Its output is evidence about the engine, never about cities.

At 8880c9e, where micro's vehicles let in by the gameplay default micro-let-in, over 10 minutes
on seeds 1 to 11, time in the city micro 97.387, 94.836, 96.131, 95.489, 93.667, 94.852, 96.988,
96.345, 97.932, 96.947 and 96.068 s a vehicle without walkers, 96.058 on the mean, and with
WALKERS set 106.650, 106.657, 105.319, 104.737, 102.865, 103.812, 105.991, 106.205, 108.486,
103.021 and 105.919, 105.424 on the mean, the walkers adding 6.074 to 11.821 s on every seed;
meso 94.217 without walkers and 98.292 with them on each. On the game's seed with WALKERS set,
micro against meso, a vehicle over the run: 40 minutes 172.785 and 144.539 (2566.7 entered), 60
minutes 184.323 and 144.527 (3850.0 entered). So the vehicles entering between minutes 40 and 60
take 207.4 s on micro and 144.5 on meso, against 183.1 on micro at 4c900b2 and c2fcf23. Its
output is evidence about the engine, never about cities.
