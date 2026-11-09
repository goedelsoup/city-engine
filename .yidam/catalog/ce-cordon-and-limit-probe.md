---
name: city-engine cordon and limit probe
description: An example that sweeps the charge on vehicles driving into the starter city's office blocks with the streets beside homes unsigned and signed 30 km/h, and prints the crossings in, the vehicle-km beside homes, past the offices and elsewhere, the day's travel, and what the dwellings and the loudest block hear.
type: report
location:
  - kind: file
    value: crates/game/examples/cordon-and-limit-probe.rs
---

Run with `cargo run --release -p game --example cordon-and-limit-probe`, read at commit 428ca9f3,
the game at fd25a70b. A weekday stands for every day and the city is as founded. The cordon's
blocks are those with ITE land use 710, and the links past them are their kerbs and the links
back along the same streets, less those beside homes. Charges are 1990 dollars a vehicle. Its
output:

    limit 30 km/h on 44 links beside homes; cordon on blocks [(2, 2), (3, 2), (2, 3)], 4 links past them
    charge  homes' streets  crossing in a day  vehicle-km beside homes  past the offices  elsewhere  vehicle trips  walked and cycled, h  average dwelling's Lden  loudest home  loudest block  relative risk
       0.0        unsigned               2384                    15153              1477      15122          42761                2899.1                    66.86         67.31          67.31        1.06477
       0.0          signed               2383                    14927              1699      15120          42753                2902.9                    64.04         64.54          67.83        1.05023
       1.0        unsigned               2339                    15134              1475      15114          42716                2912.3                    66.86         67.31          67.31        1.06475
       1.0          signed               2338                    14909              1697      15111          42708                2916.1                    64.04         64.53          67.83        1.05022
       2.0        unsigned               2292                    15116              1472      15105          42670                2926.0                    66.85         67.28          67.28        1.06472
       2.0          signed               2292                    14891              1694      15103          42662                2929.8                    64.04         64.52          67.82        1.05019
       4.0        unsigned               2195                    15077              1467      15087          42572                2955.1                    66.85         67.28          67.28        1.06468
       4.0          signed               2194                    14852              1688      15085          42564                2958.9                    64.03         64.52          67.82        1.05015

The charge and the limit act almost apart. At 4 dollars the vehicles a day crossing into the
cordon fall from 2384 to 2195, the vehicle trips from 42761 to 42572 and the hours walked and
cycled rise from 2899.1 to 2955.1, but the vehicle-km past the offices fall only from 1477 to
1467 unsigned and from 1699 to 1688 signed, and the loudest block's level only from 67.83 to
67.82 dB with the homes' streets signed. Signing the homes' streets leaves the crossings in as
they were, 2383 against 2384 with no charge. The average dwelling hears 64.04 dB with the homes'
streets signed at no charge and 64.03 dB at 4 dollars, and the relative risk over the
dwellings falls from 1.05023 to 1.05015.
