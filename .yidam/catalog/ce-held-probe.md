---
name: city-engine held probe
description: An example that runs the starter city with its walkers beside the same city without them, and splits the time micro's vehicles are held for walkers, and stand, by movement, by what they stand for and by lane.
type: report
location:
  - kind: file
    value: crates/game/examples/held-probe.rs
---

Run with `cargo run --release -p game --example held-probe`, read at commit 7ab8fb0. It runs
"Which of the starter city's micro vehicles its walkers hold, over its first `minutes` of game
time (default 60)". A vehicle is held "while micro finds it stopping at its lane's end for a
crossing in use, with no leader before it and its line, if any, green; it is queued behind a
held vehicle while it stands on the same lane further back." Movement is "right, left or
through by the turn from its lane's link to the next lane's on its route, or leaving where its
route ends there. A vehicle stands below 0.1 m/s." Standing is split "by what it stands for:
walkers, held or queued behind a held vehicle; a line that is not green, at it or queued on its
lane; or neither, which is a queue moving off, a turn giving way, or a queue backed up from the
next link." "A probe; output is evidence about the engine, never about cities."

Over 60 minutes it printed, in vehicle-seconds as right / through / left / leaving = total:

- "held for walkers: 14688 / 425 / 1189 / 0 = 16302", micro's log 16302; "of it standing:
  12830 / 224 / 413 / 0 = 13468"; "of it in the link's first lane: 14688 / 158 / 0 / 0 = 14847".
- "standing behind a held vehicle, by its own movement: 27756 / 16929 / 387 / 0 = 45072"; "by
  the held vehicle's movement: 43622 / 1063 / 387 / 0 = 45072".
- With walkers, standing "for walkers: 40586 / 17153 / 800 / 0 = 58539", 57485 of it in the
  link's first lane; "for a line not green: 128675 / 107448 / 45747 / 0 = 281869", "of it in the
  link's first lane: 126706 / 74482 / 0 / 0 = 201188"; "for neither: 9097 / 7455 / 6146 / 0 =
  22698", 16188 in the first lane.
- With none, standing "for a line not green: 50963 / 60274 / 25566 / 0 = 136803", "of it in the
  link's first lane: 50639 / 27069 / 27 / 0 = 77735"; "for neither: 1070 / 1067 / 824 / 0 =
  2961", 1801 in the first lane.
