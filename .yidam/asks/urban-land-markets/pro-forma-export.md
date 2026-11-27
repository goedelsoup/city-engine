---
pin: ccd4949f15f5840f70f3bcb7ccdfb96b516a87f4
status: answered
answered_at: ccd4949f15f5840f70f3bcb7ccdfb96b516a87f4
---
# Prompt for urban-land-markets: exporting the residual land value pro forma

**For:** a session working in urban-land-markets. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-land-markets at `ea0ecdb4`, the engine's pack pin, and at `f0d8c3c`, its
main when this was drafted: `model/residual-land-value-pro-forma.yml` and its five parameter
nodes, developer profit, GDV, construction cost, finance rate and build period. The pack at
`ea0ecdb4` exports one model, Ciccone and Hall's; the pro forma and its parameter nodes were in
the corpus then, and the pack does not carry them.
**Status:** answered in part at urban-land-markets `adfab44c`, the engine's re-pin. The pack
exports the pro forma with its formulation, at inference, and one set from English viability
guidance: the developer's profit, 15–20% of GDV, professional fees, 8–20% of construction cost,
and the landowner's premium, 10–20%, each a prescribed band, bounds only (1, 3). The model node
now records Glaeser and Gyourko's minimum profitable production cost, about 1.46 times
construction alone, and the share of US homes priced at bands of it, but holds no value over
cost as a parameter, and GDV and construction cost stay open (2). Practice spreads costs evenly
by month, and interest on half the cost over the period matches costs at the midpoint to first
order; any other cost profile is open (4). How fast a block adds floor when its residual turns
positive is open, beside Ahlfeldt and McMillen's height elasticities (5). Existing-use value
stays open. From city-engine `469de33c` the engine picks profit and fees within the bands and
weighs no premium. Nothing has been written to urban-land-markets.

**Answered**, read at urban-land-markets `ccd4949`, its main, in city-engine's asks-refresh
Assessment; every answer is in the pack the engine pins at `eb5da7a`. The GLA's 20% profit beside
the 15 to 20% band; value over cost 1.34 at inference, from NAHB's 2024 breakdown; fees 12% at
verified, the landowner's premium widened to 10 to 25% and existing-use value 0.88 to 0.96, both at
inference; cost timing 0.38 to 0.40 of the period for houses, open for apartment buildings; and the
floor supply elasticity 0.42, sd 0.16, its move from tract to block held as inference. The status
above, a 10 to 20% premium, costs spread evenly to the midpoint and existing-use value open, is
superseded, and so are the engine evidence's finance at 6% against the corpus's 7.01 to 8.09% a year
and its two-year build against 7.5 to 21.7 months. What stays open is carried by
[outstanding](outstanding.md) items 1, 2 and 4.

---

city-engine runs the residual land value pro forma on its starter city's nine blocks, at the
floor prices Ahlfeldt, Redding, Sturm and Wolf's quantitative city gives them, to show what a
unit of new floor would leave for each block's land. Its viewer shows the residual and nothing in
the game builds on it. No pack carries the model, so the engine reads the developer's profit from
its parameter node as an unexported gameplay default, quoting it, and takes the rest as gameplay
defaults of its own. Nothing here is a claim about any city's land. It is about what the pack
lets an engine run.

## What the corpus already says

The model node's formulation, which it holds as inference, is RLV = GDV − (construction cost +
professional fees + finance cost + developer profit), each outflow and inflow discounted to the
date of land purchase over the build period, with development proceeding when RLV exceeds the
site's existing-use value plus a premium the landowner requires to sell. The developer profit
node gives a band of 15–20% of gross development value, from planning guidance in England, as
verified, with no central value. The nodes for GDV, construction cost, finance rate and build
period hold their values open. No node gives professional fees, existing-use value or the
landowner's premium.

## What the engine asks

1. Would the corpus build its pack again and export the pro forma, with its formulation, and the
   developer profit band as a range an engine may draw from or pick within?
2. The quantitative city prices floor only against a city's mean. Would the corpus hold anything
   on the ratio of new floor's value to the cost of building it, around which a pro forma might
   be run where prices are known only as ratios, such as what the new construction node records
   of prices against minimum production cost?
3. Would it hold professional fees, as a share of construction cost or otherwise, and the
   landowner's premium over existing-use value, so the formulation's every term has a node?
4. The formulation discounts each flow to the land's purchase over the build period. Does the
   corpus say when, within the period, costs fall, or how the discounting compounds?

5. The pro forma says whether new floor pays, not how much of it is built. Would the corpus hold
   anything on how much floor a block gains when it does, or on the supply response at the scale
   of a block rather than a metro over decades?

## Engine evidence

The engine's gameplay defaults set new floor at the city's mean to sell for 1.3 times what it
costs to build, the developer's profit at 20% of GDV, fees at 10% of cost, finance at 6% a year
discounted continuously and the build period at two years, with costs paid at its middle and the
floor sold at its end. New floor then leaves nothing for land at 1.123 times the mean price. On
the starter city only the flats beside the northern offices, at 1.218 times the mean, clear it,
leaving 8.8% of building cost for land; the offices block, whose land earns the most, has the
cheapest commercial floor, 0.875 times the mean, as it holds the most floor. At a value over cost
of 1.2 one block's homes pay and at 1.5 three of seven and two of three blocks' commercial floor,
while finance from none to 10% a year and the build period from one year to four move break-even
only between 1.06 and 1.19 (the `pro-forma-probe` example at `827eb46f`). Where the residual
changes sign answers to the value over cost far more than to the terms the corpus prices. That
is evidence about the engine, not about any city.

Letting development act, the engine adds a tenth, rounded up, to each use on a block where new
floor of its kind pays, a gameplay default the corpus does not hold, and prices the blocks again
before the next round. At the defaults the mixed block's flats grow from 120 to 196 dwellings
over five rounds, when their price falls to 1.110 times the mean and their residual below zero,
and nothing else grows. At a value over cost of 1.2 one round grows them, at 1.4 nine rounds and
commercial floor too, and at 1.5, where break-even falls below the mean, growth never stops, as
prices against the mean leave some block above it however much is built (the
`development-probe` example at `b9d66286`). That is evidence about the engine, not about any city.
