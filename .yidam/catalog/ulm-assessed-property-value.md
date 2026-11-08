---
name: urban-land-markets' assessed property value measure
description: urban-land-markets' market-measure node for the value a tax appraiser assigns a whole property, what it says of Texas appraisal at market value and of the figures kept apart from it, read in the sibling corpus at the engine's pin.
type: dataset
location:
  - kind: file
    value: ../urban-land-markets/.yidam/corpus/market-measure/assessed-property-value.yml
---

Read at urban-land-markets 20294f3e, the engine's pin, with `git show`, and nothing written. The
node says "In Texas every property is appraised at market value as of January 1, except as
otherwise provided by law" and that the Tarrant Appraisal District "values residential property
mainly from sales", tagged verified, and "So the district's market value is an estimate of a
sale price, held for every parcel and not only for those that sold", tagged inference. It keeps
market value, appraised value and net taxable value apart, saying "a Texas homestead's appraised
value may rise by at most 10% a year, and a circuit-breaker property's by 20%", tagged verified.
It says "Texas statute sets that ratio at one. The gap comes from caps and exemptions", tagged
inference. It also says a 2025 roll states 2024 prices. The pack at that commit carries values
by key and none of these lines, so the engine reads them here.
