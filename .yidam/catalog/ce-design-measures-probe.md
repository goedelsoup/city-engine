---
name: city-engine design measures probe
description: An example that measures land-use-activity's design dimension over the starter city and around each block, intersections of three or more legs within Clifton's half mile, cuts the nine blocks north–south one after another, and sets the engine's kilometres a person trip and walk share against the density beside the pack's design effects, −0.12 and −0.14 on vehicle-miles and 0.39 on walking, fitting nothing; on the free city it measures only.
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
