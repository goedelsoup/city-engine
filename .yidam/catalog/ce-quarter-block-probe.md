---
name: city-engine quarter block probe
description: An example that builds a cross of streets through a home block and the mixed block of the starter city in turn, and gives each block's quarters, the traffic on the new streets and beside homes, the level at the block, its prices and what a round of development grows, beside the city as founded.
type: report
location:
  - kind: file
    value: crates/game/examples/quarter-block-probe.rs
---

Run with `cargo run --release -p game --example quarter-block-probe`, read at commit 763af086,
the game at fbd8d577. Each cross is the four segments of the lattice from the block's sides to
its middle, built by Game::build with no works time and opened at once; the vehicles a day are
the equilibrium's for a weekday, the level is Game::block_lden's at the block's most exposed
façade, the prices are DevelopmentDefaults::values' with the city holding its workers, and the
round is one call of DevelopmentDefaults::develop. Its output:

    one street across a block leaves 0.8235 of it, a cross 0.6782
    home block (1, 1) cut both ways: links 80 -> 96, trip ends 25 -> 28, cut Some([SouthWest, SouthEast, NorthWest, NorthEast])
      SouthWest 221: 40.7 dwellings
      SouthEast 221: 40.7 dwellings
      NorthWest 221: 40.7 dwellings
      NorthEast 221: 40.7 dwellings
      vehicles a day on the new streets 1060; vehicle-km a day beside homes 15153 -> 14924
      Lden at the block's most exposed facade 66.82 -> 65.96 dB, over 4 -> 16 sides
      price of a dwelling's floor 0.9547 -> 1.1494, of a m² of commercial floor none -> none, land rent 0.6731 -> 0.5496
      a round of development grows (2, 3 L) -> (1, 1 L) (2, 3 L); the block's dwellings after it 240.0 -> 180.0
    mixed block (2, 3) cut both ways: links 80 -> 96, trip ends 25 -> 28, cut Some([SouthWest, SouthEast, NorthWest, NorthEast])
      SouthWest 710: 1695.5 m² floor
      SouthEast 710: 1695.5 m² floor
      NorthWest 710: 1695.5 m² floor
      NorthEast 710: 1695.5 m² floor
      SouthWest 221: 20.3 dwellings
      SouthEast 221: 20.3 dwellings
      NorthWest 221: 20.3 dwellings
      NorthEast 221: 20.3 dwellings
      vehicles a day on the new streets 1439; vehicle-km a day beside homes 15153 -> 14889
      Lden at the block's most exposed facade 66.88 -> 65.31 dB, over 4 -> 16 sides
      price of a dwelling's floor 1.2346 -> 1.4658, of a m² of commercial floor 1.0788 -> 1.2871, land rent 1.6324 -> 1.3191
      a round of development grows (2, 3 L) -> (3, 2 W) (2, 3 LW); the block's dwellings after it 132.0 -> 92.0

Read again at 9ab98070, which leaves a block's own density out of the quantitative city's
spillover sums (gameplay default arsw-own-block-spillover, out). Its output:

    one street across a block leaves 0.8235 of it, a cross 0.6782
    home block (1, 1) cut both ways: links 80 -> 96, trip ends 25 -> 28, cut Some([SouthWest, SouthEast, NorthWest, NorthEast])
      SouthWest 221: 40.7 dwellings
      SouthEast 221: 40.7 dwellings
      NorthWest 221: 40.7 dwellings
      NorthEast 221: 40.7 dwellings
      vehicles a day on the new streets 1062; vehicle-km a day beside homes 15110 -> 14883
      Lden at the block's most exposed facade 66.82 -> 65.96 dB, over 4 -> 16 sides
      price of a dwelling's floor 0.9474 -> 1.1681, of a m² of commercial floor none -> none, land rent 0.6701 -> 0.5603
      a round of development grows (2, 3 L) -> (1, 1 L) (2, 3 L); the block's dwellings after it 240.0 -> 180.0
    mixed block (2, 3) cut both ways: links 80 -> 96, trip ends 25 -> 28, cut Some([SouthWest, SouthEast, NorthWest, NorthEast])
      SouthWest 710: 1695.5 m² floor
      SouthEast 710: 1695.5 m² floor
      NorthWest 710: 1695.5 m² floor
      NorthEast 710: 1695.5 m² floor
      SouthWest 221: 20.3 dwellings
      SouthEast 221: 20.3 dwellings
      NorthWest 221: 20.3 dwellings
      NorthEast 221: 20.3 dwellings
      vehicles a day on the new streets 1435; vehicle-km a day beside homes 15110 -> 14853
      Lden at the block's most exposed facade 66.85 -> 65.29 dB, over 4 -> 16 sides
      price of a dwelling's floor 1.2757 -> 1.5400, of a m² of commercial floor 1.0984 -> 1.3354, land rent 1.6849 -> 1.3866
      a round of development grows (2, 3 L) -> (3, 2 W) (2, 3 LW); the block's dwellings after it 132.0 -> 92.0

The figures that move are those the quantitative city's prices or the development they drive
reach.

Read again at c7decf31, which re-pins urban-land-markets at adfc721: a round of development is a
year, a paying block grows by its price over break-even raised to 0.042, the workers grow 0.97% a
round, and a commute within a block takes 54.96 s (gameplay defaults development-round-years,
floor-supply-years and regional-growth). Its output:

    one street across a block leaves 0.8235 of it, a cross 0.6782
    home block (1, 1) cut both ways: links 80 -> 96, trip ends 25 -> 28, cut Some([SouthWest, SouthEast, NorthWest, NorthEast])
      SouthWest 221: 40.7 dwellings
      SouthEast 221: 40.7 dwellings
      NorthWest 221: 40.7 dwellings
      NorthEast 221: 40.7 dwellings
      vehicles a day on the new streets 1038; vehicle-km a day beside homes 14913 -> 14692
      Lden at the block's most exposed facade 66.76 -> 65.91 dB, over 4 -> 16 sides
      price of a dwelling's floor 0.9489 -> 1.1700, of a m² of commercial floor none -> none, land rent 0.6707 -> 0.5609
      a round of development grows (2, 3 L) -> (1, 1 L) (2, 3 L); the block's dwellings after it 240.0 -> 164.0
    mixed block (2, 3) cut both ways: links 80 -> 96, trip ends 25 -> 28, cut Some([SouthWest, SouthEast, NorthWest, NorthEast])
      SouthWest 710: 1695.5 m² floor
      SouthEast 710: 1695.5 m² floor
      NorthWest 710: 1695.5 m² floor
      NorthEast 710: 1695.5 m² floor
      SouthWest 221: 20.3 dwellings
      SouthEast 221: 20.3 dwellings
      NorthWest 221: 20.3 dwellings
      NorthEast 221: 20.3 dwellings
      vehicles a day on the new streets 1391; vehicle-km a day beside homes 14913 -> 14663
      Lden at the block's most exposed facade 66.79 -> 65.25 dB, over 4 -> 16 sides
      price of a dwelling's floor 1.2673 -> 1.5316, of a m² of commercial floor 1.0966 -> 1.3335, land rent 1.6794 -> 1.3828
      a round of development grows (2, 3 L) -> (3, 2 W) (2, 3 LW); the block's dwellings after it 121.0 -> 84.0

The figures that move are those the development round's pace, the regional growth or the
own-block time reach.

Run at 4ca6ced0 against main 52620e39, the two new streets carried 1031 vehicles a day where they
had carried 1037, and 1390 where 1395 through the office block, for the reason the cut-block
probe's note gives: the walkway now covers built streets, and their crossings' walker flows
reach the macro tier.
