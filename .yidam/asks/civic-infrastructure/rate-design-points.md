---
pin: 6024615042aef789d1757fed5fc590c35e980c2c
status: answered
answered_at: 6024615042aef789d1757fed5fc590c35e980c2c
---
# Prompt for civic-infrastructure: the design points of its rate lines

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `9db9476`, the engine's pin: its
`revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml`,
`revenue-instrument/fort-worth-property-tax.yml`,
`revenue-rate/fort-worth-water-volume-rate-residential-2025.yml` and
`revenue-rate/fort-worth-water-service-charge-fixed-2025.yml`, and the pack, which exports the
fiscal 2025 ad-valorem rate, the residential volume blocks and the service charge by meter size
as rate lines and none of the figures those nodes hold beside them.
**Status:** answered at civic-infrastructure `6024615` (its decision `4485de7`), re-pinned in
city-engine's repin-civic-infrastructure Extraction (`f8eff523`). Each revenue line carries its
node's design points: the split, the PAYGo portion at inference, both caps and the lane-miles on
the ad-valorem line, the billed volumes on the volume line, the fixed revenue target on the fixed
line. From `2691ed98` the binding reads them by key and six defaults are retired; the PAYGo
ceiling a lane-mile stays a default, for no ceiling in money is carried.

**Status before this pin:** drafted in city-engine's budget-comparators Synthesis, from main at `bb72f4ab`. The
question had an engine half, a field the pack's schema did not carry; the field exists from
city-engine `ca8bf504`, `design_points` on a revenue line, and from `e6ba169b` the binding refuses
each default below the day a line carries a point read from its node. Ready to carry over. Not
yet carried over.

**Re-read** at civic-infrastructure `d8b44cf`, its main, in city-engine's asks-refresh Assessment:
the pack's three revenue lines still carry no design points and its generator has no field for them,
and the four nodes cited are unchanged since `9db9476`. Ready to carry over. Not yet carried over.

---

## What this gathers

Four earlier drafts ask for pieces of one thing. [The debt service
draft](debt-service.md)'s question 3 asks for the rate's split as lines;
[the revenue draft](revenue.md)'s question 5 asks for the PAYGo portion as
a line and its question 2, refined in [the outstanding draft](outstanding.md)'s
item 8, for what a residential account uses; nothing yet asks for the utility's fixed revenue
target or the Charter's cap. Each is a figure a rate node holds, at `[verified]` or
`[inference]`, in a sentence beside the rate the pack exports, and each stays out of the pack for
the one reason: the pack's revenue line has a value, or values by key or by block, a unit, a year
note and a source, and no place for the design points the source prints around the rate. This
draft asks for them together, as one field, because the engine reads seven gameplay defaults
around the pack from those four nodes and the field would retire them at once.

## What the corpus already says

The ad-valorem rate node splits the fiscal 2025 rate of $0.6725 per $100 into $0.5250 for general
operating and $0.1475 for debt service, from the ACFR's Table 6 `[verified]`, and notes that the
portion of the rate dedicated to pay-as-you-go capital "remained at 7.25 cents" in FY2026
`[verified]`, from which the engine infers it was 7.25 cents in FY2025 too; spread over the 8,622
lane-miles the city maintained in FY2025 `[verified]` that is at most about $10,000 a lane-mile a
year, and only if all of it went to streets `[inference]`. The instrument node holds the Texas
Constitution's cap of $2.50 per $100 and the City Charter's $1.90, debt service included
`[verified]`. The residential volume rate node says the typical residential customer was billed
10.09 CCF a month for water over the last three years and 6.00 CCF a month for sewer volumes, the
latter each customer's December to February water use, which the report reads as indoor use
`[verified]`. The service charge node says the utility targets water revenue "30 percent fixed to
70 percent variable" `[verified]`, and the instrument node that this is the target and not the
split achieved. The pack exports the rate, the blocks and the service charge by meter size, each
as a line with its unit, year and source, and none of these figures.

## What the engine asks

1. **The design points as a field of the line.** Would the corpus export, on each revenue-rate
   line, the design points its source prints beside the rate, each as a keyed value with its
   unit, its year, its tier and the span it rests on? On the ad-valorem line: the general
   operating and debt service parts of the rate, the PAYGo portion and the Charter's cap, each
   in dollars per $100 of assessed value, and the lane-miles maintained that the portion's
   ceiling is spread over; on the residential volume line: the billed average, 10.09 CCF a
   month, and the billed winter volume, 6.00 CCF a month; on the service charge line: the fixed
   revenue target, 30 percent. The engine would read each from the pack where it now reads it
   around the pack, and the entry that stands in for each would be deleted.

The engine's half is done. From city-engine `ca8bf504` a revenue line may carry `design_points`,
a list of one or more, each with a `key` as the source names the figure, a `value` of 0 or more, a
`unit`, its `tier` and its `source`; the schema is `schema/engine-pack.schema.json`,
`$defs/designPoint`, and the contract [docs/corpus-contract.md](../../../docs/corpus-contract.md). The unit
is the line's own (`USD/100 USD` for the rate's parts, the portion and the cap; `CCF` is not a
rate's unit, so a volume point on the volume line is in `CCF`), a listed unit such as `CCF` or
`lane-mi`, or dated money such as `USD2025/lane-mi`; a point whose unit carries no year may give
one as `year`, `FY2025` or `2025`, and a point in a rate's unit must be in the line's. A point's
tier is its own, so the portion's `[inference]` reading for FY2025 may sit beside the split's
`[verified]` on one line, and its source may be another node than the line's, as the Charter's
cap is the instrument node's. Nothing a point carries is a rate; the pack's loader refuses a
duplicate key, a negative value, a rate unit other than the line's and a year given twice. Where
`engine-pack.py` builds a line it would add the list from the node's own fields; which fields of
the rate nodes hold these figures as values rather than prose is the corpus's to decide, and a
figure printed with thousands separators keeps its span rule.

The engine's side of the exchange is wired. From `e6ba169b` the binding refuses a gameplay default
read around the pack the day any line carries a design point whose source is the default's node,
naming the keys carried and the entry to delete, so the pack cannot carry a figure while the
engine still stands in for it; the corpus fills the field, the engine re-pins, deletes the entry
and reads the point by its key.

What the field would close: the six comparator defaults the engine reads around the pack from
these nodes, `property-tax-rate-split`, `property-tax-rate-cap`, `street-paygo-rate`,
`street-paygo-per-lane-mile`, `water-indoor-use-per-account` and `water-fixed-revenue-share`,
and the one it plays by, `water-use-per-account`, the 10.09 CCF every account is billed; with
them the comparator halves of the outstanding draft's items 8, 9 and 10, the debt service
draft's question 3 and the revenue draft's question 5. What it would not close: a rate at which
the city borrows, a term and a debt stock (the debt service draft's questions 1, 2 and 4), what
the portion spent on streets in a year (the revenue draft's question 6), how a master-metered
building is billed (its question 8) and ENR's 2023 to 2025 averages (item 11). Those are claims
the corpus does not hold; these are fields it lacks. The seventh budget comparator,
`quarterly-index-year`, has no gap in the pack and asks nothing: the NHCCI is exported as
printed and which mean of quarters stands for a year is the reader's step, by the corpus's own
`price-index-class` decision.

## Engine evidence

Read together at city-engine `bb72f4ab`, the four probes that print the comparators,
`debt-service-probe`, `street-revenue-probe`, `price-index-probe` and `water-bill-probe`, put
the game's city on the same side of every one. With the ring built and open its debt service,
the whole surplus, is 107.5% of its property tax levy a year and 0.7232 per $100 of its taxable
base, where Fort Worth's debt service rate is 0.1475 of its 0.6725, 21.9% of the rate; spending
and service together would take 0.85 per $100 against the Charter's 1.90. Its street improvements
take 0.1090 per $100 as founded and 0.0769 with the ring open against the portion's 0.0725, and
22.5 and 11.1 thousand 2025 dollars a lane-mile against the ceiling's 10. Its service charge is
34.0% of the water bill against the 30 percent target. Carried by the NHCCI rather than CPI-U the
ring's charge would be 30.2% above the 14,172.7 thousand the game books. The three levy
comparators have one cause in common: a capital programme sized for the map, one ring of
arterials at 14,172.7 thousand, which is 4.9 years of the whole levy, repaid with the whole
surplus and no term, over the base of a city of 1,560 dwellings. The fixed share sits above the
target because every account is billed the average and the average lies low in the blocks, and
the index comparator measures the series, not the city. None of the seven asks the engine to
change a rule; each asks the corpus for the figure as a field. These figures are evidence about
the engine, never about cities.
