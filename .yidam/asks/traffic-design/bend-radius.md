---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: the radius a city street bends with, and the fastest-path coefficient

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `0bd97e7b`, the engine's pin.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`). Question 1: the fastest-path sets carry A in mph with R's unit in ft said in the set's context, and the engine reads it; `fastest-path-speed-radius-coefficient` is retired. Question 2 is declined: fidelity follows the model family, and where the relation may not be used stays in the model node's prose. Question 3: `design-parameter/horizontal-curve-radius.yml` now says the fits rest on radii of 200 m and more, so a city-street bend's speed below 200 m is open; `bend-radius` stays a default, gap absent.

**Status before this pin:** open. The engine takes 30 m for a bend its street gives no radius for, the
gameplay default `bend-radius`, gap kind absent; reads the fastest-path relation's coefficient
A around the pack from its parameter node, the gameplay default
`fastest-path-speed-radius-coefficient`, gap kind unexported; and takes the e = −0.02 set for
every bend, the gameplay default `bend-speed-cross-slope`, gap kind selection.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment: its
pack is byte for byte the one the engine pins at `ee5badb4`, and no node this draft names changed
since `0bd97e7b`, so its three questions stand: both coefficients are still omitted for their unit,
the relation is still macro with its warnings in prose, and no node gives a radius for a bend in a
city street. Not yet carried over.

---

From city-engine `c868c17c` a street built or founded by points may bend: a point between its
ends where the plan makes a junction of two legs that turn is a bend, with a radius the street
gives or the default's, and every piece ending at a bend has its desired speed capped at the
pack's fastest-path speed–radius relation at that radius. The engine figures below are
evidence about the engine. They are not evidence about streets or drivers, and they are not
offered as claims for this corpus.

**What the engine finds** (`cargo run --release -p game --example bend-probe`, at city-engine
`324f27a4`). In SI the −0.02 set reads V = 2.3940 R^0.3673 m/s, which gives 18.8 mph at 100 ft
as Eq. 6-2 does, and 23.3, 30.1, 46.8 and 60.3 km/h at 15, 30, 100 and 200 m. A street through
a home block bent 53° at a point 30 m off its line is capped at 30.1 km/h on the four pieces
either side at the default radius; a car reaches the bend at 30.0 km/h, at 23.3 km/h with a
radius of 15 m given, and at 52.1 km/h where the same street runs straight; the bent street
carries 637 vehicles a day where the straight one carries 3910, since the assignment prices the
slow pieces. The cap is a desired speed over the whole piece, so a car entering a piece at
50 km/h off the founded street slows along it under IDM; that is the case the corpus itself
says the relation overpredicts for, and the engine labels the cap its own. Since city-engine
`9257b845` a block's trips split over its kerbs by frontage, and the bent street carries 573
vehicles a day where the straight one carries 3823; the question does not turn on these.

**What the corpus already holds, at the pin.**

- `model/fastest-path-speed-radius.yml`: the relation, with the warning that it "predicts the
  speed on a curve that drivers actually hold, and overpredicts on a curve they are slowing
  into" [inference], and that "The TTI right-turn study advises against using horizontal-curve
  equations for right turns" [verified]. The pack exports it at fidelity macro with two sets
  that each carry only the exponent B.
- `parameter/fastest-path-speed-radius-coefficient-minus.yml` and `-plus.yml`: A as "3.4614
  mph, with R in ft" and "3.4415 mph, with R in ft", both [verified], neither exported. The
  engine's schema lists mph from city-engine `6b1e52df`, so a speed in mph can now reach it,
  and `binding::game_bend_speed` reads a set's coefficient in place of the default the day the
  set carries one, from `dc75586c`; a coefficient whose unit carries R's unit still cannot be
  stated as one unit, which is what question 1 asks.
- `design-parameter/horizontal-curve-radius.yml`: Hu et al.'s 85th-percentile fits over seven
  radii from 200 to 650 m on two-lane secondary highways, "stated to apply only to secondary
  roads in plain areas", and a critical radius of 600 m.
- `design-parameter/corner-radius.yml`: a kerb return of 1.5 to 15 m, a corner's and not a
  bend's.

**Questions:**

1. Can the fastest-path coefficients be exported? Either as A in mph with the relation's R
   declared in ft on the set, or restated in SI, V in m/s and R in m, which for the −0.02 set is
   A = 2.3940. The engine reads A around the pack until then.
2. Should the pack's fidelity for the relation say micro and meso as well as macro, or should
   it say where the relation may not be used, given TTI's advice and Report 572's finding on
   entry speeds? The engine uses it as a cap on a bend's pieces and labels that its own.
3. Does the corpus hold, or can it hold, a radius or a range for a bend in a city street's
   plan, below the 200 m Hu et al.'s fits start at and above a corner's kerb return, with what
   it is sized for? The engine's 30 m is twice the corner radius node's largest kerb return
   and nothing more.

Until these are answered the engine caps a bend's pieces at the relation's speed at 30 m, or at
the street's radius, as gameplay defaults, labelled, and reads from the corpus only the
exponent.
