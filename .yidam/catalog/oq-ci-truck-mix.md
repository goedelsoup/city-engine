---
name: "Draft open question: the class-by-class rows behind SUDAS's urban truck mixes"
description: The engine's draft open question for civic-infrastructure asking for the class-by-class rows of SUDAS Table 5F-1.06, each mix's class shares and factors at SN 3.25 and p_t 2.25, and whether the model's open sentence on which set fits a street covers a composite paired with another set's light vehicle.
type: document
location:
  - kind: file
    value: docs/open-questions/civic-infrastructure-truck-mix.md
---

Read at commit 25d98fed. Written in city-engine's truck-factors Investigation against
civic-infrastructure at 9db9476, its main at d8b44cf, it says the game's heavy factor is a
gameplay default among eight sets the pack exports and the model node's "Which set fits a given
street is not settled here [open]". It quotes the SUDAS catalog's three composites, Type A 0.492
"Primarily buses and single axle trucks often found on low volume streets", Type B 0.677, Type C
0.919, their basis in "Iowa DOT 2014 traffic counts using FHWA vehicle classes" with classes 7
and 10–13 left out, computed at "an asphalt structural number of 3.25 and a terminal
serviceability index of 2.25", the manual's way to choose, and that the catalog lists "the
class-by-class rows of Table 5F-1.06" under what it holds unread; and NHI-05-037's set as valid
over "the manual's hypothetical Main Highway exercise" with no stated structural number or
serviceability. Of the engine it says the heavy vehicle is QRFM's 0.099 single-unit and 0.038
combination trucks a day at a dwelling and ITE's land-use-130 share, that the truck-factor probe
at ded961a6 finds heavy vehicles carry 98.0 to 99.8 percent of the city's ESALs so a car's
factor moves them under 1 percent, that the factors scale the city's weekday ESALs from 6,530 to
82,614 against 26,901, and that the dwelling's mix weighs NHI's classes 5 and 9 to 0.519 and
Pavement Interactive's to 0.521 beside Type A's 0.492, half the default, class 6 giving 1.263.
It asks two things: whether the corpus would hold the rows, so a known mix could be composed at
the assumptions SUDAS states and the composites' "a factor for the whole truck share T, not one
class [inference]" would have its derivation beside it; and whether the model's open sentence
covers a pairing across sets, a SUDAS composite with NHI's or Fwa's light vehicle, "its call".
When answered nothing in play turns on it; the binding could weigh the rows by the game's own
mix the day the pack carries them, and the heavy vehicle's factor stays a gameplay default, which
one "a decision recorded in city-engine, not a claim the corpus makes". Not carried over.
