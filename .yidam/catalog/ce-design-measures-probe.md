---
name: city-engine design measures probe
description: An example that measures land-use-activity's design dimension over the starter city and around each block, intersections of three or more legs within Clifton's half mile and the share of them that are four-way, cuts the nine blocks north–south one after another, and sets the engine's kilometres a person trip, walk share and walked trips against the density and against the share beside the pack's design effects, −0.12 and −0.14 on vehicle-miles and 0.39 on walking, and the corpus's unexported elasticities to the share, −0.12, −0.06 and −0.06, fitting nothing; on the free city it measures only.
type: report
location:
  - kind: file
    value: crates/game/examples/design-measures-probe.rs
---

Run with `cargo run --release -p game --example design-measures-probe`, read at commit
07e5023d, the game at 7783d100. The measures are DesignMeasureDefaults::load and
StarterCity::design_measures: a junction counts where three or more legs meet, within the
buffer of a block's centre, the disc clipped to the city's extent; the day is the sum over
24 hours of Game::travel's persons and walkers and of the vehicle trip rates and
vehicle-kilometres; each cut is Game::build_street through a block's middle with no works
time, opened at once, and the arc elasticities are from the founded city's figures. The
corpus's two figures on the right are the gameplay defaults design-vmt-elasticity and
design-walking-elasticity, printed and applied to nothing. Its output on the starter city:

    starter-city.toml
    land-use-activity's pack at f966ab04 on design, and what the engine does with it:
      Clifton 2015 urban context adjustment, set model-i: beta_std_intersection_density -0.117, the one parameter of the model the pack exports; the corpus says it is not applied on its own, and the engine applies it to nothing
      the pack exports 8 effects and none from the design dimension; Ewing and Cervero's elasticities to intersection density are read around it as unexported gameplay defaults: VMT -0.12, walking 0.39, the corpus's, fitted to nothing
      the engine counts a junction of 3 or more legs within 804.7 m of a block's centre, clipped to the city
    the city as founded:
      16 intersections over 0.5776 km²: 27.70 a km², 71.7 a square mile, 0.1121 an acre
      the buffer reaches the city's every corner from every block, so each block reads the city's figure
      block  centre m        intersections  area km²  a km²
      (1, 1)  ( 260.0,  260.0)             16    0.5776   27.70
      (2, 1)  ( 380.0,  260.0)             16    0.5776   27.70
      (3, 1)  ( 500.0,  260.0)             16    0.5776   27.70
      (1, 2)  ( 260.0,  380.0)             16    0.5776   27.70
      (2, 2)  ( 380.0,  380.0)             16    0.5776   27.70
      (3, 2)  ( 500.0,  380.0)             16    0.5776   27.70
      (1, 3)  ( 260.0,  500.0)             16    0.5776   27.70
      (2, 3)  ( 380.0,  500.0)             16    0.5776   27.70
      (3, 3)  ( 500.0,  500.0)             16    0.5776   27.70
      the day: 46671 person trips, walk share 0.0984, 42122 vehicle trips, 155411.4 vehicle-km, 3.330 km a person trip, 3.690 km a vehicle trip
    cutting each block north–south through the middle, one after another:
      cut    a km²  person trips  walk share  vehicle-km  km a person trip  km a vehicle trip  | arc elasticity from founded: km a person trip  walk share  | corpus -0.12 0.39
      (1, 1)   31.16         46579      0.0982    155336.4             3.335              3.694  | +0.013  -0.019
      (2, 1)   34.63         46486      0.0981    155263.1             3.340              3.699  | +0.014  -0.015
      (3, 1)   38.09         46394      0.0978    155410.6             3.350              3.709  | +0.019  -0.018
      (1, 2)   39.82         46301      0.0976    155129.6             3.350              3.708  | +0.017  -0.023
      (2, 2)   41.55         46013      0.0967    154972.4             3.368              3.723  | +0.028  -0.042
      (3, 2)   43.28         45911      0.0964    155131.0             3.379              3.733  | +0.033  -0.045
      (1, 3)   45.01         45819      0.0961    154867.4             3.380              3.733  | +0.031  -0.049
      (2, 3)   46.75         45670      0.0955    154802.8             3.390              3.740  | +0.034  -0.056
      (3, 3)   48.48         45578      0.0952    154769.9             3.396              3.745  | +0.035  -0.060
    the city with every block cut:
      28 intersections over 0.5776 km²: 48.48 a km², 125.6 a square mile, 0.1962 an acre

And with `-- maps/free-city.toml`, the measures only, a free map's blocks not being cut:

    free-city.toml
    land-use-activity's pack at f966ab04 on design, and what the engine does with it:
      Clifton 2015 urban context adjustment, set model-i: beta_std_intersection_density -0.117, the one parameter of the model the pack exports; the corpus says it is not applied on its own, and the engine applies it to nothing
      the pack exports 8 effects and none from the design dimension; Ewing and Cervero's elasticities to intersection density are read around it as unexported gameplay defaults: VMT -0.12, walking 0.39, the corpus's, fitted to nothing
      the engine counts a junction of 3 or more legs within 804.7 m of a block's centre, clipped to the city
    the city as founded:
      10 intersections over 0.6300 km²: 15.87 a km², 41.1 a square mile, 0.0642 an acre
      block  centre m        intersections  area km²  a km²
      (1, 0)  ( 283.5,  252.4)             10    0.6300   15.87
      (2, 0)  ( 659.2,  335.7)             10    0.6300   15.87
      (3, 0)  ( 527.6,  324.5)             10    0.6300   15.87
      (4, 0)  ( 316.1,  410.7)             10    0.6300   15.87
      the day: 30805 person trips, walk share 0.0827, 28560 vehicle trips, 113203.4 vehicle-km, 3.675 km a person trip, 3.964 km a vehicle trip
    a free map's blocks are not cut; the measures and the day are the probe's output here

Re-read at e9ee8a9b. The probe reads the pack's design effects and prints them with their
bases, and adds the walked trips' arc elasticity; its measures and the day are unchanged, the
nine cuts ending at 48.48 a km² with +0.035 of the kilometres a person trip, −0.060 of the walk
share and −0.102 of the walked trips, against the pack's −0.12 and −0.14 on vehicle-miles and
0.39 on walking. The free city's output is as before. The header's lines on the pack:

      the pack exports 12 effects, 4 from the design dimension; on vehicle-miles traveled: Decrease
      the engine counts a junction of 3 or more legs within 804.7 m of a block's centre, clipped to the city; whether that is what the studies counted the corpus holds open

The cuts:

      cut    a km²  person trips  walk share  vehicle-km  km a person trip  km a vehicle trip  | arc elasticity from founded: km a person trip  walk share  walked trips  | corpus VMT -0.12 and -0.14, walking 0.39
      (1, 1)   31.16         46579      0.0982    155336.4             3.335              3.694  | +0.013  -0.019  -0.036
      (2, 1)   34.63         46486      0.0981    155263.1             3.340              3.699  | +0.014  -0.015  -0.033
      (3, 1)   38.09         46394      0.0978    155410.6             3.350              3.709  | +0.019  -0.018  -0.037
      (1, 2)   39.82         46301      0.0976    155129.6             3.350              3.708  | +0.017  -0.023  -0.045
      (2, 2)   41.55         46013      0.0967    154972.4             3.368              3.723  | +0.028  -0.042  -0.077
      (3, 2)   43.28         45911      0.0964    155131.0             3.379              3.733  | +0.033  -0.045  -0.082
      (1, 3)   45.01         45819      0.0961    154867.4             3.380              3.733  | +0.031  -0.049  -0.087
      (2, 3)   46.75         45670      0.0955    154802.8             3.390              3.740  | +0.034  -0.056  -0.098
      (3, 3)   48.48         45578      0.0952    154769.9             3.396              3.745  | +0.035  -0.060  -0.102

Re-read at 8837c9d4, with the kerb split at frontage since 9257b845, which moved the cut
figures a little from the above (the ninth cut's walk share 0.0949 against 0.0952, its walked
trips' arc elasticity −0.106 against −0.102; the free city's day 0.0822 and 28573 vehicle trips
against 0.0827 and 28560). The probe now prints the share of intersections that are four-way
for the city and each block, the corpus's three elasticities to it read around the pack as
gameplay defaults with their spans, and over the cuts the arc elasticities against the share
beside those against density. The header's new lines:

      on the share of intersections that are four-way the pack exports nothing; the corpus holds these, read around the pack as gameplay defaults:
        four-way-vmt-elasticity-ewing-cervero-2010: elasticity -0.12 (Verified), from built-environment-dimension/design.yml: "The four-way share is a different measure with a different result: it lowers VMT like intersection density, −0.12 over 3 studies, but its elasticity of walking is −0.06, against 0.39. [verified]"
        four-way-vmt-elasticity-stevens-2017: elasticity -0.06 (Verified), from pathway/design-reduces-vmt.yml: "For the share of intersections that are four-way the two give −0.12 (3 studies, 1 controlling for self-selection) and −0.06. [verified]"
        four-way-walking-elasticity: elasticity -0.06 (Verified), from pathway/design-increases-walking.yml: "The share of four-way intersections has the opposite sign, −0.06 over 5 studies. [verified]"
      the engine counts a junction of 3 or more legs within 804.7 m of a block's centre, clipped to the city, and four-way where four or more meet; whether that is what the studies counted the corpus holds open

The founded city and its blocks:

    the city as founded:
      16 intersections over 0.5776 km²: 27.70 a km², 71.7 a square mile, 0.1121 an acre; 16 of them four-way, a share of 1.0000
      the buffer reaches the city's every corner from every block, so each block reads the city's figures
      block  centre m        intersections  area km²  a km²  four-way  share
      (1, 1)  ( 260.0,  260.0)             16    0.5776   27.70        16  1.0000
      (2, 1)  ( 380.0,  260.0)             16    0.5776   27.70        16  1.0000
      (3, 1)  ( 500.0,  260.0)             16    0.5776   27.70        16  1.0000
      (1, 2)  ( 260.0,  380.0)             16    0.5776   27.70        16  1.0000
      (2, 2)  ( 380.0,  380.0)             16    0.5776   27.70        16  1.0000
      (3, 2)  ( 500.0,  380.0)             16    0.5776   27.70        16  1.0000
      (1, 3)  ( 260.0,  500.0)             16    0.5776   27.70        16  1.0000
      (2, 3)  ( 380.0,  500.0)             16    0.5776   27.70        16  1.0000
      (3, 3)  ( 500.0,  500.0)             16    0.5776   27.70        16  1.0000
      the day: 46671 person trips, walk share 0.0984, 42122 vehicle trips, 155411.4 vehicle-km, 3.330 km a person trip, 3.690 km a vehicle trip

The cuts, and the city with every block cut:

    cutting each block north–south through the middle, one after another:
      cut    a km²  four-way share  person trips  walk share  vehicle-km  km a person trip  km a vehicle trip  | arc elasticity from founded against a km²: km a person trip  walk share  walked trips  | against the four-way share: km a person trip  walk share  walked trips  | corpus, against intersection density: VMT -0.12 and -0.14, walking 0.39; against the four-way share: VMT -0.12 and -0.06, walking -0.06
      (1, 1)   31.16          0.8889         46579      0.0981    155348.4             3.335              3.694  | +0.013  -0.023  -0.039  | -0.013  +0.023  +0.039
      (2, 1)   34.63          0.8000         46486      0.0979    155296.7             3.341              3.699  | +0.014  -0.021  -0.039  | -0.014  +0.021  +0.039
      (3, 1)   38.09          0.7273         46394      0.0977    155458.2             3.351              3.709  | +0.020  -0.024  -0.042  | -0.020  +0.024  +0.042
      (1, 2)   39.82          0.7391         46301      0.0974    155183.8             3.352              3.709  | +0.018  -0.029  -0.051  | -0.021  +0.034  +0.061
      (2, 2)   41.55          0.7500         46013      0.0965    155043.2             3.370              3.724  | +0.029  -0.048  -0.083  | -0.041  +0.068  +0.117
      (3, 2)   43.28          0.7600         45911      0.0962    155212.7             3.381              3.734  | +0.034  -0.052  -0.089  | -0.055  +0.084  +0.144
      (1, 3)   45.01          0.7692         45819      0.0958    154943.8             3.382              3.733  | +0.032  -0.055  -0.093  | -0.059  +0.101  +0.172
      (2, 3)   46.75          0.7778         45670      0.0953    154875.3             3.391              3.741  | +0.035  -0.061  -0.102  | -0.073  +0.127  +0.213
      (3, 3)   48.48          0.7857         45578      0.0949    154836.8             3.397              3.746  | +0.036  -0.064  -0.106  | -0.083  +0.148  +0.247
    the city with every block cut:
      28 intersections over 0.5776 km²: 48.48 a km², 125.6 a square mile, 0.1962 an acre; 22 of them four-way, a share of 0.7857

And the free city's measures:

    the city as founded:
      10 intersections over 0.6300 km²: 15.87 a km², 41.1 a square mile, 0.0642 an acre; 7 of them four-way, a share of 0.7000
      the buffer reaches the city's every corner from every block, so each block reads the city's figures
      block  centre m        intersections  area km²  a km²  four-way  share
      (1, 0)  ( 283.5,  252.4)             10    0.6300   15.87         7  0.7000
      (2, 0)  ( 659.2,  335.7)             10    0.6300   15.87         7  0.7000
      (3, 0)  ( 527.6,  324.5)             10    0.6300   15.87         7  0.7000
      (4, 0)  ( 316.1,  410.7)             10    0.6300   15.87         7  0.7000
      the day: 30805 person trips, walk share 0.0822, 28573 vehicle trips, 113299.5 vehicle-km, 3.678 km a person trip, 3.965 km a vehicle trip
    a free map's blocks are not cut; the measures and the day are the probe's output here

The first row's three cuts each add two Ts and the share falls, 16 of 18, 20 and 22; the second
row's cuts join the first row's Ts on the street between them, so each adds one T and makes one
crossing, 17 of 23, 18 of 24, 19 of 25, and the third row's likewise, ending at 22 of 28. Against
the share, which falls as the density rises, every arc elasticity is the one against density with
its sign turned and a different scale: −0.083 of the kilometres a person trip, the corpus's sign
by that coincidence, +0.148 of the walk share and +0.247 of the walked trips against the corpus's
−0.06. Nothing is fitted.
