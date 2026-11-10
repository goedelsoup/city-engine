---
name: city-engine resurfacing probe
description: An example that runs FHWA HERS's pavement improvement rule yearly on each street of the starter city, each designed for its own weekday traffic, and prints when the streets are resurfaced or reconstructed.
type: report
location:
  - kind: file
    value: crates/game/examples/resurfacing-probe.rs
---

Run with `cargo run --release -p game --example resurfacing-probe`, read at commit c3c37e8. It
designs each link's pavement for its weekday ESALs as the game does (Game::pavements), then runs
Game::improvements over 60 years: HERS's rule at the urban collector's levels, checked yearly,
every year carrying 365 of the link's weekday ESALs, an improvement restoring serviceability
only. The class and the period are gameplay defaults; the levels and gains are
civic-infrastructure's. Nothing is fitted. It printed:

    wayback-20260116150128-https-rosap-ntl-bts-gov-view-dot: resurface below 2.4, reconstruct below 1.5, checked every 1 yr, over 60 yr
    48 of 48 links resurfaced; first at Some(20.0) to Some(21.0) yr
    improvements a link: 2 to 2; reconstructions 0
    year: links improved  20:23  21:25  40:2  41:21  42:19  43:6

The run took under 3 s.

At f609ea7 the probe reports each class. Its output:

    urban_minor_arterial (resurface below 2.6, reconstruct below 2): 16 links, first resurfaced at Some(18.0) to Some(18.0) yr
    urban_collector (resurface below 2.4, reconstruct below 1.5): 32 links, first resurfaced at Some(20.0) to Some(21.0) yr
    48 of 48 links resurfaced; first at Some(18.0) to Some(21.0) yr
    improvements a link: 2 to 3; reconstructions 0
    year: links improved  18:16  20:23  21:9  37:14  38:2  40:2  41:21  42:9  56:14  58:2

Re-run at a0b80ff1, the game at 0e42e235, its heavy trips followed on the assignment's own routes
rather than each put whole on its cheapest route. Its output:

    wayback-20260116150128-https-rosap-ntl-bts-gov-view-dot: checked every 1 yr, over 60 yr
    urban_minor_arterial (resurface below 2.6, reconstruct below 2): 27 links, first resurfaced at Some(18.0) to Some(18.0) yr
    urban_collector (resurface below 2.4, reconstruct below 1.5): 53 links, first resurfaced at Some(20.0) to Some(21.0) yr
    80 of 80 links resurfaced; first at Some(18.0) to Some(21.0) yr
    improvements a link: 2 to 3; reconstructions 0
    year: links improved  18:27  20:48  21:5  37:14  38:13  40:2  41:46  42:5  56:14  58:13

The first resurfacings run as before, 18 to 21 years; only how many links fall in each later year
moves.

Read again at 6864e01c, with pavements designed for 15 years. The 27 minor arterials are first
resurfaced in year 14 and the 53 collectors in year 15, against 18 and 20 to 21 at 20 years;
each link is improved 3 to 4 times in 60 years, against 2 to 3, and none is reconstructed.
