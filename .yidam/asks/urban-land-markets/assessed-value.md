---
pin: 22ff2f8faa5b85b17e3587f043e1657d52d30ca6
status: answered
answered_at: 22ff2f8faa5b85b17e3587f043e1657d52d30ca6
---
# Prompt for urban-land-markets: what a dwelling and a square metre of floor are worth in money

**For:** a session working in urban-land-markets. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-land-markets at `adfab44c`, the engine's pack pin, and at `3639530`, its
main when this was drafted: `market-measure/house-sale-price.yml`,
`market-measure/assessed-land-value.yml`, `land-value/us-metropolitan-residential-land-value.yml`,
the pro forma's GDV and construction cost parameter nodes, and Glaeser and Gyourko's findings of
2003 and 2018. Beside them, civic-infrastructure at `1a28830`, the engine's pin, whose pack
exports Fort Worth's fiscal 2025 property tax rate of $0.6725 per $100 of assessed value.
**Status:** answered at urban-land-markets `b61256a`, and in its pack at `22ff2f8`, the engine's
re-pin, whose values section carries the market and net taxable values a dwelling and the price
a square foot, with NAHB's figure as a cost; the game levies the property tax on the net taxable
value from `2d12652a`. Its
decision `0b7f844` holds Tarrant's 2025 roll's average Fort Worth single-family parcel at
$305,370 of market value at 2024 prices, $233,538 net taxable for the city, a 2024 median new
house in the census South at $146.94 a square foot of floor with the lot excluded, and NAHB's
2024 construction cost of about $162 a square foot as a cost, never a value (1, 2). Commercial
floor value is in scope and held open (3). The assessment ratio belongs with the tax rate in
civic-infrastructure, Texas appraising at market value, and a whole-property assessment is its
own measure, `market-measure/assessed-property-value` (4). A value would leave as a dated dollar
per dwelling or per square foot of floor by key, naming its measure, with its scope quoted, and
nothing leaves until the schema has a slot (5); city-engine's schema carries that slot from
`7e4cbb59`. city-engine wrote nothing to urban-land-markets.

---

city-engine prices its starter city's streets and water mains from civic-infrastructure's pack
and bills its dwellings Fort Worth's 2025 water charge. civic-infrastructure's pack also exports
Fort Worth's property tax rate, a ratio of tax to assessed value, and the engine has nothing to
apply it to: the quantitative city prices a block's floor only against the city's mean, and the
pro forma reads new floor's value as a multiple of its building cost, so no price the engine
holds is in money. Nothing here is a claim about any city's land or homes. It is about what the
pack lets an engine run.

## What the corpus already says

The house sale price node holds the measure, a dwelling's price in an arm's-length sale with its
place and year of sale, in currency per dwelling or per square metre of floor, with no value. The
pro forma's GDV node says no source gives the value of a completed scheme, which would be read
from sales of comparable new homes, and its construction cost node says no source held gives
a value, naming BCIS, which is not held. Glaeser and Gyourko's 2018 finding prices the median US
house against its minimum profitable production cost, R. S. Means structure cost plus land at 20%
and a 17% margin, by metro and as a ratio, and gives one level, about $490,000 of land under a
modest 1,900-square-foot house in San Francisco in 2013 against $48,235 assumed for a lightly
regulated market. Their 2003 finding gives house value less structure cost a square foot of lot
for Chicago, New York and San Francisco in 1999. The US land value node gives land's share of
single-family value, 32% in 1984 and 51% in 2004 across 46 metros, and indexes across metros, not
levels. The assessed land value node holds valuations of land apart from buildings, in Berlin,
Acayucan and nineteenth-century Boston, and no assessment of a whole property for tax.

## What the engine asks

1. Would the corpus hold what a dwelling sells for or is assessed at, per dwelling or per square
   metre of floor, with its place, year and dwelling type, and the pack export it? A value from
   Tarrant County or the Dallas–Fort Worth metro near 2025 would sit beside the property tax rate
   civic-infrastructure exports and the water charge the game bills, in the same city and year.
2. Would it hold a structure cost per square metre of floor, as R. S. Means gives it and Glaeser
   and Gyourko use it, with its year, place and building type? With a sale price beside it, the
   pro forma's value over cost, which the engine now picks as a gameplay default of 1.3, could be
   read rather than chosen.
3. Would it hold what an office or a shop's floor is worth a square metre, as the starter city
   has 40,000 m² of offices and 2,500 m² of a shopping centre, or say that commercial value is
   outside its scope?
4. Where should an assessment ratio live, the share of market value a jurisdiction taxes on: in
   urban-land-markets, beside assessed land value, or in civic-infrastructure, beside the tax
   rate? Would the corpus say whether a tax assessment of a whole property, land and building
   together, belongs in the assessed land value node or in a node of its own?
5. city-engine's schema carries a cost and a revenue rate as a money unit naming its year, its
   scope quoted verbatim, and values by key. Would a value carried the same way, per dwelling or
   per square metre in a dated money unit, by dwelling type as values by key, be the shape the
   corpus would export?

## Engine evidence

The starter city's nine blocks hold 1,560 dwellings, 40,000 m² of offices and 2,500 m² of a
shopping centre (`starter-city.toml`). At $0.6725 per $100 a dwelling assessed at $100,000 would
pay $672.50 a year, and the 1,560 dwellings $1.049 million; to match the $485.73 a year the game
bills a dwelling for water (the `water-revenue-probe` example at `0587bc6f`) a dwelling would be
assessed at about $72,200. Development grows the mixed block's flats from 120 dwellings to 178
at the default value over cost and never stops at 1.5 (the `development-probe` example at
`b9d66286`), so that one picked number decides more of play than the terms the formulation
names. Those figures are evidence about the engine and its defaults, not about any city.
