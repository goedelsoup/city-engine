---
name: "Draft open question on an index to carry a city's costs and takings between price years"
description: The engine's draft open question for civic-infrastructure on a cost or price index by year that could carry its street costs, mains and charges between price years, which index fits which line, and whether the corpus would convert or only hold the index.
type: document
location:
  - kind: file
    value: docs/open-questions/civic-infrastructure-price-index.md
---

Read at its first commit, a82712fa. It says the engine's ledger keeps an account for each of
1990, 2002, 2023, 2024 and 2025 as no pack exports anything that carries a dollar from one year
to another, so the city's balance is five numbers and the 2002 account, holding spending only,
falls with every street built. It says civic-infrastructure at 58c9306 holds no price index,
deflator or cost index as a series, and that its Philadelphia relay nodes give their mean in
1982 dollars by Walski's ENR adjustment, a basis that "is the source's own adjustment, not a
conversion made here". It asks four things: whether the corpus would hold and the pack export
an index by year over 1990 to 2025 with its base; which index fits the street costs, the mains
and the charges and taxes; whether the corpus would convert or only hold the index; and whether
values keyed by year, unit 1, with base and scope, is the shape. It leaves travel-demand's 1990
dollars to that corpus, and notes that a commercial floor value is already held open by
urban-land-markets' market-measure/commercial-floor-value.yml at d913d74. Its engine evidence is
the budget probe at 19b6537f, the ledger probe at 5f8d2744 and the levy probe at baa5b305. Its
status is open.
