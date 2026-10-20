---
name: city-engine starter city
description: The player's starting city, as level content — a grid of signalized two-way streets.
type: document
location:
  - kind: file
    value: starter-city.toml
---

Read at commit 86ba7d0. Its header says its values "lay out a map. They are not model values
and not corpus claims, and nothing here stands in for a gap in a corpus". It sets a grid of 3
by 3 junctions, 120 m blocks, 200 m from the edge to the first junction, and 2 lanes each way;
a 60 s fixed-time plan at every junction, with 24 s of east–west green, a 5 s amber and a 1 s
all-red; and a vehicle every 6 s on each lane entering at the edge. Its comment gives the
amber's reason: the shortest amber "that leaves no such driver on the junction at red is
Gazis, Herman and Maradudin's delta + v/(2a) + L/v", which on the game's defaults at v0 is
"1.0 + 19.99/6.14 + 5/19.99, or 4.5 s, so the amber is 5 s".
At c3b13c3 the file had no amber, 26 s of east–west green and a 4 s all-red, sized to drivers
crossing "up to about delta + v0/(2a) = 1.0 + 16.5/6.14, or 3.7 s" after the green; that used
a v0 of 16.5 m/s where the game's IDM set has 19.99 (the pack's lankershim-2005-pooled-fit).
