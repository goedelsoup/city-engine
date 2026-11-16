---
name: "Draft open question on how a city borrows and what its debt service takes"
description: The engine's draft open question for civic-infrastructure on an interest rate and term for the city's debt, the debt stock Fort Worth's $0.1475 services, the rate split as pack lines and any limit on what a city may owe.
type: document
location:
  - kind: file
    value: docs/open-questions/civic-infrastructure-debt-service.md
---

Read at its first commit, 8b46d5db. It says civic-infrastructure at 9db9476 holds, at
verified, the fiscal 2025 rate's split into $0.5250 general operating and $0.1475 debt service,
the Constitution's $2.50 and the Charter's $1.90 cap on the rate, and an expected FY2026 yield
of about $180 million from the debt-service rate, while the pack carries the whole rate as one
value with the split in a note, and holds no rate at which the city borrows, no term, no debt
stock and no limit on what it may owe. It asks the corpus for the coupon or true interest cost
and term of the city's general-obligation debt, for the principal and maturity schedule the
$0.1475 services, for the split as two values of one instrument in the pack so the engine can
delete the two defaults it reads around it, and whether Texas law or the Charter caps the debt
itself. Its engine evidence is the debt-service probe at 60d4cc01: with the ring built the city's
whole-surplus repayment is 107.9% of the levy a year, 0.7255 per $100 against Fort Worth's
0.1475, spending and service together 0.85 per $100 under the 1.90 cap, and at Fort Worth's share
of the levy the ring would take 58.8 budget years at 4%. city-engine wrote nothing to
civic-infrastructure; its status says it is drafted and not yet carried over.

Re-read at 1a0bb0e6. Its status says the engine evidence was re-read with the ring open at
city-engine 9c308378, and the evidence section now carries that read: 3,629.6 taken, 2,871.9 the
levy, 541.4 spent, 3,088.2 to the debt, 5.06 budget years at 4% with 1,449.4 of interest, 107.5%
of the levy and 0.7232 per $100 beside Fort Worth's 0.1475, 0.8499 under the 1.90 cap, 58.7
budget years at Fort Worth's share; the works' figures it read at 60d4cc01 stand beside it with
the note that nothing moved by as much as half a percent. The questions are unchanged.
