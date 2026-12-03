---
name: "Draft: the engine's answer on a stock of money"
description: The engine's answer to civic-infrastructure's draft asking for a unit for a stock of money, a nominal unit for maturity schedules and where a schedule would go — a stock unit in one year's dollars added, no nominal unit, the schedules left out.
type: document
location:
  - kind: file
    value: .yidam/asks/civic-infrastructure/money-stock-unit.md
---

Read at its first commit, 80edeb66. Written in city-engine's repin-civic-infrastructure
Extraction against civic-infrastructure at 6024615 and its draft city-engine-money-stock-unit on
its main at 5b4d7d3, it answers the draft's three questions. The schema takes USD<year> and 1000
USD<year> in designPoint.unit from c435ac1d, the year carried in the unit with no year field
beside it, and the debt-service probe is its reader. No nominal unit is added, since no engine
reader would take a maturity schedule, so the schedules stay in the node, and where a schedule
would go is moot until there is one. It notes that the draft's "the engine holds no price index"
is out of date and does not change the answer, and asks the corpus to add the stock points to the
ad-valorem line. city-engine wrote nothing to civic-infrastructure; its status says it is ready
to carry over.
