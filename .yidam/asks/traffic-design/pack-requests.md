---
pin: d9594356cd7fd896e5158e2e98e444754ed4a5da
status: answered
answered_at: d9594356cd7fd896e5158e2e98e444754ed4a5da
---
# Prompt for traffic-design: three questions about its engine pack

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `7e9369449cd9` (the engine's pin) and at `3e09bdfa`
(main on 2026-10-20). The engine pack's content is the same at both; only `corpus_commit`
moved.
**Status:** answered. traffic-design decided all three (its `decisions/` at `add4fe0f`) and
exported the result at `d9594356`, which the engine now pins:
1. The pack exports `lankershim-2005-pooled-fit`, one arterial's fit, labelled as not a
   general urban set. The urban ranges stay unexported.
2. The wave and mean-speed fixtures take bands that hold in every draw, on new 7200 s
   scenarios. The min-speed and speed-spread fixtures are dropped, as they depend on the end
   state. The engine's wave estimator now follows the dominant Fourier mode, as traffic-design's
   calculator does, and both waves pass.
3. The Seyfried fixtures stay paired with `weidmann-1993`, each with a note that the gap is one
   of arrival conditions. No specific flow is exported for each condition.

**Replaces:** the three earlier drafts in this folder, which read traffic-design at `ee06a8d`.
traffic-design took up all three questions itself before the pin, so they are out of date.

---

city-engine is a simulation engine that reads traffic-design only through its engine pack
(`.yidam/computed/engine-pack.json`) and checks itself against the pack's fixtures. Since
`ee06a8d` this corpus has answered most of what the engine once wanted to ask. Three gaps
remain, and each is about what the pack exports, not about what the corpus knows. Please
decide each one in the corpus's own voice: export something, restate a fixture, record a
claim as `[open]`, or decline. The engine figures below are evidence about the engine. They
are not evidence about streets or crowds, and they are not offered as claims for this corpus.

## 1. Urban IDM parameters are in the corpus but not in the pack

`model/intelligent-driver-model.yml` reports these figures for urban streets:
- the Lankershim fit, T 1.11–1.13 s and s0 2.94–2.98 m, `[verified]`;
- urban ranges, T about 1.0–1.4 s, s0 about 1.5–3 m, a about 2 m/s² for the first car away
  and 2.5–4 behind it, and b about 1.5–2 m/s², `[inference]`.

The pack exports two IDM sets, `table-i` and `sugiyama-ring-refit`, and no urban one. The
engine's micro tier runs on city streets, so it uses the ring refit as a labelled gameplay
default.

**Question:** should the pack export an urban IDM parameter set, such as the pooled Lankershim
fit or the urban ranges, with each value's tier and span? Or is one arterial's morning peak too
narrow a basis to export, and if so, should the node say that?

## 2. The ring fixtures take seed 1's figures, with a tolerance that does not cover the draw

`finding/idm-ring-table-i-simulation.yml` reports 50 draws. The 22-car Table I ring settles in
one of two states:
- one jam, with eight cars stopped and a wave at 13.6 km/h;
- two jams, with none stopped and a wave at 12.3 km/h.

It says "the jams are slower: 12–14 km/h" in every draw. Seed 1 is a two-jam draw.

The fixtures `idm-ring-22-wave-speed` (−12.3), `idm-ring-23-wave-speed` (−12.8) and
`idm-ring-22-min-speed` (2.1) still take seed 1's figures as targets. Their ±0.1 km/h comes
from the step-size sensitivity.

The engine runs the same model. At `ee06a8d`, replaying the corpus calculator's own offsets,
it matched every figure the finding then printed. Its own seed 1, drawn by SplitMix64, also stops no car, and gives waves of
−13.86 and −14.37 km/h and a minimum speed of 1.40 km/h. That lies inside the corpus's 12–14
km/h, but fails the fixtures by about 1.5 km/h. The engine will not switch to Python's
Mersenne Twister to pass. That would pass the fixtures without removing their dependence on one
draw.

**Question:** should these fixtures carry the across-draw spread, for example as a range or as
one target for each end state? Or should the scenario fix the state? Or does a single draw's
figure belong in a reference-implementation fixture at all?

## 3. The Seyfried fixtures pair a purposeful laboratory crowd with Weidmann's free-walking peak

`mechanism/egress-width-bottleneck.yml` says that "a design value chooses an arrival condition
more than a door":
- about 1.4 for a placid, polite crowd;
- about 3.3 for a pressing one;
- the handbooks' 1.23–1.33 for a placid crowd;
- purposeful laboratory crowds at 1.6–1.9.

Which condition a design should assume for a given use is `[open]` there.

The pack's six `seyfried-*` fixtures ask the `weidmann-1993` set to reproduce Seyfried's N = 60
flows, 1.61–1.97 P/(m·s) at 0.8–1.2 m. Weidmann's peak is 1.225, and it is the only specific
flow the engine can derive from the pack. So all six fail, by 24–38%. On the mechanism's own
reading, that gap is the difference between arrival conditions, not a model error.

**Question:** are those fixtures what the corpus means? Should they stay paired with
`weidmann-1993`, be restated against a set for a purposeful crowd, or be dropped? And would
the pack export a specific flow for each arrival condition, so that an engine can choose one
by use: a placid one for everyday station and street crowds, a purposeful or pressing one for
an evacuation?
