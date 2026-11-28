---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: how far apart junctions along a street may be

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `0bd97e7b`, the engine's pin.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`): open. The corpus holds no minimum spacing between city junctions, since the Green Book is not obtained and the Manual for Streets sections read give none (`design-parameter/intersection-sight-distance.yml`). The engine's default stands.

**Status before this pin:** open. The engine refuses a street the player builds by points that would make two
junctions nearer than 40 m, the gameplay default `least-junction-spacing`, gap kind absent.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment: its
pack is byte for byte the one the engine pins at `ee5badb4`, and no node this draft names changed
since `0bd97e7b`, so both questions stand; no spacing or access-management node has been added. Not
yet carried over.

---

From city-engine `7a5bf239` the player builds a street by its points, and the plan makes a
junction wherever it meets another street. Nothing in the engine's model of a junction stops
two from lying a metre apart, but the lane graph lays a left-turn pocket on every approach and
the plan's faces need room between their kerbs, so the engine needs a least spacing and has no
corpus value to take it from. The engine figures below are evidence about the engine. They are
not evidence about streets or drivers, and they are not offered as claims for this corpus.

**What the engine finds** (`cargo run --release -p game --example free-street-probe`, at
city-engine `62a0ee37`). On the starter city the lattice's spacings are a half-block of 60 m and
the band's 100 m, never refused. A street by points 20 m from a founded street is refused with
"the street would make junctions 20 m apart, nearer than the least 40 m between them"; one 48 m
from a block's side is built and carries 1031 vehicles a day, as the lattice's middle cut does.

**What the corpus already holds, at the pin.** The pack exports neither a spacing nor a sight
distance; read for "spacing" and "sight" it holds only the ring-road and social-force
calculators' words. The corpus holds two sizings a spacing could be read from, both on a
junction's visibility rather than on the next junction:

- `design-parameter/intersection-sight-distance.yml`: Manual for Streets sizes the Y distance to
  the stopping sight distance, "At 48 km/h that table gives 40 m, or 43 m with the bonnet
  allowance" [verified]; the US method restated by Michigan DOT sizes it to a time gap, "At
  30 mph the design values are 335 ft for the left turn and 290 ft for the right turn or
  crossing, against a stopping sight distance of 200 ft" [verified], "about 102 m and 88 m,
  against 61 m" [inference].
- `design-parameter/stopping-sight-distance.yml`: at 50 km/h "the Manual for Streets gives
  42.7 m, AASHTO 63.0 m and DMRB 67.1 m" [inference].
- `mechanism/speed-recovery-between-devices.yml` spaces calming devices, not junctions, through
  `design-parameter/calming-device-spacing.yml`.

Neither sight distance says how close the next junction may be; the engine's 40 m reads the
first as if it did, which is the engine's inference and labelled so.

**Questions:**

1. Does the corpus hold, or can it hold, a least or recommended spacing between junctions or
   accesses along a street, with the speed and the junction type it is stated for? Access
   management guidance on signal and driveway spacing, or the spacing a left-turn pocket's
   storage and taper need, would each do.
2. If one is exported, should it come with the sight distance it rests on, so that the engine
   can read spacing and visibility from one claim rather than take the one for the other?

Until these are answered the engine refuses junctions nearer than 40 m as a gameplay default,
labelled, and reads nothing from the corpus for it.
