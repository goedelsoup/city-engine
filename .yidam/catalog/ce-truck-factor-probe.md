---
name: city-engine truck-factor probe
description: An example that designs every street of the starter city for its founding weekday ESALs under each pairing of a car's and a heavy vehicle's truck factor civic-infrastructure's pack allows, twenty pairings and five weighed by QRFM's dwelling mix, and prints the city's weekday ESALs, the heavy vehicles' share, the structural numbers, the median HERS floor and the serviceability with the heavy share times 1.5, beside SUDAS's assumptions.
type: report
location:
  - kind: file
    value: crates/game/examples/truck-factor-probe.rs
---

Run with `cargo run --release -p game --example truck-factor-probe`, read at commit ded961a6.
Its output:

    80 of 80 links carry vehicles in a weekday: 186493.1 car and 24543.2 heavy passes; pavements designed for 15 years at growth 1 on 7500 psi, terminal 2.5
    the game's default: pavement-esal-heavy-factor / nhi-05-037-main-highway-2006/tf_class_9, a car that set's tf_light_vehicles
    
    pairing                                          car     heavy  weekday ESALs  heavy %  SN least / median / most  HERS floor  psi at 15 yr, heavy x1.5  worn
    NHI class 9 (default)                           0.0008   1.090        26901.3    99.4%   2.890 /  3.029 /  3.406       4.500                    1.4688   80 of 80
    NHI class 5, two-axle six-tire single unit      0.0008   0.300         7512.2    98.0%   2.339 /  2.451 /  2.756       3.750                    0.3285   80 of 80
    NHI class 6, three-axle single unit             0.0008   1.330        32791.7    99.5%   2.986 /  3.130 /  3.519       5.250                    1.5691   80 of 80
    NHI class 7, four-or-more-axle single unit      0.0008   3.360        82614.4    99.8%   3.477 /  3.643 /  4.081       5.250                    1.8773   80 of 80
    NHI class 8, four-or-fewer-axle single trailer  0.0008   0.860        21256.4    99.3%   2.779 /  2.913 /  3.276       4.500                    1.3269   80 of 80
    NHI class 10, six-or-more-axle single trailer   0.0008   2.880        70833.6    99.8%   3.391 /  3.553 /  3.983       5.250                    1.8399   80 of 80
    Pavement Interactive class 5                    0.0008   0.260         6530.4    97.7%   2.286 /  2.395 /  2.692       3.750                    0.2260   80 of 80
    Pavement Interactive class 6                    0.0008   0.420        10457.3    98.6%   2.471 /  2.590 /  2.912       4.500                    0.6854   80 of 80
    Pavement Interactive class 9                    0.0008   1.200        29601.0    99.5%   2.936 /  3.078 /  3.460       4.500                    1.5192   80 of 80
    Florida WIM class 9, SN 3                       0.0008   1.050        25919.6    99.4%   2.872 /  3.011 /  3.385       4.500                    1.4482   80 of 80
    Florida WIM class 9, SN 5                       0.0008   0.990        24447.0    99.4%   2.844 /  2.981 /  3.353       4.500                    1.4144   80 of 80
    TS&W 1998 loaded three-axle single unit         0.0008   1.480        36473.1    99.6%   3.039 /  3.186 /  3.580       5.250                    1.6168   80 of 80
    TS&W 1998 loaded 3-S2                           0.0008   2.370        58316.6    99.7%   3.284 /  3.442 /  3.862       5.250                    1.7859   80 of 80
    Fwa 1993 tractor-semitrailer, Fwa car           0.0004   2.000        49161.0    99.8%   3.192 /  3.346 /  3.758       5.250                    1.7299   80 of 80
    Fwa 1993 bus, Fwa car                           0.0004   0.390         9646.4    99.2%   2.437 /  2.555 /  2.874       4.500                    0.5604   80 of 80
    King County 1987 bus, 50% full                  0.0008   1.600        39418.3    99.6%   3.078 /  3.227 /  3.626       5.250                    1.6492   80 of 80
    SUDAS Type A mix, NHI car                       0.0008   0.492        12224.5    98.8%   2.536 /  2.658 /  2.989       4.500                    0.8617   80 of 80
    SUDAS Type B mix, NHI car                       0.0008   0.677        16764.9    99.1%   2.672 /  2.801 /  3.150       4.500                    1.1533   80 of 80
    SUDAS Type C mix, NHI car                       0.0008   0.919        22704.4    99.3%   2.810 /  2.945 /  3.312       4.500                    1.3694   80 of 80
    SUDAS Type A mix, Fwa car                       0.0004   0.492        12149.9    99.4%   2.532 /  2.655 /  2.987       4.500                    0.8396   80 of 80
    
    QRFM fhwa-1996 at a dwelling: 0.099 single-unit, 0.038 combination trips a day, 0.251 four-tire left out; single-unit 72.3% of the game's heavy ends at a dwelling
    QRFM-weighed NHI class 5 single unit, class 9 combination  0.0008   0.519        12890.2    98.8%   2.558 /  2.681 /  3.015       4.500                    0.9163   80 of 80
    QRFM-weighed NHI class 6 single unit, class 9 combination  0.0008   1.263        31157.8    99.5%   2.961 /  3.104 /  3.489       4.500                    1.5447   80 of 80
    QRFM-weighed Pavement Interactive class 5 and 9  0.0008   0.521        12929.6    98.8%   2.560 /  2.682 /  3.017       4.500                    0.9194   80 of 80
    QRFM-weighed Pavement Interactive class 6 and 9  0.0008   0.636        15767.3    99.1%   2.645 /  2.772 /  3.118       4.500                    1.1026   80 of 80
    QRFM-weighed TS&W 1998 loaded three-axle single unit and 3-S2  0.0008   1.727        42531.9    99.6%   3.117 /  3.268 /  3.671       5.250                    1.6791   80 of 80
    
    SUDAS's composites (sudas-2019-iowa-urban-truck-mixes-flexible) are computed at SN 3.25 and terminal serviceability 2.25; the game's streets are designed at SN 2.890 / 3.029 / 3.406 to terminal 2.5; the pack's set carries no light vehicle's factor, its parameters: tf_type_a 0.492, tf_type_b 0.677, tf_type_c 0.919, g_two_percent_fifty_years 1.692, y_city_street_analysis_period 50, y_high_volume_urban -, y_initial_service_life_flexible 15, y_low_volume_paved -

The vehicles a day are game::Game::vehicles_a_day after the demand is set with the game's fleet
and once more with the industrial parks' heavy share times 1.5, a trial the level does not set;
each pairing turns them into ESALs by its two factors, so no pairing runs the demand again. The
pavements are the game's design, sim_core::pavement::Design::pavement, for the founding ESALs
under the pairing, 15 years at growth 1 on 7,500 psi to terminal 2.5; the HERS floor is
binding::HersThickness::sn_floor for the design-life ESALs, read around the pack as the street
redesign probe reads it, its median over the links. The pairings are every heavy factor in the
pack's eight design-ESAL sets beside NHI-05-037's tf_light_vehicles, 0.0008, and Fwa 1993's
tf_passenger_car, 0.0004, where the set gives a car or the mix is read beside Fwa's. The weighed
rows take land-use-activity's QRFM fhwa-1996 set, 0.099 single-unit and 0.038 combination trucks
a day at a dwelling, four-tire left out as the game leaves them out, and weigh a single-unit
class's factor and class 9's by them. Its doc comment says nothing is fitted, the default is
kept unless a decision takes another, and the output is evidence about the engine, never about
cities.

What the output says of the engine. Heavy vehicles carry 98.0 to 99.8 percent of the city's
weekday ESALs under every pairing, so the car's factor, 0.0008 or 0.0004, moves the city's by
under 1 percent: SUDAS Type A reads 12,224.5 beside NHI's car and 12,149.9 beside Fwa's. The
heavy factor scales the load: weekday ESALs run from 6,530.4 at Pavement Interactive's class 5,
0.26, to 82,614.4 at NHI's class 7, 3.36, against 26,901.3 at the default's class 9, 1.09, and
the median structural number from 2.395 to 3.643 against 3.029; the median HERS floor, 3.75,
4.5 or 5.25 by band, is above the median structural number in every pairing. Weighed by the
dwelling's mix, 72.3 percent single-unit, NHI's classes 5 and 9 give 0.519 and Pavement
Interactive's 0.521, beside SUDAS Type A's 0.492, three readings within 6 percent of each other
and half the default; NHI's class 6 for the single unit gives 1.263 and Pavement Interactive's
0.636. With the heavy share times 1.5 every street wears out before 15 years under every
pairing, as each is designed for exactly the load it carries, and the mean serviceability after
15 years falls further the smaller the factor, 1.4688 at class 9, 0.8617 at Type A, 0.3285 at
NHI's class 5: a street designed for fewer ESALs has the lower structural number, and the
AASHTO equation's serviceability loss grows faster with load at a lower one. SUDAS's composites
are computed at SN 3.25 and terminal 2.25; the game's streets at the default are designed at
SN 2.890 to 3.406 to terminal 2.5.

Re-read at 5c9e0149, civic-infrastructure at 6024615. The ninth set's SUDAS class factors are run
as the heavy vehicle's beside NHI's light vehicle: class 5 0.344 gives 8,594 ESALs, class 6 0.687
17,012, class 8 1.315 32,426, class 9 1.273 31,395 with a median SN of 3.111, against 26,903 and
3.032 at the default's 1.09. QRFM-weighed, classes 5 and 9 give 0.602 and classes 6 and 9 0.850.
The class shares recompose each mix's composite: Type A 0.491 against 0.492, B 0.677 and C 0.919
exactly.
