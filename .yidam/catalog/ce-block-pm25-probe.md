---
name: city-engine block PM2.5 probe
description: An example that runs the starter city with no front end and prints the non-exhaust PM2.5 emitted on each block's kerbs an hour, all told and per dwelling, beside the block's land uses, dwellings and floor for work.
type: report
location:
  - kind: file
    value: crates/game/examples/block-pm25-probe.rs
---

Run with `cargo run --release -p game --example block-pm25-probe -- [speed minutes]`, read at
commit 5b7b56d6. It runs the game at speed 60, above the lens's top speed, so everything drives
on meso, from the level's start at 07:00, and reads game::Game::block_pm25 at the end, the
emission on each block's four kerbs at the gameplay default set tier-2. It is emission beside a
block, not a concentration, and no dose or health effect. Nothing is fitted. Over 60 game
minutes it printed:

    non-exhaust PM2.5 at set tier-2 (gameplay default), 60 game minutes from 07:00 at speed 60: the city 44.7 g an hour, 17.1 g of it on the blocks' kerbs
      block    land uses    dwellings  floor for work m²  g an hour  mg an hour a dwelling
      (1, 1)  221                240                  0       1.98      8.24
      (2, 1)  221                240                  0       2.00      8.35
      (3, 1)  221                240                  0       1.95      8.14
      (1, 2)  221                240                  0       1.90      7.90
      (2, 2)  710 820              0              22500       1.89         –
      (3, 2)  710                  0              10000       1.89         –
      (1, 3)  221                240                  0       1.84      7.66
      (2, 3)  710 221            120              10000       1.85     15.45
      (3, 3)  221                240                  0       1.82      7.60

and over 720 game minutes, from 07:00 to 19:00:

    non-exhaust PM2.5 at set tier-2 (gameplay default), 720 game minutes from 07:00 at speed 60: the city 42.0 g an hour, 16.1 g of it on the blocks' kerbs
      (1, 1)  221                240                  0       1.73      7.23
      (2, 1)  221                240                  0       1.71      7.13
      (3, 1)  221                240                  0       1.67      6.95
      (1, 2)  221                240                  0       1.82      7.58
      (2, 2)  710 820              0              22500       1.83         –
      (3, 2)  710                  0              10000       1.75         –
      (1, 3)  221                240                  0       1.88      7.81
      (2, 3)  710 221            120              10000       1.90     15.87
      (3, 3)  221                240                  0       1.82      7.59

The blocks' kerbs take 17.1 of the city's 44.7 g an hour in the first hour and 16.1 of 42.0
over twelve; the rest is on the links at the city's edge and the outer side of its edge
streets. Every block's kerbs carry between 1.82 and 2.00 g an hour in the first hour and
between 1.67 and 1.90 over twelve, the southern homes most at first and the northern blocks
most over the day. Per dwelling the mixed block (2, 3), with 120 dwellings, takes about twice
any other block's, 15.45 and 15.87 mg an hour, as its frontage is a block's like the rest.
