---
name: "Draft open question: does the IDM bound its deceleration, and what does a stand short of s0 ask"
description: The engine's draft open question for traffic-design on whether the model as published bounds its deceleration or the −18 m/s² clip is the 2026 simulator's alone, and whether a stand short of the jam distance is meant to ask a(s0/s)² or the gap floored at s0 in the interaction term.
type: document
location:
  - kind: file
    value: docs/open-questions/traffic-design-idm-deceleration-bound.md
---

Read at commit 7ded435e. Written in city-engine's junction-merge-braking Investigation against
traffic-design at 0bd97e7b, it quotes the IDM node's formulation "v̇ = a [1 − (v/v0)^δ −
(s*(v, Δv)/s)²]" and its "collision-free" at verified, the floor paragraph's "floors it as the
corpus's calculators do: s* = s0 + max(0, v·T + v·Δv/(2√(a·b))), with the gap in the
interaction term floored at s0" and "the result is clipped at −18 m/s²" at verified from
traffic-simulation.de models.js lines 176–183, "That is the code of 2026, not of the 2006
runs" at inference, "How far the floor moves a published run's figures is [open]", and the
red-light paragraph's standing obstacle pinning √(ab) near 1.7. It says nothing in the
formulation bounds the ask, that at a stand it is a(1 − (s0/s)²) without bound as s closes,
and that with the gap floored at s0 the same stand asks nothing. Of the engine it says the
heavy-driver probe's 1.8e4 m/s² peak is that ask of a car on the Lankershim pooled fit caught
by a red 0.044 m short of its line behind the slow semitrailer, three cars for up to 62.55 s
over 1,253 of 24,000 steps with 15.43 the hardest applied, no step over 100 under the game's
fleet, and that the engine clips nowhere and logs the ask and the applied apart from
e4b4b11f. It asks two things: whether the model as published bounds its deceleration or the
clip is the simulator's alone, a sentence in the formulation letting the pack carry a bound
the engine would read; and what a vehicle standing short of s0 is meant to do, the ask
unbounded or the gap floored at s0 in the interaction term, which "decides whether the
engine's 1.8e4 is the model's figure or an artefact of running it unfloored at a stand". "The
corpus's call." Not carried over.
