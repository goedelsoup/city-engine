---
name: "Draft open question on exporting the residual land value pro forma"
description: The engine's draft open question for urban-land-markets on exporting the residual land value pro forma with its developer profit band, holding a value of new floor over its cost, fees and the landowner's premium, and saying how the formulation discounts.
type: document
location:
  - kind: file
    value: docs/open-questions/urban-land-markets-pro-forma-export.md
---

Read at its first commit, a96e7a58. It says urban-land-markets' pack at ea0ecdb4 exports only
Ciccone and Hall's model, though the pro forma and its five parameter nodes were in the corpus
then. It says the model node holds its formulation as inference, the developer profit node gives
15–20% of gross development value as verified with no central value, the nodes for GDV,
construction cost, finance rate and build period hold their values open, and no node gives
professional fees, existing-use value or the landowner's premium. It asks four things: whether
the corpus would export the model and the profit band; whether it would hold a value of new
floor over its cost, for running the model where prices are known only as ratios; whether it
would hold fees and the premium; and when within the build period costs fall and how the
discounting compounds. Its engine evidence is the pro-forma-probe example at 827eb46f. Its
status is open.

At 27223efe it adds whether the corpus would hold how much floor a paying block gains, at the
scale of a block, with engine evidence from the development-probe example at b9d66286.

Re-read at 04c2a353. Its status now says it is answered in part at urban-land-markets adfab44c:
the profit, fees and landowner's premium are exported as prescribed bands, practice spreads
costs evenly by month, and the value over cost as a parameter, GDV, construction cost,
existing-use value and how fast a block adds floor stay open.
