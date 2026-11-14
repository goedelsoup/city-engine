---
name: city-engine free street probe
description: An example that builds a street by points through a home block's middle beside the lattice's cut, one 48 m from the block's side, an east–west street making a T off the lattice, and three streets refused, and gives the block's parts, the traffic on the new streets and beside homes and the level at the block, beside the city as founded.
type: report
location:
  - kind: file
    value: crates/game/examples/free-street-probe.rs
---

Run with `cargo run --release -p game --example free-street-probe`, read at commit 62a0ee37, the
game at 7a5bf239, and again at 262d0c36, the game at dca6c918, when the third refusal
changed as noted below. Each street is built by Game::build_street, or the lattice's by Game::build,
with no works time and opened at once; the vehicles a day are the equilibrium's for a weekday,
the level is Game::block_lden's at the block's most exposed façade, and a part's label is
Part's, the lattice's names or the part's centre in mm. Its output:

    least junction spacing 40 m (a gameplay default)
    lattice cut through the block's middle: links 80 -> 86, trip ends 25 -> 26, junctions built [[380.0, 200.0], [380.0, 320.0]]
      West 221: 98.8235 dwellings
      East 221: 98.8235 dwellings
      vehicles a day on the new streets (2 links) 1031.79; vehicle-km a day beside homes 14908.40 -> 14837.86; Lden at the block's most exposed facade 67.23 -> 65.40 dB
    by points through the middle: 120 m, 480 lane-metres, costs 639042.25 as the lattice's 639042.25
    by points through the block's middle: links 80 -> 86, trip ends 25 -> 26, junctions built [[380.0, 200.0], [380.0, 320.0]]
      West 221: 98.8235 dwellings
      East 221: 98.8235 dwellings
      vehicles a day on the new streets (2 links) 1031.79; vehicle-km a day beside homes 14908.40 -> 14837.86; Lden at the block's most exposed facade 67.23 -> 65.40 dB
      the links' vehicles a day match the lattice cut's within 1e-6 relative: true
    by points at x = 392, 48 m from the block's east side: links 80 -> 86, trip ends 25 -> 26, junctions built [[392.0, 200.0], [392.0, 320.0]]
      At([356000, 260000]) 221: 127.0588 dwellings
      At([416000, 260000]) 221: 70.5882 dwellings
      vehicles a day on the new streets (2 links) 1031.27; vehicle-km a day beside homes 14908.40 -> 14837.56; Lden at the block's most exposed facade 67.23 -> 65.32 dB
    and an east-west street at y = 260 from the founded street to it: links 80 -> 92, trip ends 25 -> 27, junctions built [[320.0, 260.0], [392.0, 200.0], [392.0, 260.0], [392.0, 320.0]]
      At([356000, 230000]) 221: 52.3183 dwellings
      At([356000, 290000]) 221: 52.3183 dwellings
      At([416000, 260000]) 221: 70.5882 dwellings
      vehicles a day on the new streets (6 links) 620.42; vehicle-km a day beside homes 14908.40 -> 14681.08; Lden at the block's most exposed facade 67.23 -> 66.40 dB
    a street 20 m from a founded street: the street would make junctions 20 m apart, nearer than the least 40 m between them
    a street stopping short of the next street: the street would end at [362.0, 240.0] with nothing to meet
    a street with a bend across the T's street: the street would make junctions 22 m apart, nearer than the least 40 m between them
    both demolished, the strips not rebuilt: links 80 -> 80, trip ends 25 -> 25, junctions built []
      Whole 221: 175.2249 dwellings
      vehicles a day on the new streets (0 links) 0.00; vehicle-km a day beside homes 14908.40 -> 14859.61; Lden at the block's most exposed facade 67.23 -> 67.17 dB

The street by points through the middle lays the same links, trip ends and parts as the lattice's
two segments, and every link's vehicles a day match within 1e-6 relative. The parts of the block cut
48 m from its east side sum to 197.65 dwellings, as the lattice's halves do, and shared by the area
each keeps; the T makes four junctions, one of them on the founded street's lattice point, and six
new links. Demolished, the block is whole at the sum of its parts, the two strips not rebuilt, so
its trips and the level beside it do not return to the founding's.

At 62a0ee37 the third refusal read "a street with a bend: the street from [320.0, 200.0] to
[370.0, 250.0] runs neither across nor up", since a street then ran across or up only. From
262d0c36 a street with a bend is legal geometry, each bend a two-leg junction, and the same bent
street, from the founded junction at [320, 200] through [370, 250] and up to the founded street
at y = 320, is refused instead for crossing the T's street at y = 260 22 m from its end on the
street at x = 392, inside the least spacing. Every other line is unchanged.

At 1b6f49f3 the second refusal is a street from the founded junction at [500, 200] up to
[500, 300], 20 m short of the street at y = 320: "the street would end at [500.0, 300.0], too
near the streets round its block for its turning head". The street it replaced, 40 m up from
[362, 200], ended loose at 62a0ee37 and from 1751068f may end within a block; its mouth lay
30 m from the junction at [392, 200], so the junction spacing refused it instead and the case
showed nothing of a street's end. Every other line is unchanged.
