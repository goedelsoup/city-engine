---
pin: d8b44cf7e4e90b193cee8880ebf5b68376cd9c4e
status: open
---
# Prompt for civic-infrastructure: how a city borrows, and what its debt service takes

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `9db9476`, the engine's pin: its
`revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml`,
`revenue-instrument/fort-worth-property-tax.yml` and the pack, which exports the fiscal 2025
rate of $0.6725 per $100 of assessed value as one ad-valorem revenue and nothing on borrowing.
**Status:** drafted at city-engine `60d4cc01`; its engine evidence re-read with the ring open at
city-engine `9c308378`. Question 3 is gathered with its kin into
[civic-infrastructure-rate-design-points.md](rate-design-points.md), one field
for every design point the rate nodes hold. Not yet carried over.

**Re-read** at civic-infrastructure `d8b44cf`, its main, in city-engine's asks-refresh Assessment:
since `9db9476` the corpus has a compute and a regen and no node or pack line moved, so every
question here stands as drafted. Not yet carried over.

**Re-read** at civic-infrastructure `6024615`, the engine's re-pin, in city-engine's
repin-civic-infrastructure Extraction. Questions 1 and 3 are answered there: the ad-valorem line
carries the general-obligation coupons, 2% to 5% and the 2025 series at 5% `[verified]`, and a
20-year term `[inference]`, and the split and the Charter cap as design points, which the engine
reads from city-engine `2691ed98` in place of its two defaults. The instrument node now holds
the debt stock and its maturity schedules, and the §1331.051 limit, for questions 2 and 4, but
the pack carries none of them for want of a unit for a stock of money. The engine's answer to
the corpus's draft on that unit is [money-stock-unit.md](money-stock-unit.md). Questions 2 and 4
wait on it, so this stays open.

---

## What the corpus already says

The rate node splits the $0.6725 for the fiscal year ended September 30, 2025 into $0.5250 for
general operating and $0.1475 for debt service, from Table 6 of the city's ACFR, at `[verified]`,
and notes a 7.25-cent pay-as-you-go portion of the operating rate; the instrument node holds the
Texas Constitution's cap of $2.50 per $100 and the City Charter's $1.90, debt service included,
and an expected yield for fiscal 2026 of about $638 million from the O&M rate and about $180
million from the debt-service rate. The pack carries the whole rate as one value, with the split
in a note on its source, and no rate at which the city borrows, no term over which it repays, no
debt stock, and no limit on what it may owe. The outstanding prompt's item 10 names the gap.

## What the engine asks

1. **An interest rate and a term.** The engine's ledger borrows what its carried balance falls
   short of at 4% a budget year and repays it with its whole surplus, both gameplay defaults.
   Does the ACFR, or a bond official statement the corpus would hold, give the coupon or true
   interest cost of the city's general-obligation debt and the term it is issued for? If so,
   could the pack export them beside the rate, with their source and tier?
2. **The debt stock the rate services.** The $0.1475 raises about $180 million a year. What
   principal does it service, and over how many years? Outstanding general-obligation debt and
   its maturity schedule would let the engine read the share of the levy that goes to debt as
   a schedule rather than a residual.
3. **The split as lines.** The pack holds the split in a note. If the schema's revenues section
   carried the operating and debt-service rates as two values of one instrument, the engine
   would read them from the pack and delete the two defaults it reads around it
   (`property-tax-rate-split`, `property-tax-rate-cap`), which the binding refuses the day the
   pack carries more than one ad-valorem rate.
4. **A limit.** The Charter caps the rate, not the debt. Does Texas law or the Charter cap what
   the city may owe, as a share of assessed value or of revenue? The engine's limit of five
   budget years' takings is a gameplay default beside nothing.

## Engine evidence

The `debt-service-probe` example at `9c308378`, for the starter city with the ring round the
grid built at once on an empty ledger that borrows and its works run until they open; thousands
of 2025 dollars carried by CPI-U:

- Founded and with the ring open, the city takes 3,629.6 a year carried, 2,871.9 of it the
  property tax levy, and spends 541.4, so 3,088.2 a year goes to the debt.
- At 4% the ring's 14,172.7 is paid down in 5.06 budget years. Each closed year's debt service
  is the whole 3,088.2, 107.5% of the levy, 0.7232 per $100 of the taxable base beside Fort
  Worth's 0.1475; spending and service together would take 0.8499 per $100, under the Charter's
  1.90. Interest over the run is 1,449.4 at 4%, nothing at 0%, 3,302.8 at 8%.
- Serviced at Fort Worth's share of the levy instead, 629.9 a year, the ring would take 58.7
  budget years at 4% and 22.5 at no interest. The engine holds no such schedule; that is
  arithmetic beside the ledger, not a run of it.

At `60d4cc01` the probe read the budget straight after the build, before any frame ran, which is
the works' state: the ring not yet laid and each street it meets a lane narrower each way. It then
took 3,628.9 and spent 531.5, paid the ring off in 5.05 budget years with 1,444.4 of interest, and
its debt service was 107.9% of the levy, 0.7255 per $100; the ring would have taken 58.8 budget
years at Fort Worth's share. Nothing above moved by as much as half a percent.

This is evidence about the engine, never about cities, and is not written to civic-infrastructure.
