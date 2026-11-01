---
name: city-engine turn release probe
description: An example that runs the starter city with its walkers beside the same city without them, splits each micro right turn's green into the spells it is open, by how each opened, and gives the turns made a second by seconds since opening against what meso lets through.
type: report
location:
  - kind: file
    value: crates/game/examples/turn-release-probe.rs
---

Run with `cargo run --release -p game --example turn-release-probe`, read at commit 97153e2. It
runs "How micro's right turns go when their way opens, in the starter city over its first
`minutes` of game time (default 60)". A right turn "is open while its line is green and neither
crossing it drives over is in use", and each spell it is open "is counted by how it opened, at
the green's start or as walkers cleared with the line already green, and whether a
right-turner bound for it then stood within 10 m of its lane's end." Against micro it sets
"what meso lets through a lane over the same second: its curve's capacity, less the game's head
lag after a green's start and none after walkers clear, as meso charges them."

At 97153e2, on the game's defaults over 60 minutes, 36 right turns, meso's capacity 0.5356
vehicles a second a lane. Right turns a second open, by whole seconds since the spell opened on
a standing right-turner, the first six: with walkers, at the green's start 0.000 1.001 0.000
0.321 0.187 0.237; as walkers cleared 0.000 1.002 0.000 0.326 0.332 0.323; with none, at the
green's start 0.000 1.003 0.000 0.288 0.248 0.214. Meso as it charges, at the green's start
0.395 0.395 0.395 0.461 0.466 0.485, and 0.536 each second as walkers cleared. With walkers,
spells opening at the green's start with no right-turner standing 566, open 3125 s; on a
standing right-turner 860, open 2851 s, a mean 3.32 s; as walkers cleared with none standing 329,
open 2894 s; on a standing right-turner 852, open 7568 s, a mean 8.88 s; right turns made while
open 2450 and while not 328. With none, spells at the green's start 646 with none standing and
794 on a standing right-turner, each 25.00 s; right turns made while open 2802 and while not
68. Its output is evidence about the engine, never about cities.
