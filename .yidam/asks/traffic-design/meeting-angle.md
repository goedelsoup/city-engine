---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: at what angle two streets may meet

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `0bd97e7b`, the engine's pin.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`): open. The corpus holds no least meeting angle; the skew's effect on a crossing is held as geometry in the pedestrian change interval. The engine's default stands.

**Status before this pin:** open. The engine refuses a street the player builds by points that would meet
another street, or bend, at less than 45°, the gameplay default `least-meeting-angle`, gap kind
absent.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment: its
pack is byte for byte the one the engine pins at `ee5badb4`, and no node this draft names changed
since `0bd97e7b`, so both questions stand; no meeting-angle node has been added and the skew claims
stay unexported. Not yet carried over.

---

From city-engine `dca6c918` a street by points meets another at whatever angle its points make,
and the plan classes each turn at the junction by the angle between the leg in and the leg out:
through where it is less than 45° from straight on, else left or right. Two streets meeting at
less than 45° would be a fork whose through lanes could not tell one street from the other, so
the engine refuses the street, and 45° is the bound of its own classes, not a design value. It
has no corpus value to take a least angle from. The engine figures below are evidence about the
engine. They are not evidence about streets, drivers or walkers, and they are not offered as
claims for this corpus.

**What the engine finds** (`cargo run --release -p game --example free-junction-probe`, at
city-engine `262d0c36`). A diagonal across the starter city at 45° is built, and every junction
it makes can be signalled on two axes; a street leaving a founded street at 30° is refused with
"the street would meet another at [250.0, 320.0] at 30°, shallower than the least 45° between
streets". Where the diagonal crosses a founded street each crossing is laid square to its leg,
so it stays 18 m kerb to kerb; the skew shows instead as the crossing's setback, 25.3 m out from
the junction's point against 10.5 m at a right angle, and as a 42 m walk round the kerb between
the crossings of two legs 135° apart.

**What the corpus already holds, at the pin.** The pack exports no skew and no crossing angle;
read for "skew" and "angle" it holds only the social force model's sight angle. The corpus holds
skew twice, as an effect and never as a bound:

- `design-parameter/pedestrian-change-interval.yml`: "Skew lengthens it: a 61 ft crossing
  becomes 76 ft at a 60-degree skew, and the clearance goes from 18 s to 22 s" [verified], from
  the FHWA Signal Timing Manual p. 3-2.
- `road-user-type/older-driver.yml`: far peripheral loss "matters most where conflicting
  traffic arrives from the side at a wide angle, as at a junction approached at a skew or a
  crossing seen late" [inference].

AASHTO's policy on geometric design holds a crossing to within 30° of a right angle, 60° or more
between the streets. It is in no corpus the engine binds, and the engine's 45° is looser than
it.

**Questions:**

1. Does the corpus hold, or can it hold, a least or recommended angle between two streets at a
   junction, with what it is sized for: a driver's view across the junction, a walker's
   crossing length, or a signal's grouping of the legs? AASHTO's 60°, or the UK's equivalent,
   would each do.
2. Should the pedestrian change interval's skew claim be exported, so that an engine laying a
   crossing straight across a skewed junction could lengthen it by the skew rather than lay
   every crossing square, as city-engine does today?

Until these are answered the engine refuses a meeting shallower than 45° as a gameplay default,
labelled, and reads nothing from the corpus for it.
