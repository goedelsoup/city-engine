---
name: city-engine rolling noise probe
description: An example that runs the starter city with no front end and prints a light vehicle's A-weighted rolling sound power at four speeds, the spread of the links' sound power a metre, and each block's kerbs' sound power.
type: report
location:
  - kind: file
    value: crates/game/examples/rolling-noise-probe.rs
---

Run with `cargo run --release -p game --example rolling-noise-probe -- [speed minutes]`, read
at commit c07c5632. It reads CNOSSOS-EU rolling noise's category 1 coefficients from sets
eu-2021 and eu-2015 of urban-environment-health's pack, at the coefficients' reference
conditions, A-weighted at the source. It runs the game at speed 60, so everything drives on
meso, from 07:00, and reads game::Game::link_noise and game::Game::block_noise at the end,
every vehicle passing at the micro set's v0, 72.0 km/h. Nothing is propagated, propulsion
noise is not held, and nothing is fitted. Over 60 game minutes it printed:

    CNOSSOS-EU rolling noise, category 1, sets eu-2021 and eu-2015, A-weighted at the source:
      a vehicle at  30.0 km/h: 90.2 dB re 1 pW
      a vehicle at  50.0 km/h: 97.6 dB re 1 pW
      a vehicle at  70.0 km/h: 102.6 dB re 1 pW
      a vehicle at  72.0 km/h: 103.0 dB re 1 pW
    60 game minutes from 07:00 at speed 60, every vehicle at v0 72.0 km/h: 80 links driven, a metre 76.5 to 78.9 dB, median 77.6
      block    land uses     dB re 1 pW along its kerbs
      (1, 1)  221              104.8
      (2, 1)  221              104.8
      (3, 1)  221              104.7
      (1, 2)  221              104.6
      (2, 2)  710 820          104.6
      (3, 2)  710              104.6
      (1, 3)  221              104.5
      (2, 3)  710 221          104.5
      (3, 3)  221              104.4

and over 720 game minutes, from 07:00 to 19:00, links 76.2 to 78.7 dB a metre with median
77.3, and blocks (1, 1) 104.2, (2, 1) 104.1, (3, 1) 104.0, (1, 2) 104.4, (2, 2) 104.4,
(3, 2) 104.2, (1, 3) 104.5, (2, 3) 104.6 and (3, 3) 104.4.

A vehicle at 70 km/h emits 102.6 dB, A_R summed with its weighting, and 12.4 dB less at
30 km/h. Every link driven lies within 2.4 dB of every other in the first hour, and every
block within 0.4 dB of every other, the southern blocks most at first and the northern most over the day,
as their PM2.5 runs. With one speed for every vehicle, a link's level follows its flow alone.
