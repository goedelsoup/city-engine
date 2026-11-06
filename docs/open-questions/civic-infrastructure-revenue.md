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
city-engine wrote nothing to civic-infrastructure.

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
