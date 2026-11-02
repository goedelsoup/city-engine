---
name: city-engine turn-account probe
description: An example that accounts each tier's vehicles on links into a signal by the turn they plan over the link's end, coming on, sent and held at the end, with micro's vehicles sent by the turn planned against the turn taken.
type: report
location:
  - kind: file
    value: crates/game/examples/turn-account-probe.rs
---

Run with `cargo run --release -p game --example turn-account-probe -- [minutes]`, read at
commit 7c592fe. "On each link from a gate to a signal or between signals, micro's vehicles are
counted as they come on to it, by the way their next leg turns over its end, and as they leave
it by that turn ... Meso's vehicles coming on to a link between signals are the vehicles its
movements into the link have sent, and on to a link from a gate those it has sent and holds at
the end; they are split by the link's turning shares."

Over 60 minutes at the busiest hour, micro / meso:

| link, planned turn | come on (share) | sent | held at the end |
|---|---|---|---|
| gate, left | 1311 (0.341) / 1337.3 (0.347) | 1292 / 1322.6 | 19 / 14.7 |
| gate, straight on | 1489 (0.387) / 1462.6 (0.380) | 1467 / 1443.7 | 22 / 18.9 |
| gate, right | 1049 (0.273) / 1050.1 (0.273) | 1025 / 1031.4 | 24 / 18.7 |
| between, left | 2351 (0.301) / 2442.8 (0.307) | 2314 / 2420.7 | 37 / 22.1 |
| between, straight on | 2855 (0.365) / 2779.4 (0.350) | 2818 / 2750.7 | 37 / 28.7 |
| between, right | 2607 (0.334) / 2729.1 (0.343) | 2536 / 2678.6 | 71 / 50.5 |

All told, 3849 / 3850.0 came on to links from a gate and 7813 / 7951.4 to links between
signals; no micro vehicle followed no path. Micro's vehicles sent by the turn planned and taken:
from a gate, 9 planned right went straight on, all others as planned; between signals, 45
planned left and 81 planned right went straight on, so that by the turn taken micro sent 2269
left, 2944 straight on and 2455 right.

Its output is evidence about the engine, never about cities.
