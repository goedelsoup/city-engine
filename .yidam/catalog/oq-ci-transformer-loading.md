---
name: "Draft open question on transformer loading and water main break rates"
description: The engine's draft open question for civic-infrastructure on what IEEE C57.91's hot-spot temperature needs and on Shamir and Howard's starting break rate, for the pack.
type: document
location:
  - kind: file
    value: docs/open-questions/civic-infrastructure-transformer-loading.md
---

Read at its first commit, 899aa51. It says civic-infrastructure at d2fbe7e2 exports C57.91's B,
L_normal, m, n and θ_H,ref but holds none of the rated top-oil and hot-spot rises, the loss ratio R,
the time constants or an ambient temperature, that DOE's initial peak loading is held and not
exported, and that the step from aging to failure is [open] there. It says the pack exports
Shamir and Howard's a as the range 0.05 to 0.15 a year and no N(t0), while the corpus holds fits
whose N0 runs 0.054 to 0.116 breaks a km a year and whose a runs 0.037 to 0.079. It asks the pack
to export the thermal inputs, a load and N(t0) by material, and the corpus to hold an
aging-to-failure link. Its engine evidence is the `water-break-probe` example at 6c749e3, whose
24 mains break about 300 times as often at year 50 as at founding. city-engine wrote nothing to
civic-infrastructure; its status says it is drafted and not yet carried over.

Re-read at faa97a3. Its status now says it is answered in part at civic-infrastructure 347d678:
the rated top-oil rise and winding time constant at [verified], the hot-spot rise and R at
[inference], and L_normal's 30 °C reference ambient, while the oil time constant stays [open], so
"θ_H can be run only with a τ_TO supplied from outside the corpus", an ambient series and a load
shape stay unheld, DOE's peak loading stays held and not exported, aging to failure stays [open],
and N(t0) stays out "for want of a per-length-per-year unit".

Re-read at e655e7a. A follow-up records that from f039593 the game runs C57.91 at a steady 0.85
of rating, a gameplay default, so no time constant enters. A sixth question asks the pack to
export DOE's initial peak loading as a distribution with its growth, whether the corpus holds a
representative residential peak given measured peaks with a mode of 0.46, and an hourly load
shape and the oil time constant or C57.91's Eqs. 14–15. Its new evidence is the
`transformer-aging-probe` example at f039593, where the 24 transformers consume one normal life in
96 to 104 years and the load, not R, sets that span.

Read at commit 244aca2. Its status adds that civic-infrastructure at d43dee8 exports the oil time
constant for 5–175 kVA units as a range of 181 to 332 minutes, maps N(t0)'s unit but keeps it out
for its open standing, keeps DOE's initial peak loading out for want of a triangular kind and a
printed apex, and holds that θ_H can be run at a steady or stepped load while the hourly ambient
and the load shape stay open. From the re-pin the engine pins the range and does not use it.

Re-read at 86ca5180. A follow-up records that from bc49fce0 the game sums the units its
transformers lose a year beside the pack's sign that peak-load aging raises SAIDI. A seventh
question asks the corpus for how long an outage from a lost residential unit lasts and how many
customers one serves, and what share of its insulation life a unit has spent when it fails. Its
new evidence is the `transformer-load-probe` example at bc49fce0, where the 40 transformers lose
0.3989 units a year at a steady 0.85 of rating, and 0.4775 to 1.5267 when the loads are spread by
0.1 to 0.3 about that mean.

Re-read at 873df579. A follow-up records that from 856023b9 the game can run each transformer
through a day shaped by its block's trip ends by hour, as a stand-in for a load shape the corpus
does not hold, and that the rated oil time constant is used unscaled. An eighth question asks the
corpus for an hourly load shape for a residential and a commercial unit, or for whether a block's
trip ends may stand for its electrical load, and for whether C57.91's Eq. 8 scaling of the time
constant should be held. Its new evidence is the `transformer-cycle-probe` example at 856023b9:
at the same 0.85 peak the day ages the 24 served units about 24 times slower than the steady
load, 0.0099 against 0.2389 units a year, as a steady 0.52 would; drawn from DOE's triangle the
steady city loses 0.6369; at the measured mode of 0.46 it loses 0.0061 steady and 0.0016 cycled.

Re-read at 485a8861. Unchanged; its question 5, N(t0) as a parameter with the fits held as sets
by material and vintage and the fits' own a beside the range, is restated with the water break
set probe's evidence in [the main break rates draft](oq-ci-main-break-rates.md), which the index
row now points at.

Re-read at 733bbf0c. A ninth question asks the pack to export Dominion's modes by bank type with
what makes a bank residential, mixed or commercial, a count of what one unit serves by rating and
dwelling type beside a sizing rule, or to say that KUA's and Central Hudson's are single
utilities' practice; it points to [the land-use-activity demand draft](oq-lua-electric-demand.md)
for the demand the node places there. Its new evidence is the
[transformer share probe](ce-transformer-share-probe.md) at cd2af07d: the steady city loses
0.1426 units a year at Central Hudson's 0.80 and 0.0094 at Dominion's mode for each kind, against
0.2389 at 0.85, and its 1,560 homes sit on 22 units where KUA's standard would set 520 to 780.
