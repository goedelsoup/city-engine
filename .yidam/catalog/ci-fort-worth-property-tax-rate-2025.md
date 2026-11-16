---
name: civic-infrastructure's Fort Worth 2025 property tax rate node
description: civic-infrastructure's revenue-rate node for Fort Worth's fiscal 2025 property tax rate per $100 of assessed value, read in the sibling corpus at the engine's pin, for its split into general operating and debt service, which the engine pack carries only as a note on the one rate.
type: document
location:
  - kind: file
    value: ../civic-infrastructure/.yidam/corpus/revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml
    description: the revenue-rate node
---

Read at civic-infrastructure 9db9476c, the engine's pin, with `git show`, and nothing written.
The node holds, as verified, that "The property tax rate levied in fiscal year 2025 was $0.6725
per $100 of valuation" from the city's ACFR 2025 p. 50, and that "Table 6 splits it for the
fiscal year ended September 30, 2025 into $0.5250 for general operating and $0.1475 for debt
service (p. 199)". It infers that Table 16's 0.5225 and 0.1475 under "2025" are FY2026's rate
read as a tax year, and holds as verified that for FY2026 the rate was cut to $0.6700, not held
as a node. It holds, as verified, that "the portion of the tax rate dedicated to PAYGo remained at
7.25 cents ($0.0725 per $100 of assessed value) to continue providing funding for street
maintenance and other capital needs" in FY2026, infers from "remained" that it was 7.25 cents in
FY2025 too, and reads that at the FY2025 taxable value of $121.9 billion as about $88 million a
year, at most about $10,000 a lane-mile over 8,622 lane-miles; what share goes to streets is
[open] there. It holds that the rate "is per $100 of assessed value, a stock, and yields a flow
only when multiplied by a taxable base", and that how a street or a main is capitalized into that
base is urban-land-markets' question. Its per_unit property reads "$100 of taxable assessed
valuation, per fiscal year ($0.5250 general operating + $0.1475 debt service)". It is rate-of
revenue-instrument/fort-worth-property-tax.yml and measured-in jurisdiction/fort-worth.yml, and
cites the ACFR 2025 and the FY2023 budget. The pack copied at packs/civic-infrastructure.json
exports the node as one ad-valorem revenue of 0.6725 USD/100 USD whose source note reads
"$0.5250 general operating and $0.1475 debt service. The 7.25-cent PAYGo portion is not carried
as a line." Its figures are civic-infrastructure's claims; this corpus cites them only for what
the engine reads around the pack.

Re-read at the same pin for the streets' share, at city-engine 387c9d91. The node also holds, as
verified, "the portion of the tax rate dedicated to PAYGo remained at 7.25 cents ($0.0725 per
$100 of assessed value) to continue providing funding for street maintenance and other capital
needs" in FY2026 (p. 18), and as inference from "remained" that it was 7.25 cents in FY2025; as
inference, that at FY2025's taxable value of $121.9 billion the portion is about $88 million a
year before collection losses, and spread over the 8,622 lane-miles the city maintained in FY2025
(Table 30, p. 239, verified) "at most about $10,000 a lane-mile a year, and only if all of it went
to streets, which the ACFR does not say"; as open, what share goes to streets; and as verified,
that in FY2023 the General Fund transferred $48,903,276 to the General Capital Fund as PAYGo and
the capital appropriation carried Contract Street Maintenance at $25,980,460, FY2023 dollars
under a 71.25-cent rate, the street line drawing on the transfer at inference. Its rate_basis
says the portion is stated for FY2026 and read back to FY2025 at inference. The engine reads the
portion and the ceiling around the pack; the FY2023 figures it does not read.
