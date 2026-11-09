---
name: city-engine street limit probe
description: An example that signs the streets beside the starter city's homes with a limit of 30 km/h, and compares it with no limit and with every street signed, printing the vehicle-km beside homes and elsewhere, the day's travel, and what the dwellings hear.
type: report
location:
  - kind: file
    value: crates/game/examples/street-limit-probe.rs
---

Run with `cargo run --release -p game --example street-limit-probe`, read at commit 858e3a88,
the game at fd25a70b. A weekday stands for every day and the city is as founded. Its output:

    limit 30 km/h; 44 of the city's links lie beside homes
    signed              links  car v0 beside homes km/h  vehicle-km beside homes  on the rest  person trips  vehicle trips  walked and cycled, h  average dwelling's Lden  loudest block's  relative risk
    none                    0                        72.0                    15153        16600         48274          42761                2899.1                    66.86            67.31        1.06477
    every street           80                        55.2                    15133        16575         48274          42702                2931.1                    64.10            64.53        1.05051
    beside homes           44                        55.2                    14927        16819         48274          42753                2902.9                    64.04            67.83        1.05023
    beside homes in 50     44                        55.2                    14989        16740         48274          42730                2915.8                    64.05            66.35        1.05025

44 of the city's 80 links lie beside homes. Signing them 30 km/h takes the cars' desired speed
on them from 72.0 to 55.2 km/h, as signing every street does. The vehicle-km beside homes fall
from 15153 to 14927, 226 or 1.5% fewer, and those on the other links rise from 16600 to 16819;
with every street signed they are 15133 and 16575. The vehicle trips fall from 42761 to 42753
with the homes' streets signed and to 42702 with every street, and the hours walked and cycled
rise from 2899.1 to 2902.9 and to 2931.1. The average dwelling's Lden falls from 66.86 dB to
64.04 dB with the homes' streets signed, against 64.10 dB with every street, and the relative
risk over the dwellings from 1.06477 to 1.05023, against 1.05051. The loudest block's level
rises from 67.31 to 67.83 dB with the homes' streets signed, where it falls to 64.53 dB with
every street. In a city signed 50 km/h the homes' streets signed 30 km/h give 64.05 dB on
average and 66.35 dB at the loudest block.
