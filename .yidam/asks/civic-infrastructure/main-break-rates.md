---
pin: 6024615042aef789d1757fed5fc590c35e980c2c
status: open
---
# Draft open question for civic-infrastructure: a new main's break rate, the fits by material and a replacement trigger

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure's pack at `9db9476`, the engine's pin, and the corpus's
main at `d8b44cf`. Shamir and Howard's model exports two sets: the restated range for a, 0.05 to
0.15 a year with no N(t0), and Kleiner and Rajani 2002's network fit, a 0.027 a year and N(t0)
0.054 breaks a kilometre a year.
**Status:** a draft. It gathers the engine's measurement of the two sets and the held fits by
material against its mains, made at city-engine `a182fbff` by the `water-break-set-probe`
example, and restates question 5 of
[civic-infrastructure-transformer-loading.md](transformer-loading.md) with
that evidence. Nothing here is a claim about a city.

**Re-read** at civic-infrastructure `d8b44cf`, its main, in city-engine's asks-refresh Assessment:
since `9db9476` the corpus has a compute and a regen and no node or pack line moved, so every
question here stands as drafted. Not yet carried over.

**Re-read** at civic-infrastructure `6024615`, the engine's re-pin, in city-engine's
repin-civic-infrastructure Extraction: its draft-readings phase (`fb115cf`) holds a new main's
break rate open in its node and keeps the Ottawa fits out of the pack, each with its reason, so
the questions stand.

---

## What the corpus holds and the pack leaves out

The N(t0) node holds the base-year rate as `[open]` for a given material and age cohort, and
holds the fits that give one: Kleiner, McDonald and Rajani 2003's N0 of 0.073 breaks a kilometre
a year for Ottawa's cast iron laid 1961–71, 280 km, fitted from 1972 when the mains were 1 to 11
years old, 0.116 for the retrofitted Crystal Beach cast iron, and 0.064 for its ductile iron laid
1972–77, 126 km, fitted from 1976 when the mains were 0 to 4 years old, which the node calls
close to new pipe's rate `[verified]`. It holds two assumed rates for new pipe: Kleiner and
Rajani 2004's 0.1 a kilometre at age zero in an illustration, and Rajani and Kleiner 2007's 5
breaks per 100 km for replacement pipe `[verified]`, neither fitted. The a node holds the fits'
own ageing coefficients, 0.046, 0.079 and 0.037 a year `[verified]`, and holds a by material
`[open]`. The main break rate measure holds Folkman 2018's pooled 14.0 breaks per hundred miles a
year, by material cast iron 34.8, ductile iron 5.5 and PVC 2.3, and the 11 per hundred miles a
year the 28 percent of utilities with a target break rate averaged `[verified]`, with its
warning that a stated rate must carry its unit, scope and aggregation before two are compared.

None of this leaves the pack. The restated range carries no N(t0); Kleiner and Rajani 2002's set
carries the whole network's 1973 rate, which its node says is not new pipe's.

## What the engine does

The game lays every main at 0.02 breaks a kilometre a year, a gameplay default, with its own a
drawn uniformly over the restated range, and replaces it when it reaches 1.0 a kilometre a year,
another default. At `a182fbff` it reads the three N0 and two a figures above around the pack as
gameplay defaults with their verbatim spans (`water-main-n0-cast-iron-1961-71`,
`water-main-a-cast-iron-1961-71`, `water-main-n0-ductile-iron-1972-77`,
`water-main-a-ductile-iron-1972-77`, `water-main-n0-at-age-zero`), each refused the day a set of
the model carries its figure from its node; the 5 per 100 km and Folkman's rates have no unit in
the engine's schema and are read by nothing. The `water-break-set-probe` example lays the starter
city's 40 mains, 6.08 km, under the game's defaults, under Kleiner and Rajani 2002's a at the
game's rate and at its own N(t0), under each held fit's own pair, and under the range from 0.1 at
age zero. The figures are evidence about the engine, never about cities.

- Every held starting rate lies above the game's 0.02, and every held a, 0.027 to 0.046, below
  the range the game draws from.
- A main laid at 0.02 reaches 1.0 a kilometre a year in 26 to 72 years under the range, in 85
  under the cast iron's a and in 145 under Kleiner and Rajani 2002's; from 0.054 under 0.027 it
  takes 108 years, so under the pack's own fitted set no main is replaced in a century.
- Laid at the fits' own pairs the mains live 57 years as the cast iron and 74 as the ductile
  iron, and the whole network falls due within one twenty-year span, at 11.5 thousand 2023
  dollars a kilometre a year against the game's 24.1; laid at 0.1 under the range they live 15
  to 42 years and cost 45.4.
- Renewed at the game's level, the network breaks 0.22 times a kilometre a year over a century,
  35 per hundred miles a year in the engine's arithmetic at 160.9344 per hundred miles for one a
  kilometre a year `[inference]`, between Folkman's pooled 14.0 and its cast iron's 34.8. The
  level itself is 161 per hundred miles a year, beside the target's 11; replacing at a quarter
  of it brings the renewed network to 14 per hundred miles for 41.1 thousand a kilometre a year,
  an eighth to 9 for 58.4.

The starting rate and the level are the engine's two defaults, and they are read together: the
level fixes a main's life only through the rate it starts from and its a.

## What the engine asks

1. Would the corpus hold a new main's break rate as a claim of its own, and the pack export it as
   a parameter of the model in breaks a kilometre a year, so the engine's 0.02 can be refused?
   The two figures held, 0.1 at age zero and 5 per 100 km, are assumed, and the ductile iron's
   0.064 at 0 to 4 years is the nearest fitted one.
2. Would the pack export the held fits as sets of the model by material and vintage, each with
   its N0, its own a and the mains' age at the fit year, as transformer-loading's question 5
   asks? The age is what lets an engine place the fit in a main's life rather than at its
   laying.
3. Does the restated range of 0.05 to 0.15 a year mean to cover these fits, all three of which
   lie below it, or is a by material the open question and the range a different population's?
4. Would the corpus hold the target break rate, 11 per hundred miles a year, as a value an engine
   may read as a replacement trigger, and say where it goes: a parameter of the model, or a
   line of the service-level measure? The engine's schema carries neither a service-level
   section nor a per-hundred-mile unit, and would add both the day the corpus names the place.
