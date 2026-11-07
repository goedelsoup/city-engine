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
