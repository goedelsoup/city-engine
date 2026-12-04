---
pin: 6024615042aef789d1757fed5fc590c35e980c2c
status: answered
answered_at: 6024615042aef789d1757fed5fc590c35e980c2c
---
# Prompt for civic-infrastructure: the class-by-class rows behind SUDAS's urban truck mixes

**For:** a session working in civic-infrastructure. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** civic-infrastructure at `9db9476`, the engine's pin, and its main at `d8b44cf`:
`model/design-esal-accumulation.yml`, the three `parameter/design-esal-accumulation-tf-type-*-2019.yml`
nodes, `load-condition/traffic-loading-esal.yml` and the SUDAS catalog
`wayback-20250626082346-https-www-intrans-iastate-edu-wp.md`.
**Status:** question 1 answered at civic-infrastructure `6024615` (its decision `3b94bbe`),
re-pinned in city-engine's repin-civic-infrastructure Extraction (`f8eff523`): a ninth set,
`sudas-2019-iowa-urban-truck-classes-flexible`, carries SUDAS's class factors and each mix's class
shares, and at `5c9e0149` the truck-factor probe recomposes the composites from them. Question 2
is not answered in the pack, and nothing in play turns on it. The heavy vehicle's factor stays
the selection of NHI's class 9 until the run's close asks it.

**Status before this pin:** drafted in city-engine's truck-factors Investigation, from main at `b8c66358`, with
the truck-factor probe at `ded961a6`. Not yet carried over. The engine asks for nothing it needs
to run; it asks what would let a street's known truck mix be read at the assumptions SUDAS
states.

**Re-read** at civic-infrastructure `d8b44cf`, its main, in city-engine's asks-refresh Assessment:
the three truck-factor nodes and the SUDAS catalog entry are unchanged since `9db9476`, so both
questions stand as drafted. Not yet carried over.

---

city-engine's game counts the ESALs each street carries from two vehicles, a car and one heavy
vehicle, and the pack's design-ESAL model gives it eight sets of truck factors, by FHWA class,
by vehicle type, or, in SUDAS's, a composite for a whole urban truck mix. The model node says
"Which set fits a given street is not settled here [open]", and the game's choice,
NHI-05-037's class 9 with that set's light vehicle, is a gameplay default
(`pavement-esal-heavy-factor`). Nothing here is a claim about trucks or streets. It is about
what the pack lets an engine run, and what it does not.

## What the corpus already says

The SUDAS catalog holds Table 5F-1.06's three composites for flexible pavement, Type A 0.492
"Primarily buses and single axle trucks often found on low volume streets", Type B 0.677
"Predominantly single axle with some multi-axle trucks", Type C 0.919 "Mixed truck traffic with
both single axle and multi-axle trucks", each at `[verified]`, and their basis: class shares
from "Iowa DOT 2014 traffic counts using FHWA vehicle classes", classes 7 and 10–13 left out as
insignificant on Iowa urban roadways, axle factors from "manufacturer's vehicle weights and
typical loadings", computed at "an asphalt structural number of 3.25 and a terminal
serviceability index of 2.25". It says how to choose, Type A "typical for local city streets in
residential or other land uses that do not include large trucks", Type B "the truck mix on higher
volume streets", and that no volume places a street in a class. Under *What else it holds,
unread* it lists "the class-by-class rows of Table 5F-1.06".

NHI-05-037's set, the one the game takes, gives a factor for every class and for light vehicles,
valid over "the manual's hypothetical Main Highway exercise"; the load-condition node says the
table "states no axle loads, structural number, terminal serviceability or data source", and that
a factor moves 5–10% with the structural number and 10–20% with the terminal serviceability.

## What the engine does

The game's heavy vehicle is land-use-activity's QRFM commercial trip generation at a dwelling,
0.099 single-unit and 0.038 combination trucks a day, four-tire vehicles left out, and ITE's
land-use-130 share at an industrial park, which names no class. The truck-factor probe designs
every street of the starter city for its founding weekday ESALs under each pairing of a car's
and a heavy vehicle's factor the pack allows, and reads three things.

Heavy vehicles carry 98.0 to 99.8 percent of the city's ESALs under every pairing, so a car's
factor, NHI's 0.0008 or Fwa's 0.0004, moves the city's by under 1 percent. SUDAS's set gives no
car's factor, and the engine does not need one from it: a mix's composite beside NHI's light
vehicle reads the same city to three figures.

The heavy factor scales the load. Across the pack's factors the city's weekday ESALs run from
6,530 at Pavement Interactive's class 5 to 82,614 at NHI's class 7, 26,901 at the default's
class 9, and the median structural number from 2.40 to 3.64 against 3.03.

Weighed by the dwelling's mix, 72 percent single-unit, NHI's classes 5 and 9 give 0.519 and
Pavement Interactive's 0.521, beside SUDAS Type A's 0.492: three readings of a single-unit and
combination mix within 6 percent of each other, and half the default. NHI's class 6 for the
single unit gives 1.263. Which class the game's 12 m heavy vehicle is, two-axle or three-axle, is
the engine's reading to make; SUDAS's rows would let it make the reading at one stated
structural number and serviceability instead of at the Main Highway exercise's unstated ones.

## Questions

1. Would the corpus hold the class-by-class rows of Table 5F-1.06, each mix's class shares from
   the Iowa DOT 2014 counts and each class's factor at SN 3.25 and p_t 2.25? With them a reader
   with a known mix could compose its factor at the assumptions SUDAS states, and the composite
   nodes' "a factor for the whole truck share T, not one class [inference]" would have the rows
   it is derived from beside it.
2. Does the model node's open sentence, "Which set fits a given street is not settled here",
   also cover a pairing across sets, a mix's composite from SUDAS with a light vehicle's factor
   from NHI-05-037 or Fwa 1993? The engine finds the pairing moves a city's ESALs by under 1
   percent, which is evidence about the engine's city and not about the sets; whether the corpus
   regards the pairing as a reading it has not made, or as one not worth making, is its call.

## What the engine will do when this is answered

Nothing in play turns on the answer. If the rows arrive, the binding could weigh them by the
game's own single-unit and combination mix the day the pack carries them, as it reads other
parameters around its defaults; until then the heavy vehicle's factor stays a gameplay default,
and which one is a decision recorded in city-engine, not a claim the corpus makes.
