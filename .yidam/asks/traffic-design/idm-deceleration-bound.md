---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: does the IDM bound its deceleration, and what does a stand short of s0 ask

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `0bd97e7b`, the engine's pin: `model/intelligent-driver-model.yml`,
its formulation and the paragraph on the desired gap's floor and the authors' simulator, and
`parameter/intelligent-driver-model-s0.yml`.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`). `model/intelligent-driver-model.yml` holds that the IDM as published sets no lower bound on braking, so the −18 m/s² clip is the simulator's; a car inside s0 is asked to brake without bound as published and to wait under the simulator's floor. Whether the papers' runs floored the gap is open. The engine keeps logging braking asked and applied and bounds nothing.

**Status before this pin:** drafted in city-engine's junction-merge-braking Investigation, from main at
`8ce4c0cd`. Not yet carried over.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment: its
pack is byte for byte the one the engine pins at `ee5badb4`, and no node this draft names changed
since `0bd97e7b`, so both questions stand, the IDM node's clip at −18 m/s² and its open question on
the floor read as quoted. Not yet carried over.

---

city-engine runs the IDM on its micro tier with the dynamic part of the desired gap floored at
zero, as the corpus's calculators do, and with a stop line met as a standing leader, as the
node's red-light reading has it. Nothing here is a claim about drivers. It is about what the
model asks, and what the corpus says it asks.

## What the corpus already says

The IDM node's formulation gives "v̇ = a [1 − (v/v0)^δ − (s*(v, Δv)/s)²]" with "s* = s0 +
s1·√(v/v0) + T·v + v·Δv / (2√(a·b))", at `[verified]`, and the node calls the model
"collision-free" at `[verified]` from Treiber, Hennecke and Helbing 2000. Its paragraph on the
floor says the authors' simulator "floors it as the corpus's calculators do: s* = s0 + max(0,
v·T + v·Δv/(2√(a·b))), with the gap in the interaction term floored at s0", and that "the
result is clipped at −18 m/s²", at `[verified]` from traffic-simulation.de models.js lines 176–183, and
that "That is the code of 2026, not of the 2006 runs, so it shows how the authors run the model
now, not that the papers' figures used the floor", at `[inference]`; "How far the floor moves a
published run's figures is [open]". The red-light paragraph reads a red light "met as a standing
obstacle", pinning √(ab) near 1.7 m/s² at `[verified]`.

Nothing in the node's formulation bounds the deceleration the formula asks. At a stand it is
v̇ = a(1 − (s0/s)²): a vehicle standing nearer its leader, or its line, than the jam distance is
asked to brake, without bound as s closes, though it is not moving. With the gap floored at s0
in the interaction term, as the node says the simulator has it, the same stand asks nothing.

## What the engine found

The engine's heavy-driver probe printed a braking peak of 1.8e4 m/s² under a 19.8 m semitrailer
driver with 0.57 m/s² from a stop. Its merge probe at city-engine `373d2b60` keeps each step's
hardest asked braking with the term that asked it. The peak is the model's term against a red
line: a car on the Lankershim pooled fit, a 3.8 m/s² and s0 2.98 m, caught by the red at crawl
speed 0.044 m short of its line behind the slow truck, asked a(s0/s)² each step of the red and
moving nothing. Three such cars stood for spells of up to 62.55 s, 1,253 of the run's 24,000
steps at 0.05 s; the hardest braking any vehicle applied under that driver was 15.43 m/s².
Under the game's own fleet no step in twenty minutes asked over 100 m/s², and none over 8 at a
stand. The engine clips the ask nowhere and from `e4b4b11f` logs it and the applied apart.

## The questions

1. Does the model as published bound its deceleration anywhere, or is the −18 m/s² clip the
   simulator's alone? If a bound belongs to the model, a sentence in the node's formulation with
   its source would let the pack carry it; the engine would read it and clip the ask, which
   changes nothing a standing vehicle does and would brake a moving one over more steps.
2. What does the model mean a vehicle standing short of s0 to do? The formula asks braking of a
   vehicle that cannot move; the node's "collision-free" rests on the ask being unbounded. Is
   that the authors' reading, or do their runs floor s at s0 in the interaction term, as the
   node says the simulator does, so a stand under s0 asks at most a·(s0/s0)² − a = 0? The
   difference decides whether the engine's 1.8e4 is the model's figure or an artefact of running
   it unfloored at a stand.

The corpus's call. The engine's figures are evidence about the engine, never about cities.
