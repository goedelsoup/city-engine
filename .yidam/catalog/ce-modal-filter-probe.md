---
name: city-engine modal filter probe
description: An example that closes the street between the starter city's office blocks 2,2 and 3,2 to vehicles, with the streets beside homes unsigned and signed 30 km/h, and gives the vehicle-km beside homes, past the offices and elsewhere with the part between two gates, and the dwellings' noise.
type: report
location:
  - kind: file
    value: crates/game/examples/modal-filter-probe.rs
---

Run with `cargo run --release -p game --example modal-filter-probe`, read at commit a9751066,
the game at adfdabf7. A weekday stands for every day and the city is as founded. The street
closed is block 2,2's east kerb, link 67, and the link back along it, link 62, which is block
3,2's west kerb. The links past the offices are the kerbs of the blocks with ITE land use 710
and the links back along the same streets, less those beside homes. The links' vehicles are the
equilibrium's, and the part between two gates is the one the assignment's marking gives. Its
output:

    limit 30 km/h on 44 links beside homes; 4 links past the offices [(2, 2), (3, 2), (2, 3)]; the street closed is links [67, 62]
    street  homes' streets  on the closed street  vehicle-km beside homes  between gates  past the offices  between gates  elsewhere  between gates  vehicle trips  walked and cycled, h
      open        unsigned                  5795                    15153          11135              1477           1047      15122          13290          42761                2899.1
      open          signed                  6912                    14927          10941              1699           1239      15120          13288          42753                2902.9
    closed        unsigned                     0                    15836          11418              1057            826      15125          13291          42785                2899.7
    closed          signed                     0                    15702          11299              1187            942      15123          13289          42777                2903.7
    street  homes' streets  average dwelling's Lden  loudest home  loudest block  which one  relative risk
      open        unsigned                    66.86         67.31          67.31       2,1        1.06477
      open          signed                    64.04         64.54          67.83       3,2        1.05023
    closed        unsigned                    67.09         67.53          68.56       3,2        1.06595
    closed          signed                    64.27         64.66          69.19       3,2        1.05138

Closing the street takes its 5795 vehicles a day with no limit, and 6912 with the homes'
streets signed, off it. The vehicle-km beside homes rise from 15153 to 15836 with no limit,
and from 14927 to 15702 with the homes' streets signed, while those past the offices fall from
1477 to 1057 and from 1699 to 1187, and those elsewhere stay within 5. The vehicle-km beside
homes driven between two gates rise from 11135 to 11418 and from 10941 to 11299. The average
dwelling's Lden rises from 66.86 to 67.09 dB with no limit and from 64.04 to 64.27 dB signed,
the loudest block with dwellings' from 67.31 to 67.53 and from 64.54 to 64.66 dB, and the
relative risk from 1.06477 to 1.06595 and from 1.05023 to 1.05138. The loudest block is 3,2,
at 68.56 dB with the street closed and no limit and 69.19 dB with it closed and the homes'
streets signed, against 67.83 dB with it open and signed. The day's vehicle trips rise from
42761 to 42785 with no limit.
