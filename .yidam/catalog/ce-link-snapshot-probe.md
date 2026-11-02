---
name: city-engine link-snapshot probe
description: An example that prints a link's vehicles second by second over a window of game time, by lane, with each lane's line, the crossings in use, the lanes each lane leads on to, and the vehicles at the start of each link it leads on to.
type: report
location:
  - kind: file
    value: crates/game/examples/link-snapshot-probe.rs
---

Run with `cargo run --release -p game --example link-snapshot-probe -- [from] [until] [link]`,
read at commit db20f26. "For each second it prints, on the link (default 4), each lane's line, green,
amber or red, and whether the crossings over the link's end and over the start of each link a lane
leads on to are in use; then each vehicle on each lane, kerb lane first, from the line back, by its
id's last three digits, metres from the lane's end, speed and the way it turns next, with the lanes
it leads on to as link and lane, kerb lane 0; and the vehicles within 30 m of the start of each
link the link's lanes lead on to, by lane." The window's default, 2200 to 2300 s, holds the
right-turn green on link 4 that the [green-run probe](ce-green-run-probe.md) found micro sent none
on.

At db20f26, on the game's defaults with walkers, from 2200 to 2300 s on links 4, 41 and 42 (`-- 2200
2300 4`, `41`, `42`):

- Link 4's kerb lane leads on to the kerb lane of link 5, straight on, and of link 41, right;
  link 41's to the kerb lanes of 42, straight on, and 11, right; link 42's to those of 43,
  straight on, and 19, right.
- Link 4's lines were green from 2264 to 2288 s and amber to 2293 s. No crossing over link 4's end
  or the start of link 41 was in use; the one over the start of link 47 was from 2265 to 2275 s.
  Through the green, the kerb lane's first vehicle, 355, a right-turner, stood 2 m from the line
  from 2272 s on, with right-turners 367 and 379 and straight-on 395 behind it; the straight-on
  vehicle ahead of it, 343, went on to link 5 at 2266 s. Vehicles 256, 268, 298 and, from 2252 s,
  389 stood in link 41's kerb lane 6 to 30 m from its start through the window.
- Link 41's lines were green from 2219 to 2244 s. Its kerb lane held 14 or 15 vehicles standing
  from 3 to 114 m from its end through the window, its first, 979, bound straight on, not moving;
  its other two lanes held at most one vehicle. Link 42's kerb lane held four vehicles standing
  in its first 30 m at 2200 s.
- Link 42's lines were green from 2219 to 2244 s; the crossing over the start of link 19 was in
  use from 2220 to 2239 s. Its kerb lane held 15 vehicles at 2200 s, all right-turners, its last
  115 m from its end; three left by 2260 s, and it held 12 to 14 after.

Its output is evidence about the engine, never about cities.
