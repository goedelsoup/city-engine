---
name: "Draft open question asking civic-infrastructure to export its price index series"
description: The engine's draft open question asking civic-infrastructure to export CPI-U and ENR's Construction Cost Index into the pack schema's new price index section, with a note on each value that needs one, a tier for ENR's series, and FHWA's 2016 urban street costs as cost lines.
type: document
location:
  - kind: file
    value: docs/open-questions/civic-infrastructure-price-index-export.md
---

Read at its first commit, 94f7742a. It says civic-infrastructure at 783e4cf holds CPI-U and ENR's 20-city
Construction Cost Index in a price-index class, holds no NHCCI, and exports nothing because the
schema had no section for an index series, and that the engine added one at 65040e9d in the shape
the corpus's answer set out. It describes the section: a series' node, publisher, scope and base
verbatim or a note on why there is no base, a period of annual-average, january, quarterly or
monthly, unit index, and its values by year, quarter or month as printed, each with its span and
an optional note, a period the source does not print left out. It says the values sit more than
600 bytes from any claim tag, so the series' source governs their tier and each value's span is
checked only for appearing verbatim. It asks four things: whether the pack would export CPI-U for
1990 to 2025 and ENR's CCI for 1990 to 2022 with a note in place of its base; whether each value
that needs one gets its note, naming CPI-U's 2025 on eleven months, ENR's 2021 thousands
separator and ENR's steel changing in 1996; what tier and jurisdiction ENR's series takes, its
values being held at verified and its measured-in edge at inference; and whether FHWA's 24th C&P
urban costs, once read, would come in as USD2016/lane-mi cost lines beside the 2002 ones. It says
any line carried by an exported series is the engine's step, labelled as such, and that ENR's
series does not reach 2024 or 2025. Its engine evidence is the pack crate's two tests at 65040e9d.
Its status is open.

Re-read at 8b9123cd. Its status now says it is answered at 198ab99, the
engine's re-pin: CPI-U exported for 1990 to 2025 on 1982-84=100 and ENR's CCI for 1990 to 2022
with a note for its unprinted base, notes on CPI-U's eleven-month 2025, ENR's 1996 steel and its
"12,133", ENR at verified with its measured-in inference named in the source's note, and FHWA's
2016 rows to come in beside the 2002 lines once read, no line carried by either series.
