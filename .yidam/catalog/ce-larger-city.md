---
name: city-engine larger city
description: A second map as level content, a grid of 8 by 8 junctions with 49 blocks and one site beyond each side, laid out so that most of its trips run from block to block.
type: document
location:
  - kind: file
    value: larger-city.toml
---

Read at commit cafc1edd. Its header says it is "level content" whose values "lay out a map; they
are not model values and not corpus claims", laid out "so that most of its trips start and end
inside it, on its blocks, rather than at a gate". Its streets and signals are the starter city's:
8 junctions across and 8 up, 120 m blocks, 200 m from the edge to the first junction, 2 lanes each
way, and the same fixed-time plan. One site lies beyond the 4th street on each side, houses of 600
dwellings 1500 m to the west, flats of 825 dwellings 1000 m to the east and of 1125 dwellings 1000
m to the south, and an industrial park of 150000 m² 3000 m to the north; its other 28 gates have no
site. Of its 49 blocks the middle one holds 30000 m² of offices and a shopping centre of 5000 m²,
the 8 round it 10000 m² of offices and 120 mid-rise dwellings each, the 16 round those 240
mid-rise dwellings each, and the 24 of the outer ring 120 low-rise dwellings each. The game loads
it by Game::load_map.
