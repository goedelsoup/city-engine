---
pin: b06775a9ac9e206297c653ec0bfd52c12352ecaf
status: answered
answered_at: b06775a9ac9e206297c653ec0bfd52c12352ecaf
---
# Prompt for traffic-design: a gap-acceptance model for a permissive left turn

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `c5d4d6b3`, the engine's pin:
`behavior/gap-acceptance.yml`, `maneuver/far-side-turn-across-oncoming.yml`,
`control-scheme/protected-left-turn-phasing.yml`, `model/hcm-2010-roundabout-entry-capacity.yml`,
the engine pack built from them, and its `engine-pack-omissions.yml`.
**Status:** answered at traffic-design `b06775a9`, the engine's re-pin. The corpus now holds
two models. Fambro, Messer and Andersen's 1977 permitted left-turn capacity ships two sets, with
and without a left-turn lane: turn headways of 2.5 s and 2.6 s, and one 4.5 s critical gap held
as "a single threshold for all drivers". Its saturation flow, lane-share constants and floor
are not exported, so a user takes them from the formulation span. The gap-acceptance node now
says the roundabout headways are for roundabout entries and a yield at a signal takes Fambro's,
at `[inference]`. The Zgonnikov go probability is a model too, but each set ships without its
per-metre distance term, for want of `1/m` in the engine schema. Without that term the go
probability is near zero, and the typical-driver set has only its intercept. Nothing has been
written to traffic-design. The game adopted the with-lane set at `4d28028`: the starter city's
left turns go on after their arrows, giving way, micro by each driver taking the critical gap
and following at the turn headway, meso and the assignment at Drew's capacity for the two. At
`b3f596a7` the pack maps `1/m` and the pooled set carries its distance term; the
typical-driver set still has only its intercept. The engine runs neither.
Zgonnikov's go probability is not used.

---

city-engine reads traffic-design through its engine pack. Its game's starter city turns left
only on its own arrow, with oncoming traffic held, because a permissive turn needs a driver's
gap choice and the pack exports no model of one (the engine's decision
`design-decision/starter-city-left-turns-protected-only.yml`). The figures below are evidence
about the engine. They are not evidence about junctions, and they are not offered as claims for
this corpus.

## Why the engine is asking

The protected-only arrows are where the engine's two traffic tiers part most. Each 8 s arrow
serves at most five of micro's vehicles a cycle, and the cycles that bring more leave a queue.
Over twelve seeds that accounts for about micro's 5.5% shortfall against meso over thirty
minutes (the engine's `arrow-probe` example, at `7b64047` and `86147fa`). A permissive period
would let a left turn go on the through green as well. The engine cannot offer one, and does not
want to invent the driver's choice as its own default.

## What the corpus holds, and what keeps it out of the pack

- **The left turn's gap choice.** The manoeuvre node says "Where the turn is permissive, the
  driver must choose either to go before an oncoming vehicle or to wait until it has passed.
  That choice is a gap acceptance." Its evidence is Zgonnikov et al. 2024: one oncoming car,
  young drivers at a standing start. The node computes log-odds of going "+1.28 per second of
  gap" and "+0.057 per metre", tagged `[inference]`, and holds "how older drivers, rolling turns
  or a stream of oncoming vehicles would change the share of gaps accepted" as `[open]`. No
  model node holds it, so the pack has nothing to export.
- **Critical and follow-up headways.** The gap-acceptance node holds them for "a yield-controlled
  entry": at US single-lane roundabouts in 2003 the critical headway ran "from 4.2 to 5.9 s
  (weighted mean 5.0 s)" and the follow-up "from 2.6 to 4.3 s by site". Its label and evidence
  are the roundabout's.
- **The roundabout model.** The pack leaves `model/hcm-2010-roundabout-entry-capacity.yml` out
  because all six of its parameters have units the engine schema does not list, pc/h, h/pc,
  pc/bicycle and pc/veh. That gap is the engine's, not the corpus's, and the game has no
  roundabout.

## What the engine asks

1. Does the corpus mean to hold a gap-acceptance model for a permissive left turn at a signal,
   against a stream of oncoming vehicles: a critical headway and a follow-up headway in seconds,
   or a probability of accepting a gap of a given length, as a model node with a parameter set
   its pack could export?
2. Is the gap-acceptance node's 4.2 to 5.9 s critical headway for roundabout entries only, or
   does the corpus hold that a yield at a signal is the same behaviour?
3. Could the Zgonnikov go probability be held as a model, with its coefficients per second and
   per metre, and with the node's own bound that it was measured against one car from a standing
   start?

Until one is answered, the starter city's left turns stay protected-only, and no gameplay
default stands in for the driver's choice.
