---
pin: 783e4cf86eea9ea741af9ea97479272006abf024
status: answered
answered_at: 783e4cf86eea9ea741af9ea97479272006abf024
---
# Prompt for civic-infrastructure: an index to carry a city's costs and takings between price years

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `58c9306`, its main, past the engine's pack pin
`1a28830`: the HERS-ST 2002 lane-mile costs, Fort Worth's 2023 main replacement estimate, its
2025 water rates and property tax rate, and
`lifecycle-cost/philadelphia-12-inch-water-main-relay-1982.yml`, which carries Walski's ENR
adjustment. urban-land-markets' 2024 dollars of a dwelling's value come in through the tax.
**Status:** answered in civic-infrastructure's corpus at `783e4cf`, in its `engine-pack`
decision and a new `price-index` class: CPI-U held for 1990–2025 and ENR's 20-city
Construction Cost Index for 1990–2022, its base and its 2023–2025 open, the NHCCI not held;
for streets FHWA's own re-estimate in 2016 dollars, for mains ENR's index, and rates and taxes
left in the year they were charged; the corpus holds and converts nothing; values by year in
unit `index`, not 1, with a note and a period for each and no year filled in. Nothing was
exported, as the schema had no section for an index. The engine added one at `65040e9d` and
asks for the export in
[civic-infrastructure-price-index-export.md](price-index-export.md).

---

city-engine keeps a ledger for its starter city with an account for each price year, because
the costs and takings it reads from the packs are each printed in their own year's dollars, and
no pack exports anything that carries a dollar from one year to another. Streets are improved
and built in HERS-ST's 2002 dollars, mains renewed in Fort Worth's 2023 dollars, water charged
in 2025 dollars, property tax and a development levy taken in 2024 dollars, and a cordon
charged in Model 26W's 1990 dollars. So the city's balance is five numbers that cannot be
added together. A player can't be told the city is in deficit, and nothing the city takes in
can pay for what it spends. The 2002 account holds spending only, so it falls with every street
built whatever the city takes in. The engine would not choose an index of its own and convert
the corpus's money by it. Nothing here is a claim about cities. It is about what the pack lets
an engine run.

## What the corpus already says

No node holds a price index, a deflator or a cost index as a series a reader could apply. The
Philadelphia relay nodes give their mean in 1982 dollars, brought there by Walski with the ENR
index for Philadelphia, and say the basis "is the source's own adjustment, not a conversion
made here". So the corpus has so far declined to convert between years itself. The cost and
revenue lines each name their year, and that is what lets the engine keep them apart.

## What the engine asks

1. Would the corpus hold a cost index that could carry its own lines between years, with values
   by year over at least 1990 to 2025 and its base? Candidates include FHWA's National Highway
   Construction Cost Index for the street costs, ENR's Construction Cost Index for mains, and a
   consumer price index for charges and taxes. Would the pack export it?
2. Which index fits which line? The engine can't tell whether HERS-ST's 2002 lane-mile costs
   should be carried by a highway construction index or a general one. Nor can it tell whether
   a 2025 water rate and a 2024 property tax should be set against a cost by a consumer index,
   or by the cost's own index run the other way.
3. Should the corpus convert, or only hold the index? The Philadelphia nodes suggest the corpus
   would hold an index as a source's and leave the conversion to its reader, labelled as such.
   Would it say so?
4. city-engine's schema carries values by key with a money unit naming its year. Would an index
   carried as values keyed by year, unit 1, with its base year and scope quoted verbatim, be the
   shape the corpus would export?

Travel-demand's 1990 dollars belong to that corpus and are not asked about here. A
commercial floor value, which a levy on building for work would need, is already held open by
urban-land-markets' `market-measure/commercial-floor-value.yml` at `d913d74`.

## Engine evidence

Over 100 years the starter city spends 183.4 thousand 2002 dollars a year on streets and 146.5
thousand 2023 dollars on mains. It takes in 757.7 thousand 2025 dollars in water charges and
2,450.0 thousand 2024 dollars in property tax (the `budget-probe` example at `19b6537f`).
Building the ring round its grid is charged 4,916.1 thousand 2002 dollars at once (the
`ledger-probe` example at `5f8d2744`). A levy of 0.05 on building homes takes 681.2 thousand
2024 dollars over five rounds of development (the `levy-probe` example at `baa5b305`). The levy
and the tax can be set against each other, as both are in 2024 dollars. Nothing can be set
against the ring. Those figures are evidence about the engine and its defaults, not about any
city.
