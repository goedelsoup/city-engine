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
