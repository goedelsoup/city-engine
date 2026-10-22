---
name: "Draft open question: a gap-acceptance model for a permissive left turn"
description: The engine's draft open question for traffic-design on a gap-acceptance model for a permissive left turn at a signal against an oncoming stream, which its pack could export.
type: document
location:
  - kind: file
    value: docs/open-questions/traffic-design-permissive-left-gap.md
---

Read at commit 8afd0c0. Read against traffic-design at the pin c5d4d6b3, it says no model node
holds a vehicle gap choice, so the pack exports none. It quotes the manoeuvre node, "That choice
is a gap acceptance", its log-odds from Zgonnikov et al. 2024, "+1.28 per second of gap" and
"+0.057 per metre" at [inference], and its [open] on "a stream of oncoming vehicles". It quotes
the gap-acceptance node's roundabout headways, critical "from 4.2 to 5.9 s (weighted mean 5.0
s)" and follow-up "from 2.6 to 4.3 s by site". It says the roundabout capacity model is out of
the pack for units the engine schema does not list, pc/h, h/pc, pc/bicycle and pc/veh, a gap
that is the engine's. It asks three things: whether the corpus means to hold a permissive
left turn's gap acceptance against an oncoming stream as a model its pack could export; whether
the roundabout headways hold for a yield at a signal; and whether the Zgonnikov go probability
could be a model with its bound. Its status is open.

Marked answered at commit dd38b6c, at traffic-design b06775a9. The corpus holds Fambro's 1977
permitted left-turn capacity as a model with two sets and the Zgonnikov go probability as a
model whose sets lack the per-metre distance term. The gap-acceptance node says the roundabout
headways are for roundabout entries and a yield at a signal takes Fambro's, at [inference].
Nothing has been written to traffic-design.
