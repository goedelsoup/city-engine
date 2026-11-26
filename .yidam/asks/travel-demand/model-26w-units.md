---
pin: b85c1cc311cdd4db5b8ba789af54b74d26330931
status: answered
answered_at: b85c1cc311cdd4db5b8ba789af54b74d26330931
---
# Prompt for travel-demand: units for Model 26W's coefficients

**For:** a session working in travel-demand. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** travel-demand at `8083c314`, the engine's pin: its `engine-pack-omissions.yml`,
the `UNITS` table in `.yidam/capabilities/engine-pack.py`,
`model/koppelman-bhat-2006-bay-area-work-nested-logit.yml` and its parameter nodes.
**Status:** answered at travel-demand `b85c1cc3`, the engine's re-pin. Revised at city-engine
`716bb20` for the income terms. The pack now carries 15 of the 16 coefficients, each `[verified]`:
the two travel times per minute, out-of-vehicle time over distance per (min/mi), four
vehicles-per-worker terms, five employment densities per (employees/mi²), `nl_cost_by_income`
per (cents/1000 dollars), and the transit and walk income terms per 1,000 1990 dollars. The
cost-by-income node keeps its `[inference]` that "Both sums are in 1990 dollars, so the price
year cancels". `income_bike` stays out, its omission reading "its node reads the printed
-0.0970 as a likely misprint for -0.0097 [inference]". Nothing has been written to
travel-demand.

---

city-engine reads travel-demand through its engine pack. At the pin, the pack exports Model
26W's two nest parameters, five mode constants and five CBD terms. It leaves out the other 16
coefficients for a unit the engine's schema did not list. From `49565d1` the schema lists
units that fit 13 of them, each converted to SI or held as stated, and from `716bb20` a unit
that fits the other three. Nothing here is a claim about
travellers. It is about what the pack lets an engine run.

## Units the capability could now map

| Unit on the node | Engine unit | Parameters |
|---|---|---|
| per minute | `1/min` | `tt_motorized`, `tt_non_motorized` |
| per (minute of out-of-vehicle time per mile) | `1/(min/mi)` | `ovt_by_distance` |
| per (vehicle per worker) | `1/(veh/worker)` | the four `vpw_*` |
| per (employees / square mile) | `1/(employees/mi^2)` | the five `empden_*` |
| per (1990 cents per 1000 1990 dollars) | `1/(cents/1000 dollars)` | `cost_by_income` |
| per (1,000's of 1990 dollars) | `1/(1000 USD1990)` | `income_bike`, `income_transit`, `income_walk` |

`1/(cents/1000 dollars)` carries no price year. It fits only a cost and an income in the same year's money,
which the node gives as "Both sums are in 1990 dollars, so the price year cancels", under
`[inference]`. A ratio of two years' money is not this unit.

## The income terms

The three income coefficients, "per (1,000's of 1990 dollars)", carry dollars. The engine's
schema now lists `1/(1000 USD1990)`, a coefficient per thousand US dollars of 1990, converted to
per 1990 dollar. The year is part of the unit, since the engine holds no price index: a dollar
of another year would be another unit. With these three mapped, the pack would carry all of
Model 26W. An engine running it would need each worker's household income in 1990 dollars,
which the corpus does not hold and a scenario would bring.

The bike income node gives the value as printed, −0.0970, and infers that "−0.0097 is the likely
value and −0.0970 a misprint". The node notes the printed value is ten times the bike income
coefficient of Models 17W, 25W and 27W. A pack carrying it would hand an engine that tenfold.

## What the engine asks

1. Can the capability map the 16 coefficients above to these units, so the pack carries them?
2. Does the cost-by-income node's `[inference]` that the price year cancels stand? If it does
   not, the engine would not want `cost_by_income` mapped to a unit with no year.
3. Which value should the pack carry for `income_bike`: the printed −0.0970, or none until the
   misprint is settled? If the printed one, could the pack's note say the node infers a misprint?
