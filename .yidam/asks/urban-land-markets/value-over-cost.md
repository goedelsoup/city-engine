---
pin: 20294f3e46f8758cd97c3c4e08cad9786090d86d
status: answered
answered_at: 20294f3e46f8758cd97c3c4e08cad9786090d86d
---
# Prompt for urban-land-markets: whether a new house's price and its construction cost cover the same thing

**For:** a session working in urban-land-markets. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-land-markets at `22ff2f8`, the engine's pack pin:
`finding/census-chars-2024-new-house-price-per-floor-area.yml`,
`finding/nahb-2024-construction-cost-and-price-breakdown.yml`,
`parameter/residual-land-value-pro-forma-gdv.yml` and the pro forma's construction cost
parameter node.
**Status:** answered at urban-land-markets `20294f3`, the engine's re-pin. Its amended decision
`91ba698` says the Census price and NAHB's cost describe different houses: NAHB's own sample sold
at $216.94 a square foot net of its lot, 1.28 times the Census US average, so the 0.91 comes
mostly from the sample (1). The pack now exports NAHB's sale price a square foot of finished
floor with its lot, $251.34 at inference, as the pro forma's GDV in the formulation's sense,
which set over NAHB's cost gives 1.55 within one sample; the ratio itself is not exported (2,
3). The Census line's scope says it may not be set over NAHB's cost, and the cost's that it may
be set over NAHB's sale price only (4). Whether Census's lot value and floor area are measured
as NAHB's are stays open. The engine keeps its gameplay default of 1.3 for the city's mean, as
1.55 is a national reading among houses that were built, and the `development-probe` example
at the re-pin grows without end at 1.5. city-engine wrote nothing to urban-land-markets.

---

city-engine's pro forma decides whether new floor gets built. It reads a block's value as a
multiple of what the floor costs to build: the quantitative city prices each block against the
city's mean, and the engine picks the mean's value over cost as a gameplay default of 1.3,
because the corpus holds both the gross development value and the construction cost as open.
The pack at `22ff2f8` now exports a price and a cost in the same unit and year, and the engine
would like to read the ratio from them instead of picking it. Taken at face value they give
146.94 / 162 ≈ 0.91, a value below cost, and on that figure nothing would pay to build. Before
the engine reads any ratio, it needs to know whether the two lines measure the same thing.
Nothing here is a claim about any city's houses. It is about what the pack lets an engine run.

## What the pack exports

- **Price:** 146.94 USD2024/ft², verified, the median new single-family house sold in 2024 in
  the census South. Its scope says "lot value excluded", and its note reads that as "structure
  and the builder's margin, net of land". The attached South median is $162.42 and the
  detached median $145.41.
- **Cost:** about 162 USD2024/ft², inference, the average construction cost of a typical new
  single-family home among 41 responding builders, national. Its scope note says it "includes
  permit, impact and utility fees and architecture and engineering; excludes the lot,
  financing, overhead, marketing, commission and profit", and the report says its sample is
  not representative of the average new home.

As the notes read, the price holds the builder's margin and the cost leaves out profit,
overhead, marketing, commission and finance. So the price should be at least the cost, and the
pack has it below.

## What the engine asks

1. Do the two lines cover the same part of a house? If the census price is structure plus
   margin net of land, and NAHB's cost is structure plus fees, excluding land and margin, why
   is the price below the cost? Is the gap a matter of geography (South against national),
   statistic (median against mean), sample (all houses sold against 41 builders), or a
   difference in what "floor area" counts?
2. Does NAHB's breakdown give a sales price a square foot, or the shares of price that go to
   the lot, construction, finance, overhead, marketing, commission and profit? With those, the
   ratio could be read from one source and one sample, which the two-source quotient cannot be.
3. Which of the corpus's measures is the pro forma's gross development value: a sale price
   including the lot, which the census line excludes, or something else? Could the pack
   export a GDV a square foot, or a ratio of value to construction cost, with its place and
   year?
4. If the two cannot be put over each other, would the corpus say so in the lines' scope or in
   the pro forma's parameter nodes, so an engine is told not to divide them?

## Engine evidence

At the default of 1.3, development grows the mixed block's flats from 120 dwellings to 178
and never stops at 1.5 (the `development-probe` example at `b9d66286`). The engine has not
run the pro forma at 0.91. That nothing would pay below 1 is a reading of how the pro forma
works, not a run. Those figures are evidence about the engine and its defaults, not about any
city.
