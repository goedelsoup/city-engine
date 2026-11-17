---
name: "Draft prompt: what the engine still runs on its own defaults against civic-infrastructure"
description: The engine's gathering draft for civic-infrastructure, listing each gap a gameplay default stands in for, by streets, water, revenue and transformers, refreshed as items are answered or re-read.
type: document
location:
  - kind: file
    value: docs/open-questions/civic-infrastructure-outstanding.md
---

Read at 24eae259, where it is refreshed at city-engine 090aae9e against the pin 9db9476 and the
corpus's main at d8b44cf. It holds fourteen numbered items under Streets, Water, Revenue and
Transformers, each naming the gameplay default that stands in for an answer, and drops items
answered. Item 11, on the price indices, says the pack exports three series, ENR's ending at 2022
and the NHCCI quarterly from 2003 Q1 to 2025 Q2 with no annual value, no 2002 and no whole 2025,
so no construction series carries the ledger's 2002 and 2021 street dollars to 2025, and no
source read settles an index for the water rates or the property tax. Until 24eae259 it asked for
an annual NHCCI or the corpus's word on averaging its quarters; it now says that word is in the
corpus's price-index-class decision and the NHCCI node, the corpus computing no year and leaving
which quarter or mean stands for one to the reader, that the engine takes the step from 090aae9e
as a gameplay default labelled its own, quarterly-index-year, the mean of the printed quarters,
and gives the price index probe's reading of the three series beside each other. It asks nothing
of the corpus for the NHCCI, and names ENR's 2023, 2024 and 2025 annual averages, held open in
its node for want of a source read, as what would let a construction series reach the takings'
years. It leaves to the reader, and says the engine has not chosen, whether a highway index
carries a city street's cost. Items 9 and 10 hold the streets' share and the borrowing gaps as
the revenue and debt service drafts left them.

Re-read at d1aa0376. Its status now says it is refreshed at city-engine a0ef8b93. Item 8 keeps
water use by dwelling type open and adds that from a0ef8b93 the engine reads the billed winter
volume, 6.00 CCF, and the utility's 30 percent fixed revenue target around the pack as
comparators, water-indoor-use-per-account and water-fixed-revenue-share, that the water bill
probe sets the game's bill beside them and sweeps the pack's meter sizes for a block billed as one
master-metered account, since which dwellings are so billed, and on what class, the service
charge node holds open, and that the revenue draft's question 8 asks for that. The other items
are unchanged.

Re-read at 3dd96de1. The status adds that items 1 and 3 are refreshed at 8ba96f4c. Item 1 says
the engine reads the six thicknesses around the pack from that commit, each its node's figure
in inches at verified, for a probe and nothing in play, the binding refusing them the day the
HERS set carries a df_ parameter, and that the HERS node's open reading of D_f does not hold the
engine's reading up. Item 3 no longer asks whether a street is rebuilt thicker: the HERS node
answers it at verified, every improvement raising SN to at least NEWSNC1 + NEWSNC2 · D_f by the
forecast ESALs, so under HERS a street is thickened at its first improvement and never designed
again as such. It gives the engine's reading of the rule beside its own, the floor 4.5 or 5.25
standing 1.4 to 2.1 above every designed structural number and a raised street's 146 to 423
years against the engine's 14 to 16, and asks two things: whether HERS's step holds for a city
street designed by the AASHTO equation for its own ESALs, Table 4-9's floor being built for a
national section's forecast; and whether a reading of when a street is designed again, SUDAS's
analysis period or another, could sit beside Y and G in the design-ESAL node, with a growth
factor for the 15-year life at a stated rate, the engine's own regional growth giving 1.0708.

Re-read at 0b082d7d. The status adds "item 1 again at c06c2a4a, its engine half done". Item 1
now says the inch is the one reason the pin's omissions file gives, that the schema holds in
from 7f56928c and the binding reads the six from the HERS set as df_flexible_<band>_esal from
c06c2a4a, the whole table in inches, refusing the defaults beside them, and that what remains is
the corpus's, an "in" entry in its generator's UNITS table and a regenerated pack, pointing at
the thickness draft; the rest of the item is unchanged.

Re-read at 5c527a8e. The status adds item 3's subgrade at 3a74251f, the psi in the schema and
the binding ready to pick a modulus from the pack. Item 3's subgrade sentence names the two
baseline soils, 7,500 psi silty clay and 3,800 psi soft clay, out of the pack at 9db9476 for want
of a psi unit the schema holds from 00053a55, and says the engine reads its entry in psi from
3a74251f and must name one of the two the day the pack carries them, pointing at the thickness
draft's ask 2; the rest of the item is unchanged.

Re-read at 25d98fed. The status adds item 5 measured at ded961a6, the truck-factor probe reading
the pack's eight sets against the game. Item 5 keeps its three sentences and adds the probe's
reading: heavy vehicles carry 98 to 99.8 percent of the city's ESALs, so a car's factor moves them
under 1 percent and a SUDAS mix could take NHI's light vehicle; the dwelling mix weighs NHI's
classes 5 and 9 to 0.519, beside SUDAS Type A's 0.492 and half the default's 1.09, and classes 6
and 9 to 1.263; "Which factor the heavy vehicle takes is the engine's choice, not the corpus's",
and what the corpus could add is Table 5F-1.06's class-by-class rows, pointing at the new truck
mix draft.

Re-read at 485a8861. The status adds item 6 measured at a182fbff, the water break set probe
reading both sets and the held fits by material against the game's mains. Item 6 gains the five
comparator defaults by name and the probe's reading, every held starting rate above the game's
0.02 and every held a below the exported range, 85 to 145 years to the level under the fits
against 26 to 72 under the range, the level 161 breaks per hundred miles a year beside the 11
the corpus holds as a target, pointing at the new main break rates draft. The shamir-howard-fit
bullet under the re-pin says the engine reads the fit and the held fits against its mains at
a182fbff, nothing applied.

Re-read at 3267178f. The status adds item 7 measured at 392d5e9a, the main cost probe pricing
the renewal under every exported line. Item 7 gains the probe's reading, Lubbock's new-main
charges carrying to 0.13 to 0.42 of the game's 350 a foot, Fort Worth's bands one to 2.6 times
it, Philadelphia's 2018 distribution rate 1.15 by CPI-U and 1.60 by the NHCCI, the 1982 relays
carried by nothing, and that every node holds a cost component the engine's schema has no field
for, pointing at the new main costs draft.

Re-read at b8104617. The status line adds 10ed2314, the cost line's component in the schema and
the binding refusing a line named by node that carries another part. Item 7 now says the
engine's cost line carries a field for the component from 10ed2314, empty until the corpus
exports it, that the binding refuses the replacement line the day it carries any part but
renewal, and that the main costs draft is ready to carry over.