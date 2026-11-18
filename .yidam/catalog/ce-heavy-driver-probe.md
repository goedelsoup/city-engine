---
name: city-engine heavy driver probe
description: An example that builds six heavy drivers from the game's car set and traffic-design's held truck figures, the game's own, the freeway column, the simulator's rule, a 2 s time headway, the semitrailer by the column's set and by the game's driving, places each at the fourth position of a standing queue of ten and prints the rear-to-rear headways and front crossing speeds by position with the heavy's headway over the all-car queue's, then runs the starter city twenty minutes from hour 17 under each and prints the heavy vehicles' and cars' speeds, standing shares, presence, the heavy share of micro's metres, the minimum gap, the braking and the same-lane overlaps.
type: report
location:
  - kind: file
    value: crates/game/examples/heavy-driver-probe.rs
---

Run with `cargo run --release -p game --example heavy-driver-probe -- [minutes]`, read at
commit c07d2129. It takes the car set the game plays by, Lankershim's pooled fit, and builds
six heavy drivers beside it: A the game's own, 12 m at two thirds of the car's desired speed;
B Treiber and Kesting's freeway truck column at 12 m, v0 the lesser of the car's and 80 km/h;
C their simulator's rule, T × 1.1 and a × 0.8 at the city scenario's 10 m; D the car set with
T 2 s at 12 m; E the clearance-time tables' 19.8 m tractor-semitrailer by the column's set with
its 0.57 m/s² from a stop; F that 19.8 m under the game's driving. The figures come from
game::HeavyComparatorDefaults, read around the pack by binding::game_heavy_driver_comparators.
Part 1 places ten standing vehicles on the harness's 400 m approach through a 50.25 s red, the
fourth the heavy one, with the discharge observer's first_position at 2 and min_cars at the
queue, and reads the first counted queue, so a second standing car is not registered as a
second head; own is the heavy's headway over the all-car queue's at its position, pair the
heavy's and its follower's over the all-car pair. Part 2 runs the starter city from hour 17
under each driver with the game's heavy share of trip ends and its walkers, sampling micro's
vehicles each second. Its output at 20 minutes:

    heavy driver probe — traffic-design's held truck figures beside the game's heavy vehicle, weakest tier [inference]; the car set is lankershim-2005-pooled-fit
    the held figures: freeway column v0 22.22 m/s, T 1.8 s, s0 3 m, a 0.5 m/s², b 1 m/s²; T of the order of 2 s; simulator T x 1.1, a x 0.8, city length 10 m; Kentucky 4.42 s over 2.19 s = PCE 2.018; semitrailer 19.8 m, a 0.57 m/s²

    driver                                        v0 m/s    T s      a      b   s0 m  len m
    cars only                                      19.99  1.114  3.814  1.086  2.983    5.0
    A game: car set, 12 m, v0 x 0.667              13.33  1.114  3.814  1.086  2.983   12.0
    B errata freeway column, 12 m                  19.99  1.800  0.500  1.000  3.000   12.0
    C simulator rule: T x 1.1, a x 0.8, 10 m       19.99  1.225  3.051  1.086  2.983   10.0
    D car set with T 2 s, 12 m                     19.99  2.000  3.814  1.086  2.983   12.0
    E semitrailer: column, 19.8 m, a 0.57          19.99  1.800  0.570  1.000  3.000   19.8
    F game's driving, 19.8 m                       13.33  1.114  3.814  1.086  2.983   19.8

    1. a queue of 10 placed standing through a 50.25 s red on the harness's 400 m approach, the vehicle at position 4 the heavy one; rear-to-rear headways by position, s
    driver                                          p2    p3    p4    p5    p6    p7    p8    p9   p10    sum    own    pair  PCEown  PCEpair
    cars only                                     2.25  1.95  1.81  1.75  1.72  1.71  1.72  1.72  1.73  16.36   1.81   3.56       1        1
    A game: car set, 12 m, v0 x 0.667             2.25  1.95  2.54  1.76  1.76  1.77  1.78  1.79  1.80  17.39   2.54   4.30   1.402    1.208
    B errata freeway column, 12 m                 2.25  1.95  8.63  2.30  2.20  2.12  2.06  2.02  1.98  25.51   8.63  10.93   4.762    3.068
    C simulator rule: T x 1.1, a x 0.8, 10 m      2.25  1.95  2.43  1.71  1.70  1.70  1.71  1.72  1.73  16.91   2.43   4.15   1.343    1.165
    D car set with T 2 s, 12 m                    2.25  1.95  3.07  1.73  1.72  1.72  1.72  1.73  1.74  17.63   3.07   4.80   1.696    1.349
    E semitrailer: column, 19.8 m, a 0.57         2.25  1.95  9.01  2.12  2.05  2.00  1.96  1.93  1.90  25.16   9.01  11.13   4.969    3.125
    F game's driving, 19.8 m                      2.25  1.95  3.25  1.74  1.75  1.76  1.78  1.79  1.80  18.06   3.25   4.99   1.792    1.401
       own: the heavy's headway at p4 over the all-car queue's; pair: the heavy's and its follower's over the all-car pair; Kentucky's through combination truck is 2.018 of a car
       front crossing speed by position, m/s (queues the observer counted in each run: [1, 1, 1, 1, 1, 1, 1]):
       cars only                                 p2  6.13 p3  8.17 p4  9.62 p5 10.62 p6 11.27 p7 11.68 p8 11.93 p9 12.07 p10 12.16
       A game: car set, 12 m, v0 x 0.667         p2  6.13 p3  8.17 p4  9.34 p5 10.77 p6 11.07 p7 11.22 p8 11.30 p9 11.34 p10 11.37
       B errata freeway column, 12 m             p2  6.13 p3  8.17 p4  5.05 p5  6.34 p6  6.91 p7  7.43 p8  7.89 p9  8.31 p10  8.68
       C simulator rule: T x 1.1, a x 0.8, 10 m  p2  6.13 p3  8.17 p4  9.61 p5 11.21 p6 11.73 p7 12.03 p8 12.21 p9 12.30 p10 12.36
       D car set with T 2 s, 12 m                p2  6.13 p3  8.17 p4  9.21 p5 11.00 p6 11.49 p7 11.79 p8 11.98 p9 12.09 p10 12.17
       E semitrailer: column, 19.8 m, a 0.57     p2  6.13 p3  8.17 p4  5.38 p5  7.37 p6  7.91 p7  8.40 p8  8.84 p9  9.23 p10  9.57
       F game's driving, 19.8 m                  p2  6.13 p3  8.17 p4  9.34 p5 11.29 p6 11.45 p7 11.51 p8 11.53 p9 11.54 p10 11.55

    2. the starter city from hour 17 for 20 minutes under each heavy driver, the game's heavy share of trip ends and its walkers; micro's vehicles sampled each second
    driver                                         hv m/s  car m/s hv stand car stnd   hv on  car on  exited hv share min gap     brake  lanes overlap hv ovl
    A game: car set, 12 m, v0 x 0.667               3.764    4.095    0.582    0.595    16.9   182.7    1196   0.0781    2.35    5.67e1   3262       0      0
    B errata freeway column, 12 m                   2.840    3.731    0.546    0.617    20.3   194.9    1177   0.0737    1.20    1.16e3   2996       0      0
    C simulator rule: T x 1.1, a x 0.8, 10 m        3.761    4.199    0.614    0.588    17.5   176.3    1227   0.0820    2.35    2.16e1   3058       0      0
    D car set with T 2 s, 12 m                      3.844    4.125    0.572    0.590    18.0   179.7    1205   0.0853    2.29    2.49e1   3220       0      0
    E semitrailer: column, 19.8 m, a 0.57           2.727    3.867    0.571    0.606    21.3   185.3    1161   0.0752   -7.95    1.02e8   3052       0      0
    F game's driving, 19.8 m                        3.590    4.155    0.602    0.590    17.1   177.4    1221   0.0767    2.35    2.05e1   3183       0      0
       hv/car m/s: time-mean speed of the heavy vehicles and the cars on micro; stand: share of samples below 0.5 m/s; on: mean vehicles present; hv share: heavy metres over all micro metres
       overlap: sampled same-lane pairs whose follower's front lay past the leader's rear; hv ovl: those with a heavy vehicle in them

What it reads: the game's heavy vehicle is 1.40 of a car in a queue by its own headway and
1.21 with its follower, where the Kentucky study's combination truck is 2.02 and HCM 2000's
equivalent 2.0; the drivers that keep the car set's acceleration sit at 1.34 to 1.79 whatever
their length, and the two that take the column's or the semitrailer's acceleration at 4.76 and
4.97, holding every later position's front under 9.6 m/s where the all-car queue reaches 12.2;
the starter city's throughput is unmoved, 1161 to 1227 exits, the heavy share of micro's metres
0.074 to 0.085. The semitrailer's run reads a minimum gap of −7.95 m with braking at 1e8 and no
same-lane overlap, a lane change under a rear hanging back from the next lane. The figures are
evidence about the engine, never about cities.
