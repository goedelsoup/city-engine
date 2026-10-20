---
name: city-engine starter city
description: The player's starting city, as level content — a grid of signalized two-way streets.
type: document
location:
  - kind: file
    value: starter-city.toml
---

Read at commit c3b13c3. Its header says its values "lay out a map. They are not model values
and not corpus claims, and nothing here stands in for a gap in a corpus". It sets a grid of 3
by 3 junctions, 120 m blocks, 200 m from the edge to the first junction, and 2 lanes each way;
a 60 s fixed-time plan at every junction, with 26 s of east–west green and a 4 s all-red; and
a vehicle every 6 s on each lane entering at the edge. Its comment gives the all-red's reason:
with no amber, drivers too near the line to stop "cross up to about delta + v0/(2a) =
1.0 + 16.5/6.14, or 3.7 s, after it ends, so the all-red is 4 s". It was 3 s before that
commit.
