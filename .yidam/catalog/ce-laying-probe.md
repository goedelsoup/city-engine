---
name: city-engine laying probe
description: An example that builds the ring round the starter city's grid with the city laid again on the frame and off it, and gives how long the call and the frames until it is taken on take, the worst frame across the works opening, and how far the ring opened so differs from the ring laid open at once.
type: report
location:
  - kind: file
    value: crates/game/examples/laying-probe.rs
---

Run with `cargo run --release -p game --example laying-probe`, read at commit f399dc3e, the game
at 16bcc79f, on the machine it was written on; the milliseconds are that machine's and that
run's. The ring is every segment StarterCity::buildable gives, built by Game::build with works
lasting LAY_LEAD and 60 game seconds more, at the lens's top speed, with a frame every sixtieth
of a second. Laid on the frame the call lays the city before it returns; laid off it
(Game::set_laying_off_frame) the call returns at once and a later frame takes the city on. The
works opening is laid LAY_LEAD game seconds ahead, off the frame, either way. Its output:

    build laid on the frame: the call 859 ms; worst frame till taken on none, over 0 frames
      works opening 660 game s on: worst frame across it 13 ms, at 660 game s
    build laid off the frame: the call 0 ms; worst frame till taken on 7 ms, over 37 frames
      works opening 660 game s on: worst frame across it 13 ms, at 600 game s
      152 links; vehicles a day differ from the ring laid open at once by at most 0.000
