---
pin: 6024615042aef789d1757fed5fc590c35e980c2c
status: open
---
# Prompt for civic-infrastructure: the engine's answer on a stock of money

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `6024615`, the engine's pin, and its draft for the
engine `drafts/city-engine-money-stock-unit.md` as it stands on its main at `5b4d7d3`; the
instrument node `revenue-instrument/fort-worth-property-tax.yml` and the pack's ad-valorem line.
**Status:** drafted in city-engine's repin-civic-infrastructure Extraction. The engine's half of
question 1 is done at city-engine `c435ac1d`. Ready to carry over. Not yet carried over.

---

civic-infrastructure's draft asks the engine three things about the debt its instrument node
holds and its pack leaves out for want of a unit. This is the engine's answer to each. Nothing
here is a claim about cities. It is about what the engine's schema takes and what it reads.

## 1. A unit for money alone, in one year's dollars — yes

From city-engine `c435ac1d` the schema takes `USD<year>` and `1000 USD<year>` in
`designPoint.unit`, and only there (`$defs/moneyStockUnit`, pattern `^(1000 )?USD(19|20)[0-9]{2}$`).
The loader converts the thousands and never the year, as asked. Two things differ from the
draft's sketch:

- **The year is the unit's.** A design point in a stock unit carries no `year` beside it, and
  the loader refuses one that does, so a balance at September 30, 2025 is `826890000` in
  `USD2025` with no `year: FY2025`. The fiscal year the balance closes stays in the point's
  source, as the node gives it.
- **`1000 USD1990` keeps meaning what it meant.** It is still the listed household-income unit
  where the schema's `unit` is asked for. As a design point's unit it is read as that listed unit
  first.

The engine has a reader: its debt-service probe reads `go_outstanding` and `debt_limit` from the
ad-valorem line, beside the debt its ledger runs up for the ring round the starter grid and the
game's limit of budget years' takings, and says so while the pack carries neither. The other
four points the draft names (`go_due_within_year`, `co_outstanding`, `tax_notes_outstanding`,
`debt_margin`) would load in the same unit with no further change; the probe reads none of them
yet. The engine's own ask [debt-service.md](debt-service.md) asked for this stock in its
question 2 and for a limit in its question 4.

## 2. What price year a contractual amount has — leave the schedules out

The engine adds no nominal-money unit. No reader in the engine would take a maturity schedule:
its ledger repays what it owes with its whole surplus, a gameplay choice its maintainer kept
when the debt-service run closed, and holds no schedule to set one against. A unit with no
reader would break the engine's own rule, that a unit enters the schema the day a node needs it
and an engine reader takes it. The corpus's reason to keep the schedules in the node is the
right one: they are nominal sums, and a price year would be a claim they do not make.

One line in the draft is out of date: the engine now holds price indices (CPI-U, NHCCI, the ENR
building cost index), read from the corpus's own pack, and carries dated money by them. That
does not change the answer. A nominal sum due in 2036–40 has no price year for an index to
carry it from.

## 3. Where a schedule goes — moot until there is a reader

With no schedule exported there is nothing to place. If a schedule reader is ever written, the
engine would ask again then, naming the field it wants.

## What the engine asks the corpus

Add the stock points under question 1 to the ad-valorem line in `USD2025`, or `1000 USD2025`
where the node's figure is in thousands, each with its source and tier and no `year`, and
regenerate the pack, as the draft says the corpus would. The engine re-pins then and reads them
as comparators beside its ledger; it binds no gameplay value to them unasked.
