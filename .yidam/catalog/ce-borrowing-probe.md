---
name: city-engine borrowing probe
description: An example that has the starter city's ledger borrow, builds the ring round the grid at once on an empty ledger, and gives what it leaves owed against the debt limit, the crosses that could follow it, the budget years to owe nothing and the interest paid at four borrowing rates, and how long the city must save under a limit of one budget year's takings.
type: report
location:
  - kind: file
    value: crates/game/examples/borrowing-probe.rs
---

Run with `cargo run --release -p game --example borrowing-probe`, read at commit ed2d2f7b, the game
at cb3d8769. The ledger opens on Game::budget's lines with spending averaged over 100 years and borrows
by BorrowingDefaults, its rate and limit replaced where a case says so. The ring is
StarterCity::ring built by Game::build with no works time, after which the ledger books the lines
as the ring leaves them. A cross is the four segments of the lattice from a block's sides to its
middle, as in the ledger probe, and the crosses that could follow are counted by
Ledger::build_refusal on whole multiples of one cross's lane-metres. Each rate's case is a clone
of the ledger booked in steps of a hundredth of a budget year until it owes nothing, up to 200
budget years. Its output:

    borrowing at 4% a budget year, limit 3 budget years of takings, in 2025 dollars carried by CPI-U; thousands of dollars
    as founded: takes 3272.2 and spends 483.0 a year carried; limit 9816.7
    ring built: owed 8797.7 of a limit 9816.7; takes 3272.2 and spends 425.1 a year carried
      crosses of 960 lane-metres that could follow it at once before one is refused: 1
      at 0% a year: nothing owed after 3.09 budget years, interest paid 0.0
      at 2% a year: nothing owed after 3.19 budget years, interest paid 279.7
      at 4% a year: nothing owed after 3.30 budget years, interest paid 578.5
      at 8% a year: nothing owed after 3.53 budget years, interest paid 1244.1
    limit 1 budget year of takings: the ring is first not refused after 1.99 budget years saved, the ledger at +5550.6 carried

Run at ffeec9a4, where a built street is charged at FDOT U01 new construction in 2021 dollars and
the limit is 5 budget years of takings, it printed:

    borrowing at 4% a budget year, limit 5 budget years of takings, in 2025 dollars carried by CPI-U; thousands of dollars
    as founded: takes 3272.2 and spends 625.2 a year carried; limit 16361.2
    ring built: owed 14172.7 of a limit 16361.1; takes 3272.2 and spends 533.4 a year carried
      crosses of 960 lane-metres that could follow it at once before one is refused: 1
      at 0% a year: nothing owed after 5.18 budget years, interest paid 0.0
      at 2% a year: nothing owed after 5.46 budget years, interest paid 778.4
      at 4% a year: nothing owed after 5.79 budget years, interest paid 1664.8
      at 8% a year: nothing owed after 6.60 budget years, interest paid 3893.7
    limit 1 budget year of takings: the ring is first not refused after 4.12 budget years saved, the ledger at +10905.7 carried

The ring now owes 14172.7 carried against a limit of 16361.1, and pays it back in 5.18 to 6.60
budget years by the rate.
