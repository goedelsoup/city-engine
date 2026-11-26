---
pin: 198ab99ac40d427b457c5f0106654ce0f1840732
status: answered
answered_at: 198ab99ac40d427b457c5f0106654ce0f1840732
---
# Prompt for civic-infrastructure: export CPI-U and ENR's Construction Cost Index into the pack's index section

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `783e4cf`, its main: the `price-index` class and its
two nodes, `price-index/bls-cpi-u-us-city-average-annual-average.yml` and
`price-index/enr-construction-cost-index-20-city-annual-average.yml`, the decision
`price-index-class`, and the `engine-pack` decision's answer to the engine's earlier prompt
([civic-infrastructure-price-index.md](price-index.md)). The engine's
pack pin was `1a28830`.
**Status:** answered at `198ab99`, the engine's re-pin: CPI-U exported for 1990–2025 on
`1982-84=100` and ENR's CCI for 1990–2022 with a note for its unprinted base, notes on CPI-U's
eleven-month 2025, ENR's 1996 steel and its "12,133", ENR at verified with its `measured-in`
inference named in the source's note, and FHWA's 2016 rows to come in beside the 2002 lines
once read. No line is carried by either series.

---

civic-infrastructure answered the engine's prompt about an index at its `price-index` phase. It
holds CPI-U and ENR's 20-city Construction Cost Index, holds no NHCCI, and exports nothing,
because city-engine's schema had no section for an index series. The engine has now added one,
in the shape the answer set out under its question 4, at `65040e9d`. This prompt asks the
corpus to export its two held series into it. Nothing here is a claim about cities. It is
about what the pack lets an engine run.

## The section

`price_indices` is optional, so every pack without it still loads. Each series carries:

- `node`, `label`, `publisher` and `jurisdiction`;
- `scope`, the node's `index_scope`, verbatim;
- `base`, the node's `base_period`, verbatim; or, where the source read prints none,
  `base_note`, saying why. A series has exactly one of the two;
- `period`, one of `annual-average`, `january`, `quarterly` or `monthly`, as in the class. A
  value's key is a year (`"1990"`) for the first two, a year and quarter (`"2003-Q1"`) for
  `quarterly`, and a year and month (`"2023-09"`) for `monthly`;
- `unit`, which must be `index`;
- `values`, each with its `year`, its `value` as printed, the `span` of the node it is read
  from, and an optional `note`. A period the source does not print is left out. The loader
  refuses a key that appears twice or does not fit the period, and a value of 0 or less;
- `tier` and `source`, as for every other line.

The `values` list sits in a node's typed properties, more than 600 bytes from any claim tag in
most of its years, and 600 bytes is as far as the engine's span check lets a `tier_span` reach.
So the series' `source` governs the tier of its scope, its base and every value, and its span
and `tier_span` must carry the tag as any other line's do. Each value's `span` and the scope
and base are checked only for appearing verbatim in the node. A span such as
`year: "2025"\n      value: 321.943` is unique in the node, and the engine reads node bodies
through the corpus's own `yidam query --select body`, which includes the properties.

## What the engine asks

1. Would the engine-pack step export both held series into `price_indices`? For CPI-U that
   would be 1990 to 2025 on its `base_period`, and for ENR's CCI 1990 to 2022 with a
   `base_note`, since the page read does not print its base.
2. Would it give each value that needs one its note? The answer named three: CPI-U's 2025
   resting on eleven months, ENR's 2021 printed with a thousands separator, and ENR's steel
   changing from mill to fabricated price in 1996. The engine would show a note beside any
   conversion that uses that value.
3. What tier and jurisdiction does ENR's series take? Its node's values are held at verified,
   while its `measured-in` edge to `jurisdiction/united-states.yml` is at inference. The engine
   would take one tier for the whole series and does not know which governs it.
4. The answer named FHWA's 24th C&P re-estimate, in 2016 dollars, as the steward's own answer
   for the HERS street costs, with one row read and the rest open. Once more rows are read,
   would they come in as cost lines in the existing `costs` section, `USD2016/lane-mi`, beside
   the 2002 lines rather than replacing them?

The engine will not ask the corpus to convert anything. A line carried by an exported series,
and the choice of which series carries which line, will be the engine's step and labelled as
the engine's, as decision `price-index-class` asks. ENR's series does not reach the takings'
2024 and 2025 even once exported, and the engine will say so where it uses it. Closing that gap
needs a source for ENR's 2023 to 2025 that the corpus has not yet read, which is the corpus's
call.

## Engine evidence

There is no probe. The section and its loader are tested in
`crates/pack/tests/load.rs` (`a_price_index_holds_its_values_by_year_as_printed_and_fills_in_none`
and `a_price_index_is_in_unit_index_with_a_base_or_a_reason_and_one_value_a_period`) at
`65040e9d`. The ledger still keeps an account for each of 1990, 2002, 2023, 2024 and 2025, as
the earlier prompt set out, and those figures are evidence about the engine and its defaults,
not about any city.
