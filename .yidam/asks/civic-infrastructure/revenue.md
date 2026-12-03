---
pin: 6024615042aef789d1757fed5fc590c35e980c2c
status: open
---
# Prompt for civic-infrastructure: what a city takes in to pay for its streets and water mains

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `17c6cc0`, the engine's pin: its
`revenue-instrument/water-volumetric-user-charge.yml`, the Fort Worth and HERS-ST
lifecycle-cost lines the pack exports as costs, and the pack, which exports no revenue
instrument.
**Status:** answered in part at civic-infrastructure `1a28830`, the engine's re-pin. The pack
exports Fort Worth's 2025 water service charge by meter size, its residential volume blocks per
CCF at inference, and fiscal 2025's property tax rate of $0.6725 per $100 as a ratio, in the
revenues section city-engine's schema carries from `3931b46b`, the shape civic-infrastructure's
decision `0682d27` set. The billed residential average of 10.09 CCF a month leaves only in the
volume rate's scope. The rates are 2025 money beside the 2023 replacement cost, so question 1's
hope of no deflator is not met; use by dwelling type, the streets' share of the levy and a state
fuel-tax distribution stay open. The game bills its dwellings the water charge from `0587bc6f`.
city-engine wrote nothing to civic-infrastructure. Followed up at city-engine `387c9d91`: the
streets' share is read around the pack from the rate node's PAYGo portion, as comparators; see
the follow-up below.
Questions 2 and 5, with the fixed revenue target no question here asked for, are gathered into
[civic-infrastructure-rate-design-points.md](rate-design-points.md), one field for
every design point the rate nodes hold.

**Re-read** at civic-infrastructure `d8b44cf`, its main, in city-engine's asks-refresh Assessment;
the read-against line above names the pin this draft was first written at. No revenue-rate or
revenue-instrument node changed since `1a28830`, and the revenue export is the one read then:
questions 1 and 4 stay answered, 2 and 3 answered in part, and 5 to 8 open, gathered with their
engine evidence in [outstanding](outstanding.md) items 8 to 10 and in
[rate-design-points](rate-design-points.md).

**Re-read** at civic-infrastructure `6024615`, the engine's re-pin, in city-engine's
repin-civic-infrastructure Extraction: the ad-valorem, volume and fixed lines now carry their
nodes' design points (decision `4485de7`), which [rate-design-points.md](rate-design-points.md)
asked for; the rest stands as written.

---

city-engine prices two of its starter city's assets from civic-infrastructure's pack: its
streets' resurfacing and reconstruction at HERS-ST's 2002 costs a lane-mile, and its water
mains' replacement at Fort Worth's 2023 estimate a foot. The next step would set what the city
takes in beside what it spends, so a player has a budget to balance. The engine has no revenue
to run: the pack exports no revenue instrument, and the corpus holds one, the water utility
user charge, by its yields and not by a rate an engine can apply. Nothing here is a claim about
cities. It is about what the pack lets an engine run.

## What the corpus already says

The water user charge node says a utility's charges combine fixed charges and volumetric rates,
that under the cash basis rates must cover operation and maintenance, cash-funded capital and
debt service, and that the revenue requirement is "largely fixed" while volumetric yield tracks
metered consumption [verified]. It gives Fort Worth's target of water revenue "30 percent fixed
to 70 percent variable" [verified], and yields as whole-city totals: Fort Worth's projected
retail water revenue of $268.5M at current rates against a cost responsibility of $273.9M,
and Philadelphia's audited Water Fund revenue [verified]. It holds three sewer charges an engine
could apply: Michigan City's $15.73 plus $2.70 per CCF, Duckett Creek's flat residential
$26.75 a month, and Union Sanitary's flat $569.97 a year for a single-family dwelling
[verified]. It says per-capita use is now at mid-1950s levels across North America without a
figure for it [verified], and that incidence and capitalization belong to urban-land-markets.
No node holds a property tax, a fuel-tax distribution or any other instrument a city funds its
streets from.

## What the engine asks

1. Would the corpus hold a water charge an engine can apply, a fixed charge per account a month
   and a volumetric rate per unit of water, with its price year and scope, and the pack export
   it? A rate from Fort Worth would sit in the same city and near the same year as the
   replacement estimate the pack already carries, so an engine could set revenue beside cost
   without a deflator.
2. Would the corpus hold what a residential account uses, a month or a year, by dwelling type if
   the source gives it? Without it a volumetric rate yields nothing an engine can count.
3. Would the corpus hold a revenue instrument for streets: a property tax levy as a rate on
   assessed or market value, a state fuel-tax distribution per lane-mile, or what the HERS-ST
   costs' funding is? Its capitalization would stay urban-land-markets'.
4. city-engine's schema carries a cost as a money unit naming its year, its scope quoted
   verbatim, and values by key. Would a revenue line carried the same way, per account a month
   or per thousand gallons, by meter size or customer class as values by key, be the shape the
   corpus would export?

## Engine evidence

Renewed when each would break once a kilometre a year, the starter city's 6.08 km of mains cost
146.5 thousand 2023 dollars a year over 100 years, nothing in the first 20 (the
`water-renewal-probe` example at `49916516`). Its 33.28 lane-km of streets cost 164.3 thousand
2002 dollars a year over 60 years (the `street-budget-probe` example at `1526ce63`). Its nine
blocks hold 1,560 dwellings. So the mains alone ask about 94 2023 dollars a dwelling a year,
which any of the sewer charges above would cover many times over, and the engine cannot say
whether a water charge would, for want of a water rate and a use. Those figures are evidence
about the engine and its defaults, not about any city.

Corrected at `978ac358`: the draft as carried over said the nine blocks hold 11,760 dwellings
and the mains ask about 12.5 2023 dollars a dwelling a year. That count added the 10,200
dwellings at the trip sites beyond the city's gates, which lie off the map; the blocks hold
1,560.

## Follow-up at city-engine `387c9d91`: the streets' share, read around the pack

Question 3 is answered in part. civic-infrastructure's
`revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml` holds, at verified, that "the portion
of the tax rate dedicated to PAYGo remained at 7.25 cents ($0.0725 per $100 of assessed value) to
continue providing funding for street maintenance and other capital needs" in FY2026, read back
to FY2025 at inference from "remained"; at inference, that spread over the 8,622 lane-miles the
city maintained in FY2025 that is at most about $10,000 a lane-mile a year, and only if all of it
went to streets; and, at verified, that in FY2023 the General Fund transferred $48,903,276 to the
General Capital Fund as PAYGo and the capital appropriation carried Contract Street Maintenance at
$25,980,460, FY2023 dollars under a 71.25-cent rate, the street line drawing on the transfer at
inference. What share of the portion goes to streets is `[open]` in the node, and the pack carries
the portion as a source note, not a line.

The engine reads the portion and the ceiling around the pack as two gameplay defaults
(`street-paygo-rate`, 0.0725 per $100 at inference; `street-paygo-per-lane-mile`, 10 thousand
dollars at inference), labelled as not corpus claims and refused the day the pack carries more
than one ad-valorem rate. The FY2023 figures are not read: the engine's span rule cannot quote a
number with thousands separators, and the ratio they give, Contract Street Maintenance at 53.1%
of the PAYGo transfer, is this draft's arithmetic on the node's figures, not a value the engine
holds. Nothing in play moves; the budget readout and the `street-revenue-probe` example set the
street improvements line beside the portion.

What the engine asks, beyond question 3 as it stands:

5. Would the corpus hold the PAYGo portion as a revenue-rate line the pack exports, with its
   fiscal year, so the engine reads it from the pack and not around it? The node reads FY2026's
   7.25 cents back to FY2025; a FY2025 figure from the FY2025 budget would lift that inference.
6. Would the corpus hold what the portion spent on streets in a year, as a line or as a share of
   the transfer, with the lane-miles it maintained, so the ceiling a lane-mile becomes a figure?
   The FY2023 pair gives a share of 53.1% of the transfer for one street line in one year; whether
   that is the streets' share, or one line among several, the node leaves open.
7. Would the corpus hold the street rental fees the Water and Sewer and Solid Waste Funds paid the
   General Fund for streets, $28,755,000 and $7,519,000 in FY2025, as revenue instruments? They
   are the other street revenue the corpus names and the engine has nothing to set them beside.

## Engine evidence, at `387c9d91`

Carried into 2025 dollars by CPI-U, the starter city as founded spends 465.6 thousand a year on
street improvements over 100 years, 16.2% of its property tax levy of 2,871.2 thousand, 0.1090
per $100 of its taxable base against the portion's 0.0725; the portion would raise 309.5 thousand
a year on the city's base, 0.66 of what the streets spend; and over 20.68 lane-miles the streets
spend 22.5 thousand a lane-mile a year, 2.25 times the ceiling. With the ring round the grid
open the city has 29.53 lane-miles and spends 328.3 thousand on them, 11.4% of the levy, 0.0769
per $100 and 11.1 thousand a lane-mile, 1.11 times the ceiling: the ring draws load off the
grid's arterials, which then need fewer treatments over the horizon. Building the ring charged
14,172.7 thousand as capital, 45.8 years of the portion's take on the city's base, and the portion
falls 18.7 thousand a year short of the street line alone. The engine's streets are HERS-ST's
2002 costs a lane-mile carried by CPI-U; that they cost more a lane-mile than a Fort Worth
earmark could carry says what the engine's costs are, not what a city's streets cost. A budget
read right after a build with no works time sees the works' lane closures and no ring until a
frame runs: the street line is then 376.7 thousand over 16.70 lane-miles. The borrowing and
debt-service probes read that state until city-engine `9c308378`, when they were made to run the
works open before reading; their figures moved by under half a percent. These figures are
evidence about the engine and its defaults, not about any city.

## Follow-up at city-engine `a0ef8b93`: the bill's shape, read around the pack

The engine bills every account the billed residential average in every month. Two figures the
rate nodes hold around the pack now sit beside that bill as comparators, read at the nodes'
tier, verified, and held in `gameplay-defaults.toml` as `water-indoor-use-per-account`, the
6.00 CCF a month billed for sewer volumes, which the volume rate node reads as each customer's
indoor use, and `water-fixed-revenue-share`, the 30 percent of water revenue the service charge
node says the utility means to take through its fixed charges. Nothing in play moves. The
engine's volume rate is residential and its blocks run per account; the service charge node
says a master-metered apartment building is one account on a larger meter, and that how many
of Fort Worth's dwellings are billed that way is open, so the engine keeps one account a
dwelling and the `water-bill-probe` example sweeps the pack's ten meter sizes instead of
choosing one. The commercial flat rate the volume node names and does not hold would be the
rate such a building pays, so the pooled figures below are what the engine's own rate charges
pooled use, not what the city would.

What the engine asks, beyond question 2 as it stands:

8. Would the corpus hold how a master-metered multifamily building is billed: the customer
   class and rate it falls under, which the volume node names as a commercial flat rate of
   $2.74 a CCF and does not hold, the meter sizes such buildings take, and what share of the
   city's dwellings, or of its accounts, are billed that way? Without it the engine cannot say
   whether a block of flats pays as 240 accounts or as one, and the two differ by a third to a
   half under the residential blocks.

## Engine evidence, at `a0ef8b93`

At the billed average, 10.09 CCF a month, the game's bill is 40.48 a month and 485.73 a year in
2025 dollars, and the 13.75 service charge is 34.0% of it, above the 30% target; at the indoor
volume, 6.00 CCF, the bill is 27.43 a month, 329.16 a year, and the service charge 50.1% of it.
So of a year's 121.08 CCF, 49.08 CCF or 40.5% is water used outside, and 156.57 or 32.2% of the
year's bill is charged for it. A year of three winter months at 6.00 CCF and nine at 11.45 CCF,
the same average, bills 485.73, exactly the flat year: both volumes lie in the 6 to 18 CCF
block, and the bill is linear within a block, so the inference that spreading an account's use
raises its bill holds only when a month crosses a block edge; one month at 20 CCF and another at
0.18 bills 493.22, 7.50 more. A block of 240 dwellings billed as 240 accounts pays 116.6
thousand a year; its 2,421.6 CCF a month pooled on one master meter and run through the
residential blocks pays 155.5 thousand on a 5/8" x 3/4" meter and 181.1 thousand on a 10",
33.4% to 55.3% more, the service charge 0.1% to 14.2% of it; the city's 1,560 dwellings in
seven blocks pay 757.7 thousand as the game bills them and 1,010.6 to 1,189.5 thousand with
each block pooled. These figures are evidence about the engine and its defaults, not about any
city.
