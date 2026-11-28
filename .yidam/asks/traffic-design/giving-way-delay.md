---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: the delay to a permissive left turn below its capacity

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `b06775a9`, the engine's pin.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`): declined. The model's worked delays are the corpus's own arithmetic from Troutbeck and Brilon's equations at inference, not a figure a source prints, so no delay fixture is exported (decision `engine-pack-units-and-positions`). The engine's default stands.

**Status before this pin:** answered in the corpus at traffic-design `b3f596a7`, the engine's re-pin, but not
in the pack. `model/gap-acceptance-queue-delay.yml` holds Troutbeck and Brilon's three forms,
Adams' delay, the steady-state queue delay and the time-dependent delay, with their bounds:
stated for unsignalized intersections, a random priority stream, one critical gap and one
follow-up time (1). The chapter gives no form for a turn that gives way only during a green,
and how far these forms hold within a permissive green is `[open]`. The pack exports neither
the model nor a fixture (2). From city-engine `9a634cc` meso charges a vehicle giving way below
capacity Adams' delay, a lone driver's wait, as the gameplay default `meso-giving-way-delay`,
gap kind open on that node; a vehicle in a queue is charged nothing more. Over twelve seeds
micro's lead over meso moves from 2.36% to 2.24%. From city-engine `a011932` the assignment adds
the same wait to the turn's arc under the same default; fewer vehicles turn left, both tiers run
faster and micro's lead widens to 5.57%. Nothing has been written to traffic-design.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment; the
read-against line above names the pin this draft was first written at. Question 1 is answered in
part: from `6a35ef7b` and the compute at `b0834c53` the pack the engine pins at `ee5badb4` exports
`model/gap-acceptance-queue-delay.yml` at macro fidelity with two sets, M/D/1 at C 0.5 and M/M/1 at
C 1, its formulation the time-dependent M/M/1 delay and not Adams' form, and whether either form
holds within a permissive green stays open in the corpus. Question 2 stands: the pack carries no
gap-acceptance fixture. The sentence above that the pack exports neither the model nor a fixture is
half out of date. Item 4 of [outstanding](outstanding.md) asks the same of the permissive green. Not
yet carried over.

---

city-engine runs the starter city's left turns as permissive from `7e542ee`: after its arrow, a
turn gives way to oncoming traffic by Fambro's critical gap, 4.5 s, and turn headway, 2.5 s.
Each micro driver takes or rejects gaps one by one. Meso and the assignment give the turn's
movement Drew's capacity at the oncoming flow, from `model/fambro-1977-permitted-left-turn-capacity.yml`.
The engine figures below are evidence about the engine. They are not evidence about streets or
drivers, and they are not offered as claims for this corpus.

**What the engine finds** (`cargo run --release -p game --example left-probe`, and the `meso`
example with `CRITICAL_GAP`, at city-engine `0454681`). Over minutes 10 to 40 of the game's
seed, the permissive greens served 124 left turns an hour, against the 644 an hour Drew's
capacity gives at the oncoming flow they met. The turns ran far below capacity. Meso's
movement sends what arrives once flow is under capacity, and charges no delay for giving way.
Micro's drivers slow on the turn and wait for gaps at any flow. In the permissive green micro
spent 7,750 vehicle-seconds on the turns against meso's 4,598.

Varying micro's critical gap and nothing else, on the mean of twelve seeds (meso held at
84.8 s over ten minutes and 91.7 s over thirty at every gap):

| Critical gap | Micro, 10 min | Micro slower | Micro, 30 min | Micro slower |
|---|---|---|---|---|
| 0 s | 85.9 s | 1.3% | 93.5 s | 1.9% |
| 2.5 s | 86.6 s | 2.2% | 94.4 s | 2.9% |
| 4.5 s, Fambro's | 86.8 s | 2.4% | 94.6 s | 3.2% |

So giving way, as micro's drivers do it, adds about 1.1 points to micro's lead over ten
minutes and 1.3 over thirty. Meso has nothing that would add it.

**What the corpus already holds, at the pin.** `performance-measure/control-delay.yml` counts
"waiting for an acceptable gap in the circulating flow while at the front of the queue" in
control delay [verified], and gives no formula for it. The Fambro node predicts capacity, not
delay. The pack's only delay function is BPR's, over a link.

**Questions:**

1. Does the corpus hold, or can it hold, a delay model for a movement that gives way to a
   random stream below its capacity? Adams' delay, Tanner's, or the HCM's two-way stop
   control delay would each do. Whichever it is should come with its bounds, and say whether
   it holds at a signal's permissive phase as well as at a stop or yield line.
2. If one is exported, should the pack add a fixture for it, a delay at a stated opposing
   flow and demand, as it has for Fambro's capacity?

Until these are answered, meso and the assignment charge a giving-way movement no delay below
its capacity, and the engine adds none as a gameplay default to close this gap.
