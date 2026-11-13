---
name: city-engine cut block probe
description: An example that builds a street across a home block, the office block and the mixed block of the starter city in turn, and gives each block's halves, the traffic on the new street and beside homes, the level at the block and its prices, beside the city as founded.
type: report
location:
  - kind: file
    value: crates/game/examples/cut-block-probe.rs
---

Run with `cargo run --release -p game --example cut-block-probe`, read at commit 9c7bab56, the
game at 5cc59f9e. Each street is the two segments of the lattice through the block's middle,
built by Game::build with no works time and opened at once; the vehicles a day are the
equilibrium's for a weekday, the level is Game::block_lden's at the block's most exposed façade,
and the prices are DevelopmentDefaults::values' with the city holding its workers. Its output:

    the road takes 0.1765 of a block it cuts
    home block (1, 1) cut north-south: links 80 -> 86, trip ends 25 -> 26, cut Some([West, East])
      West 221: 98.8 dwellings
      East 221: 98.8 dwellings
      vehicles a day on the new street 1022; vehicle-km a day beside homes 15153 -> 15210
      Lden at the block's most exposed facade 66.82 -> 66.48 dB, over 4 -> 8 sides
      price of a dwelling's floor 0.9547 -> 1.0512, of a m² of commercial floor none -> none, land rent 0.6731 -> 0.6103
    office block (2, 2) cut north-south: links 80 -> 86, trip ends 25 -> 26, cut Some([West, East])
      West 710: 8235.3 m² floor
      East 710: 8235.3 m² floor
      West 820: 1029.4 m² leasable
      East 820: 1029.4 m² leasable
      vehicles a day on the new street 1040; vehicle-km a day beside homes 15153 -> 14817
      Lden at the block's most exposed facade 66.59 -> 65.43 dB, over 4 -> 8 sides
      price of a dwelling's floor none -> none, of a m² of commercial floor 0.8441 -> 0.9378, land rent 2.1075 -> 1.9283
    mixed block (2, 3) cut east-west: links 80 -> 86, trip ends 25 -> 26, cut Some([South, North])
      South 710: 4117.6 m² floor
      North 710: 4117.6 m² floor
      South 221: 49.4 dwellings
      North 221: 49.4 dwellings
      vehicles a day on the new street 833; vehicle-km a day beside homes 15153 -> 15002
      Lden at the block's most exposed facade 66.88 -> 66.42 dB, over 4 -> 8 sides
      price of a dwelling's floor 1.2346 -> 1.3373, of a m² of commercial floor 1.0788 -> 1.1788, land rent 1.6324 -> 1.4655

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    the road takes 0.1765 of a block it cuts
    home block (1, 1) cut north-south: links 80 -> 86, trip ends 25 -> 26, cut Some([West, East])
      West 221: 98.8 dwellings
      East 221: 98.8 dwellings
      vehicles a day on the new street 1015; vehicle-km a day beside homes 15110 -> 15167
      Lden at the block's most exposed facade 66.82 -> 66.48 dB, over 4 -> 8 sides
      price of a dwelling's floor 0.9474 -> 1.0566, of a m² of commercial floor none -> none, land rent 0.6701 -> 0.6155
    office block (2, 2) cut north-south: links 80 -> 86, trip ends 25 -> 26, cut Some([West, East])
      West 710: 8235.3 m² floor
      East 710: 8235.3 m² floor
      West 820: 1029.4 m² leasable
      East 820: 1029.4 m² leasable
      vehicles a day on the new street 1030; vehicle-km a day beside homes 15110 -> 14781
      Lden at the block's most exposed facade 66.60 -> 65.38 dB, over 4 -> 8 sides
      price of a dwelling's floor none -> none, of a m² of commercial floor 0.8049 -> 0.9038, land rent 2.0344 -> 1.8812
    mixed block (2, 3) cut east-west: links 80 -> 86, trip ends 25 -> 26, cut Some([South, North])
      South 710: 4117.6 m² floor
      North 710: 4117.6 m² floor
      South 221: 49.4 dwellings
      North 221: 49.4 dwellings
      vehicles a day on the new street 824; vehicle-km a day beside homes 15110 -> 14960
      Lden at the block's most exposed facade 66.85 -> 66.42 dB, over 4 -> 8 sides
      price of a dwelling's floor 1.2757 -> 1.3919, of a m² of commercial floor 1.0984 -> 1.2119, land rent 1.6849 -> 1.5264

The figures that move are those the quantitative city's prices or the development they drive
reach.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    the road takes 0.1765 of a block it cuts
    home block (1, 1) cut north-south: links 80 -> 86, trip ends 25 -> 26, cut Some([West, East])
      West 221: 98.8 dwellings
      East 221: 98.8 dwellings
      vehicles a day on the new street 1005; vehicle-km a day beside homes 14913 -> 14972
      Lden at the block's most exposed facade 66.76 -> 66.43 dB, over 4 -> 8 sides
      price of a dwelling's floor 0.9489 -> 1.0583, of a m² of commercial floor none -> none, land rent 0.6707 -> 0.6160
    office block (2, 2) cut north-south: links 80 -> 86, trip ends 25 -> 26, cut Some([West, East])
      West 710: 8235.3 m² floor
      East 710: 8235.3 m² floor
      West 820: 1029.4 m² leasable
      East 820: 1029.4 m² leasable
      vehicles a day on the new street 1004; vehicle-km a day beside homes 14913 -> 14594
      Lden at the block's most exposed facade 66.54 -> 65.32 dB, over 4 -> 8 sides
      price of a dwelling's floor none -> none, of a m² of commercial floor 0.8057 -> 0.9047, land rent 2.0357 -> 1.8825
    mixed block (2, 3) cut east-west: links 80 -> 86, trip ends 25 -> 26, cut Some([South, North])
      South 710: 4117.6 m² floor
      North 710: 4117.6 m² floor
      South 221: 49.4 dwellings
      North 221: 49.4 dwellings
      vehicles a day on the new street 807; vehicle-km a day beside homes 14913 -> 14769
      Lden at the block's most exposed facade 66.79 -> 66.37 dB, over 4 -> 8 sides
      price of a dwelling's floor 1.2673 -> 1.3835, of a m² of commercial floor 1.0966 -> 1.2101, land rent 1.6794 -> 1.5218

The figures that move are those the development round's pace, the regional growth or the
own-block time reach.

Run at 4ca6ced0 against main 52620e39, the new street carried 979 vehicles a day where it had
carried 1013 through the home block, 997 where 1014 with the development round, and 820 where 827
through the office block; vehicle-km beside homes, Lden and prices moved in their last place. The
plan is unchanged; the walkway now covers the built street, whose two signalled T's gain three
crossings each, and their walker flows enter the macro tier's pedestrian turn adjustment.
