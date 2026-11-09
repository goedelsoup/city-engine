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

Re-read with civic-infrastructure's answer at 783e4cf, read in its engine-pack decision and its
price-index-class decision. It holds CPI-U, U.S. city average, all items, at verified as BLS's
annual averages for 1990 to 2025 on "1982-84=100", the 2025 average resting on eleven months,
and ENR's 20-city Construction Cost Index at verified for 1990 to 2022, its base and 2023 to 2025
held open. It holds no NHCCI, whose base quarter is "2003 Q1=100". For the street costs it names
FHWA's re-estimate in 2016 dollars from 2013 to 2015 pay-item data as the steward's own answer,
FHWA having judged the index updates "became less reliable because of limitations of the
available indices"; for mains ENR's index, which the water-cost sources use; and for the water
rates and the property tax the cost carried to the takings' year by its own index with the rate
left in its year, at inference, the choice being the engine's. It holds and converts nothing, and
says a conversion made with a held series is the reader's and labelled as the reader's. On the
shape it says values keyed by year, unit index and not 1, with a note per value, the period, and
no year filled in, and that nothing is exported because the schema has no section for an index
series. The pack it computes at that commit differs from the one pinned at 1a28830 in its corpus
commit alone. Re-read at 94f7742a, the draft's status now says it is answered at 783e4cf.
