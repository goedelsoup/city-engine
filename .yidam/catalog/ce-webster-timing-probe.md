---
name: city-engine Webster timing probe
description: An example that times the starter city's signals by Webster's optimum cycle from the level's routed flows and compares the plan with the level's 90 s plan in routing and against the crossings.
type: report
location:
  - kind: file
    value: crates/game/examples/webster-timing-probe.rs
---

Run with `cargo run --release -p game --example webster-timing-probe`, read at commit 8640f3d. It
routes each hour's trips under the level's plan, takes each phase's critical flow ratio from its
busiest approach at any junction, plans the hour whose ratios sum highest by Webster's rule with
traffic-design's coefficients, the engine's own lost time and saturation flow, and prints the
plan beside the level's. It checks the level's crossings against each plan, routes the critical
hour and the busiest gate hour under each, and sweeps the plan the rule gives each hour. The
split, the design flows, the lost time and the saturation flow are the engine's; the
coefficients are traffic-design's. Nothing is fitted and nothing in the loop runs the plan. It
printed:

    fhwa-hop-08-024-signal-timing-manual: C = (1.5 L + 5 s)/(1 − Y); critical hour 8:00, busiest approaches at junctions [6, 7, 6, 8]
    flow ratios: arrows 0.166 each, east–west 0.098, north–south 0.113; Y 0.543; lost 4.61 s a phase, L 18.4 s
    level    cycle  90.0 s: arrows  8.0 s, east–west 25.0 s, north–south 25.0 s, each then 5 s amber and 1 s all-red
    Webster  cycle  71.5 s: arrows 14.9 s, east–west  8.1 s, north–south  9.6 s, each then 5 s amber and 1 s all-red
    level    crossings fit
    Webster  crossings refused: a crossing of 18.0 m beside EastWest needs 23.8 s for its walk and clearance, and its green, amber and all-red give 14.1
    routing under each: mean trip s, mean wait at red s, busiest signalled v/c, lost s a phase
     8:00 level      90.7    58.0   0.490    4.61
     8:00 Webster    95.4    62.6   0.869    4.21
    17:00 level      91.1    58.3   0.352    4.61
    17:00 Webster    96.0    63.2   0.601    4.21
    hour   Y      cycle s  arrows  east–west  north–south
     0:00  0.037    33.9     3.6        1.3          1.5
     1:00  0.020    33.3     3.4        1.1          1.4
     2:00  0.020    33.3     3.7        1.2          0.7
     3:00  0.019    33.3     3.4        1.4          1.0
     4:00  0.040    34.0     3.7        1.8          0.8
     5:00  0.071    35.1     3.8        1.9          1.7
     6:00  0.194    40.5     5.4        2.9          2.9
     7:00  0.334    49.0     7.7        4.6          5.1
     8:00  0.543    71.5    14.9        8.1          9.6
     9:00  0.234    42.6     5.9        3.0          3.8
    10:00  0.250    43.5     6.4        2.8          3.8
    11:00  0.250    43.5     6.2        3.2          3.9
    12:00  0.261    44.2     6.2        3.5          4.3
    13:00  0.277    45.1     6.6        3.8          4.2
    14:00  0.306    47.0     7.4        4.0          4.3
    15:00  0.505    66.0    13.1        7.3          8.4
    16:00  0.399    54.3     9.2        5.7          6.3
    17:00  0.421    56.3     9.5        6.4          6.9
    18:00  0.374    52.2     8.6        5.3          5.7
    19:00  0.294    46.2     7.0        3.8          4.4
    20:00  0.267    44.5     7.0        3.6          3.0
    21:00  0.202    40.9     5.9        2.8          2.3
    22:00  0.164    39.1     5.3        2.4          2.1
    23:00  0.092    35.9     4.3        1.7          1.6

Webster's plan is shorter than the level's (71.5 s against 90 s) and gives the protected arrows
more green and the through phases less. In the engine's routing it does worse at both hours,
about 5 s more a trip, and its busiest signalled movement reaches 0.869 of capacity against
0.490. Its east–west green leaves too little time for an 18 m crossing's walk and clearance.
The plan's own greens give 4.21 s of lost time a phase against the 4.61 s it was planned with,
since the planning does not iterate.

At 8f81dc03 the probe also prints traffic-design's site inputs, labelled as the corpus's and not the
plan's: the FHWA manual's lost time 4 s a phase and start-up lost time 2 s against the engine's
4.61 s, and HCM 2000's base saturation flow, 1900 a lane an hour, against the meso curve's 1928.
The plan does not take them and nothing is fitted to them.

Read again at de981664, the starter city's demand now ITE's for offices and shops. It printed:

    fhwa-hop-08-024-signal-timing-manual: C = (1.5 L + 5 s)/(1 − Y); critical hour 8:00, busiest approaches at junctions [12, 13, 12, 15]
    flow ratios: arrows 0.099 each, east–west 0.072, north–south 0.087; Y 0.356; lost 4.61 s a phase, L 18.4 s
    traffic-design's, not the plan's: lost 4 s a phase and start-up lost 2 s (the FHWA manual's), against the engine's 4.61 s; base saturation flow 1900 a lane an hour (HCM 2000's), against the meso curve's 1928
    level    cycle  90.0 s: arrows  8.0 s, east–west 25.0 s, north–south 25.0 s, each then 5 s amber and 1 s all-red
    Webster  cycle  50.7 s: arrows  7.6 s, east–west  5.1 s, north–south  6.5 s, each then 5 s amber and 1 s all-red
    level    crossings fit
    Webster  crossings refused: a crossing of 18.0 m beside EastWest needs 23.8 s for its walk and clearance, and its green, amber and all-red give 11.1
    routing under each: mean trip s, mean wait at red s, busiest signalled v/c, lost s a phase
     8:00 level     116.9     0.4   0.296    4.61
     8:00 Webster   102.6     0.3   0.267    3.95
    17:00 level     117.7     0.5   0.218    4.61
    17:00 Webster   103.7     0.3   0.209    3.95
    hour   Y      cycle s  arrows  east–west  north–south
     0:00  0.025    33.5     3.1        1.6          1.6
     1:00  0.014    33.1     3.1        1.5          1.4
     2:00  0.013    33.1     3.2        1.6          1.2
     3:00  0.013    33.1     3.1        1.7          1.3
     4:00  0.027    33.5     3.0        2.1          1.4
     5:00  0.048    34.3     3.2        2.2          1.8
     6:00  0.128    37.4     3.9        3.0          2.7
     7:00  0.227    42.2     4.9        4.1          4.2
     8:00  0.356    50.7     7.6        5.1          6.5
     9:00  0.158    38.8     4.1        3.2          3.4
    10:00  0.175    39.6     4.5        3.1          3.5
    11:00  0.175    39.6     4.4        3.4          3.4
    12:00  0.177    39.6     4.3        3.6          3.4
    13:00  0.186    40.1     4.6        3.5          3.3
    14:00  0.200    40.8     4.9        3.7          3.3
    15:00  0.353    50.4     7.7        5.1          5.9
    16:00  0.262    44.2     5.6        4.7          4.4
    17:00  0.277    45.1     5.6        5.0          4.8
    18:00  0.248    43.4     5.3        4.5          4.3
    19:00  0.203    40.9     4.7        3.8          3.7
    20:00  0.175    39.6     4.7        3.4          2.8
    21:00  0.132    37.6     4.2        2.9          2.3
    22:00  0.112    36.7     4.1        2.5          2.1
    23:00  0.061    34.7     3.5        2.0          1.7

The critical hour is still 8:00, now at junctions 12, 13, 12 and 15, with Y 0.356 against 0.543,
so Webster's cycle is 50.7 s, shorter still. The crossings still refuse it, the east–west green
giving 11.1 s against the 23.8 s an 18 m crossing needs. In routing the comparison has turned:
under Webster's plan the mean trip is 102.6 s against the level's 116.9 at 8:00, and 103.7
against 117.7 at 17:00, with its busiest signalled movement at 0.267 of capacity against 0.296.
The mean wait at red is under a second under both plans at both hours, where the read at 8640f3d
gave about a minute. Its greens give 3.95 s of lost time a phase against the 4.61 s planned with.
