---
name: city-engine mode probe
description: An example that prints the shares the game's work mode choice, Model 26W, gives a probe's commutes of 1 to 20 km to work zones of 0 to 50,000 employees a square mile, in and out of the CBD.
type: report
location:
  - kind: file
    value: crates/game/examples/mode-probe.rs
---

Run with `cargo run --release -p game --example mode-probe`, read at commit f59047f. It loads
Model 26W through `game::ModeChoiceDefaults` and runs it for a worker of household income
40,000 1990 dollars and one vehicle a worker, unless given others. "The commutes' speeds, waits
and costs are a probe's, not level content or corpus values: a car at 30 km/h with 2 min out of
the vehicle and 10 1990 cents a km, shared rides 5 and 10 min slower with 4 and 6 min out and
half and a third the cost, transit at 20 km/h with 10 min out and a 1990 dollar's fare, a bike
at 15 km/h and walking at 5 km/h."

Outside the CBD with no employment density, drive alone took 0.608 of 1 km trips, 0.774 of
5 km and 0.803 of 20 km, and walk 0.271 of 1 km trips. At 1,000 employees a square mile drive
alone took 0.130, 0.212 and 0.228; walk 0.676 of 1 km trips, transit 0.430 of 5 km and 0.546 of
20 km. At 10,000 and at 50,000 drive alone, both shared rides and bike took 0.000 at every
distance; walk 0.890 of 1 km trips and transit 0.801 of 5 km and 1.000 of 20 km. In the CBD the
shares moved toward transit: with no density drive alone took 0.535, 0.618 and 0.630 of 1, 5
and 20 km trips and transit 0.034, 0.189 and 0.227, and at 10,000 transit took 0.216 of 1 km
trips and 0.900 of 5 km.

Run at c010e17, with the density in the variable's own unit at 0, 24 and 1,068, the
estimation data's range, outside the CBD: drive alone took 0.608, 0.595 and 0.111 of 1 km
trips, 0.774, 0.764 and 0.182 of 5 km and 0.803, 0.794 and 0.196 of 20 km; in the CBD 0.535,
0.522 and 0.075 of 1 km and 0.630, 0.615 and 0.074 of 20 km. At 1,068 walk took 0.695 of 1 km
trips and transit 0.458 of 5 km and 0.582 of 20 km.
