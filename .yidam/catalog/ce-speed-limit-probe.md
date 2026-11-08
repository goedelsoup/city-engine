---
name: city-engine speed limit probe
description: An example that signs the starter city's streets with no limit and with limits of 50, 40 and 30 km/h, and prints for each the cars' and heavy vehicles' desired speeds, a lane's capacity, the day's travel, and the level the average dwelling hears with the risk over its dwellings.
type: report
location:
  - kind: file
    value: crates/game/examples/speed-limit-probe.rs
---

Run with `cargo run --release -p game --example speed-limit-probe`, read at commit bfd97023,
the game at d00a9875. A weekday stands for every day and the city is as founded. Its output:

    limit km/h  car v0 km/h  heavy v0 km/h  lane capacity veh/h  person trips  vehicle trips  walked and cycled, h  vehicle-km  average dwelling's Lden  loudest block's  relative risk
          none         72.0           48.0                 1928         48274          42761                2899.1      157282                    66.86            67.31        1.06477
            50         63.2           48.0                 1841         48274          42734                2913.8      157188                    65.50            65.95        1.05772
            40         59.2           44.8                 1797         48274          42719                2921.9      157136                    64.83            65.27        1.05426
            30         55.2           40.8                 1749         48274          42702                2931.1      157077                    64.10            64.53        1.05051

A limit of 50 km/h takes the cars' desired speed from 72.0 to 63.2 km/h and leaves the heavy
vehicles' 48.0 km/h, already below it; 40 and 30 km/h take the cars to 59.2 and 55.2 km/h and
the heavy vehicles to 44.8 and 40.8 km/h. A lane's capacity falls from 1928 to 1841, 1797 and
1749 vehicles an hour. The day's 48274 person trips do not change, the vehicle trips fall from
42761 to 42702 at 30 km/h as the hours walked and cycled rise from 2899.1 to 2931.1, and the
vehicle-km fall from 157282 to 157077. The average dwelling's Lden falls from 66.86 to 65.50,
64.83 and 64.10 dB, the loudest block's from 67.31 to 64.53 dB at 30 km/h, and the relative risk
over the dwellings from 1.06477 to 1.05772, 1.05426 and 1.05051.
