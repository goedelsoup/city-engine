---
name: city-engine distribution draw probe
description: An example that checks each end's weekday arrivals in the starter city against the closed form of the singly constrained gravity model the game distributes trips by, then runs rounds of development and prints, over the ends whose departures held, those drawing more and less and the most either moved, beside the day's heavy trips, those running gate to gate, the car and heavy vehicle-links, the links per heavy trip and the weekday ESALs.
type: report
location:
  - kind: file
    value: crates/game/examples/distribution-draw-probe.rs
---

Run with `cargo run --release -p game --example distribution-draw-probe`, read at commit
58edacc3. Its output:

    25 ends; each end's weekday arrivals stray from the closed form by at most 1.6e-14 of them
    as founded, the city's ends draw 1.000000 of what they send, 3323.97 heavy trips a day, 2820.83 of them gate to gate
    round  ends held  drawing more  drawing less  most fall  most rise  arrivals / departures  heavy a day  gate to gate
        1         24             0            24   -0.0038%    0.0000%               1.000000      3324.14       2819.28
        2         24             0            24   -0.0081%    0.0000%               1.000000      3324.35       2817.47
        3         24             0            24   -0.0126%    0.0000%               1.000000      3324.58       2815.55
        4         24             0            24   -0.0176%    0.0000%               1.000000      3324.83       2813.36
    round 5: new floor pays nowhere; nothing grew
    round  vehicle trips a day  car vehicle-links  heavy vehicle-links  links per heavy trip  weekday ESALs
        0              42761.3           197238.6              16957.9                5.1017        18641.9
        1              42779.4           197322.5              16956.3                5.1010        18640.2
        2              42800.5           197420.5              16954.5                5.1001        18638.3
        3              42823.1           197525.4              16952.5                5.0992        18636.3
        4              42848.8           197644.4              16950.3                5.0981        18634.0

The ends are game::StarterCity::ends, the city's 16 gates and its 9 blocks, and each hour's trips
game::city_trips at the gameplay default macro-trip-distribution, which spreads each end's trips
over the others in proportion to what each sends and lets no trip end where it started. In an
hour where end i sends r_i of the R all the ends send, the probe's closed form has end j draw r_j
times the sum over the other ends of r_i / (R - r_i), and every end's weekday arrivals, summed
over 24 hours, match it to within 1.6e-14 of them. Each round is game::DevelopmentDefaults::develop,
as the viewer's B runs it, and an end holds if its weekday departures stay within one part in a
billion of the city's as founded. Heavy trips are game::heavy_trips at the fleet defaults, a
trip's rate times the larger heavy share of its two ends. Vehicle trips a day are those the game
routes after any split by mode. Car and heavy vehicle-links are game::Game::esals_a_day with one
ESAL for a light vehicle and none for a heavy one, and the reverse, so their sum weighted by the
pavement defaults' factors is the weekday ESALs; links per heavy trip is heavy vehicle-links over
heavy trips a day.
Every round grows only the mixed block at column 2, row 3, and the 24 ends that hold all draw
less, by up to 0.0176% after four rounds, while the city's arrivals stay equal to its departures.
Only industrial parks, land use 130, give an end a heavy share, and in starter-city.toml they lie behind
the four north gates, so every heavy trip starts or ends at one of them; as the grown block draws
more of them, fewer run to gates across the city, and the links per
heavy trip fall from 5.1017 to 5.0981. So the heavy vehicle-links fall from 16957.9 to 16950.3
while heavy trips rise from 3323.97 to 3324.83 and car vehicle-links rise, and the weekday ESALs
fall from 18641.9 to 18634.0. Its doc comment says that what an end draws hangs on what every end
sends, and only what it sends is its own, and that the output is evidence about the engine,
never about cities.

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    25 ends; each end's weekday arrivals stray from the closed form by at most 7.3e-15 of them
    as founded, the city's ends draw 1.000000 of what they send, 3321.48 heavy trips a day, 2826.00 of them gate to gate
    round  ends held  drawing more  drawing less  most fall  most rise  arrivals / departures  heavy a day  gate to gate
        1         24             0            24   -0.0039%    0.0000%               1.000000      3321.66       2824.45
        2         23             0            23   -0.0219%    0.0000%               1.000000      3322.91       2815.07
        3         23             0            23   -0.0264%    0.0000%               1.000000      3323.14       2813.14
        4         23             0            23   -0.0313%    0.0000%               1.000000      3323.40       2810.96
        5         23             0            23   -0.0500%    0.0000%               1.000000      3324.84       2800.42
        6         23             0            23   -0.0551%    0.0000%               1.000000      3325.16       2797.87
        7         23             0            23   -0.0606%    0.0000%               1.000000      3325.50       2795.08
    round 8: new floor pays nowhere; nothing grew
    round  vehicle trips a day  car vehicle-links  heavy vehicle-links  links per heavy trip  weekday ESALs
        0              42675.0           196775.2              16948.2                5.1026        18631.0
        1              42692.7           196857.1              16946.7                5.1019        18629.4
        2              42789.3           197299.0              16943.1                5.0989        18625.9
        3              42811.5           197401.4              16941.2                5.0980        18623.8
        4              42836.6           197517.4              16939.0                5.0969        18621.6
        5              42946.8           198021.6              16935.0                5.0935        18617.6
        6              42976.4           198158.2              16932.5                5.0922        18615.0
        7              43008.9           198308.5              16929.8                5.0909        18612.1

The figures that move are those the quantitative city's prices or the development they drive
reach.
