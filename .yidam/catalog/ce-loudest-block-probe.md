---
name: city-engine loudest block probe
description: An example that prints each starter city block's land uses, dwellings and four façade levels, with the traffic past its loudest side, with no limit, with the streets beside homes signed 30 km/h, and with the loudest block's loudest street signed as well.
type: report
location:
  - kind: file
    value: crates/game/examples/loudest-block-probe.rs
---

Run with `cargo run --release -p game --example loudest-block-probe`, read at commit b33f8af8,
the game at fd25a70b. A weekday stands for every day and the city is as founded. Land uses are
ITE codes. Its output:

    no limit
      block  land use  dwellings  south   east  north   west  loudest  its street's vehicles a day, kerb and back  signed
      1,1    221             240   66.82  66.02  66.10  66.54    66.82                   3018                  2738  no
      2,1    221             240   67.31  66.09  66.45  66.03    67.31                   3355                  3066  no
      3,1    221             240   66.93  66.85  66.19  66.10    66.93                   3001                  2696  no
      1,2    221             240   66.10  66.22  66.01  66.94    66.94                   3444                  3163  no
      2,2    710+820           0   66.59  66.42  66.53  66.36    66.59                   3056                  2727  no
      3,2    710               0   66.20  67.29  66.13  66.28    67.29                   3410                  3108  no
      1,3    221             240   65.99  65.69  66.40  66.33    66.40                   3218                  2925  no
      2,3    710+221         120   66.43  65.80  66.88  65.74    66.88                   3640                  3284  no
      3,3    221             240   66.19  66.76  66.46  65.80    66.76                   3125                  2798  no
      average dwelling's Lden 66.86 dB, relative risk 1.06477
    the 44 links beside homes signed 30 km/h
      block  land use  dwellings  south   east  north   west  loudest  its street's vehicles a day, kerb and back  signed
      1,1    221             240   64.12  63.06  63.35  63.44    64.12                   2990                  2779  30 km/h
      2,1    221             240   64.54  63.44  63.91  63.09    64.54                   3270                  3013  30 km/h
      3,1    221             240   63.99  64.39  63.56  63.43    64.39                   3111                  2879  30 km/h
      1,2    221             240   63.38  62.18  63.22  63.48    63.48                   3041                  2789  30 km/h
      2,2    710+820           0   64.11  67.35  63.75  62.46    67.35                   3654                  3258  no
      3,2    710               0   63.66  67.83  63.57  67.23    67.83                   3793                  3456  no
      1,3    221             240   63.19  62.70  63.53  63.34    63.53                   3179                  2952  30 km/h
      2,3    710+221         120   63.55  63.08  63.91  62.73    63.91                   3610                  3307  30 km/h
      3,3    221             240   63.53  64.29  63.50  63.08    64.29                   3251                  2983  30 km/h
      average dwelling's Lden 64.04 dB, relative risk 1.05023
    those and the loudest block's loudest street, links [LinkId(77), LinkId(72)], signed 30 km/h
      block  land use  dwellings  south   east  north   west  loudest  its street's vehicles a day, kerb and back  signed
      1,1    221             240   64.15  63.11  63.36  63.50    64.15                   3012                  2801  30 km/h
      2,1    221             240   64.59  63.76  63.87  63.16    64.59                   3343                  3075  30 km/h
      3,1    221             240   64.04  64.03  63.62  63.73    64.04                   2893                  2679  30 km/h
      1,2    221             240   63.34  62.32  63.21  63.58    63.58                   3107                  2905  30 km/h
      2,2    710+820           0   64.01  68.54  63.72  62.57    68.54                   4645                  4217  no
      3,2    710               0   63.59  63.39  63.46  68.40    68.40                   4217                  4645  no
      1,3    221             240   63.20  62.78  63.52  63.39    63.52                   3165                  2953  30 km/h
      2,3    710+221         120   63.57  63.31  63.93  62.81    63.93                   3641                  3350  30 km/h
      3,3    221             240   63.58  63.99  63.50  63.34    63.99                   3022                  2743  30 km/h
      average dwelling's Lden 63.97 dB, relative risk 1.04986

The two blocks with no dwellings, 2,2 of land uses 710 and 820 and 3,2 of land use 710, are the
loudest once the streets beside homes are signed: 3,2's east side rises from 67.29 to 67.83 dB
as the vehicles a day on its kerb rise from 3410 to 3793, and 2,2's east side from 66.42 to
67.35 dB. The loudest block with dwellings, 2,1, falls from 67.31 to 64.54 dB. Signing 3,2's
east street both ways, links 77 and 72, as well moves its traffic onto the street between 2,2
and 3,2, whose kerb past 2,2 rises from 3654 to 4645 vehicles a day, and 2,2's east side rises
to 68.54 dB and 3,2's west side to 68.40 dB. The average dwelling's Lden falls only from 64.04
to 63.97 dB, the relative risk from 1.05023 to 1.04986, and the loudest block with dwellings
rises from 64.54 to 64.59 dB.
