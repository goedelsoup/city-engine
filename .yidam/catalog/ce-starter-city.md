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
At 7780604 the city "drives on the right" and runs a four-phase plan: "the east–west left
arrows, east–west through, the north–south left arrows, north–south through, each followed by
amber and all red". Left turns "go only on their arrow, with oncoming traffic held, so no driver
judges a gap; right turns go with their street's through green and not on red". The cycle is
90 s, the left arrow 8 s, the east–west green 25 s, the amber 5 s and the all-red 1 s, leaving
25 s of north–south green. Each approach has 2 through lanes and a left-turn lane that "runs
the whole block". A vehicle enters every 12 s on each through lane, and each street direction
has a left and a right turning stream for every junction it crosses, one vehicle every 120 s
each.
At 9b0c004 the headway's comment says each through lane's vehicle comes "in the day's busiest
hour. In other hours vehicles come as much less often as the game's demand profile says fewer
trips start then", and [demand] gains starts_at = 7.0, "the hour of the day the game starts at,
from midnight". StarterCity::parse refuses a start outside 0 to 24. The entry lost its header
and its earlier readings at df82303 and has them back here.
At 2813fda turn_headway and the turning streams are gone. The headway's comment says "every
street meets the city's edge at a gate at either end. Seconds between vehicles entering on each
through lane of a gate, in the day's busiest hour", and "where they go once in is the game's
trip distribution, not the level's". headway stays 12.0 and starts_at 7.0.
The city's lane graph, re-read at 2813fda in city.rs, puts a left-turn lane on each link into a
junction, "entered from the inner through lane at the junction before, or from the city's edge",
by `g.connect(into[lanes - 1], pocket)` beside the through connection of the same lane.
At cea2699 the headway is gone. [demand] keeps starts_at 7.0 and adds twelve
[[demand.site]] entries, one behind each gate, "a land use, by its ITE code, and a size: in
dwellings, or floor_area or leasable_area in m²": 800 dwellings of LU 210 on each west street,
1,100 of LU 220 on each east, 1,500 of LU 221 on each south, and 200,000 m² of LU 130 on each
north. parse refuses a site with no size or two, a size not above 0, and a street its side does
not have.

At 4d28028 [signals] gains permissive_left = true, and its comment reads "Left turns go on their
arrow, with oncoming traffic held, and are permissive too: their green runs on through their
street's through green, and a driver turning then gives way to oncoming traffic."

At cdbd240 each [[demand.site]] gains a distance, "metres along the road from its gate to where
its trips start and end", and the comment adds "The houses lie 1.5 km out, the flats 1 km, and
the park 3 km.": 1500.0 on each west street, 1000.0 on each east and south, 3000.0 on each
north. The header is unchanged, so the distances are level content like the streets.

At 95a501bc the file gains five [[demand.block]] entries under a comment saying "Between the
city's junctions lie its blocks, two across and two up, and on them stand uses whose trips
start and end inside the city, at the kerbs of the four streets around them": flats, LU 221
with 240 dwellings, on blocks (1, 1) and (2, 2); offices, LU 710 with 15000.0 m² of floor area,
on (2, 1) and (1, 2); and a shopping centre, LU 820 with 2500.0 m² leasable, on (1, 2) beside
the offices. The header is unchanged, so the blocks' uses and sizes are level content.

At 64a23f70 the grid is four junctions across and four up, with four sites a side, "Each side's
sites are alike, one beyond each of its four streets": flats of 600 dwellings (LU 210) to the
west, 825 (LU 220) to the east and 1125 (LU 221) to the south, and an industrial park of
150000.0 m² (LU 130) to the north. The blocks' comment says they lie "three across and three up"
and that "Offices and a shopping centre stand on the middle block, more offices on the blocks
east and north of it, with flats beside those to the north, and flats on every other block":
offices of 20000.0 m² and a shopping centre of 2500.0 m² leasable on (2, 2), offices of 10000.0
m² on (3, 2) and on (2, 3) with 120 dwellings beside them, and 240 dwellings on each of the six
others. The header is unchanged, so the bigger grid is level content.

At 64f8f25d the comment on lane_width says that walkers read it and so does how far each way's
traffic is from the buildings; the values are unchanged.
