---
pin: 6024615042aef789d1757fed5fc590c35e980c2c
status: open
---
# Prompt for civic-infrastructure: what a transformer's hot-spot needs, and where a main's break rate starts

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `d2fbe7e2`, the engine's pin: its
`model/ieee-c57-91-insulation-aging-acceleration.yml` and its five parameter nodes,
`failure-mode/transformer-insulation-thermal-aging.yml`,
`load-condition/distribution-transformer-peak-load.yml`,
`model/shamir-howard-exponential-break-model.yml`, its parameters
`shamir-howard-exponential-break-model-a.yml` and `-n-t0.yml`, and the pack. The pack exports
C57.91's B, L_normal, m, n and θ_H,ref from Dong et al. 2019, and Shamir and Howard's a as
Kutyłowska's observed range of 0.05 to 0.15 a year, with no N(t0).
**Status:** answered in part at civic-infrastructure `347d678`, the engine's re-pin. Question 1
is answered but for the oil time constant: the pack exports a second C57.91 set from Ross,
Vuylsteke and Mathieu 2018 Table 1 for 5–175 kVA units, a 60 °C rated top-oil rise and a 5-minute
winding time constant at `[verified]`, a 20 °C hot-spot rise over top oil and R as an observed
range of 2.67 to 3.57 at `[inference]`. The oil time constant is held `[open]`, since C57.91's
Eqs. 14–15 that compute it are not held, so "θ_H can be run only with a τ_TO supplied from
outside the corpus". Question 2 is answered with L_normal's 30 °C reference ambient, exported at
`[inference]`; an hourly ambient series stays `[open]`. For question 3, DOE's peak loading stays
held and not exported, and no load shape is held. Question 4, aging to failure, stays `[open]`.
For question 5, N(t0) stays out "for want of a per-length-per-year unit", and the fits' own a
stay held. city-engine wrote nothing to civic-infrastructure. At civic-infrastructure `d43dee8`, the engine's next re-pin, the pack carries
the rated oil time constant for 5–175 kVA units as an observed range of 181 to 332 minutes at
`[inference]`; N(t0)'s unit now maps to 1/(km·yr), but it stays out for its open standing;
DOE's initial peak loading stays out for want of a triangular kind and a printed apex. Its
`9a5aee3` holds that θ_H can be run at a steady or stepped load against a fixed ambient, and the
hourly ambient series and the load shape stay open. From city-engine's re-pin the engine pins
the range and, running a steady load, does not use it.

**Re-read** at civic-infrastructure `d8b44cf`, its main, in city-engine's asks-refresh Assessment;
the read-against line above names the pin this draft was first written at, and its last refresh read
`9db9476`. Nothing moved since: questions 1 and 2 stay answered as recorded, 3 to 9 stay open, and
the R node still holds 2.67 to 3.57 at inference. Beside the break model's parameters the corpus now
holds `shamir-howard-exponential-break-model-a-2002.yml` and `-n-t0-2002.yml`, the 2002 fits, which
question 5 reads with the rest of the held fits in [main-break-rates](main-break-rates.md).

**Follow-up at city-engine `f039593`:** the game runs C57.91 from the re-pinned pack, one
transformer serving each block, at a steady load that is a gameplay default (0.85 of rating,
DOE's median peak held all day), so no time constant enters. The engine now asks, as question 6
below, for what would let it replace that default.

**Follow-up at city-engine `856023b9`:** the game can now run each transformer through a
periodic day, its load in each hour its block's weekday vehicle trip ends in that hour, the
busiest founding hour carrying the 0.85, stepped a minute at a time with the pack's oil and
winding time constants and aged by F_EQA; the steady load stays the default, and the day is a
gameplay default (`transformer-load-cycle`). DOE's triangle (50/75/130 percent, the apex the
node's inference), its per-unit loads of 0.27 to 0.32 and Dominion's measured mode of 0.46 are
read around the pack from `load-condition/distribution-transformer-peak-load.yml` as labelled
gameplay defaults with their spans, and refused the day a C57.91 set carries a parameter from
that node. The engine now asks, as question 8 below, about the shape and the time constant's
scaling.

**Follow-up at city-engine `bc49fce0`:** the game sums the units its transformers lose a year,
each replaced new as it consumes one normal life, and holds it beside the pack's
`peak-load-aging-raises-saidi`, a sign with no magnitude. The engine now asks, as question 7
below, for what would carry units lost on to SAIDI.

**Re-read** at civic-infrastructure `6024615`, the engine's re-pin, in city-engine's
repin-civic-infrastructure Extraction: its draft-readings phase (`fb115cf`) holds a
transformer's outage and customers open in their nodes and keeps the single utilities' loading
figures out of the pack, so the open questions stand.

---

city-engine runs Shamir and Howard's exponential break model on a water main under each block of
its starter city, with a drawn from the pack's range and the starting rate a gameplay default. It
would run IEEE C57.91's insulation aging on a transformer serving each block, but the pack carries
the aging equation and not the thermal model that feeds it, so there is no hot-spot temperature
to age by. Nothing here is a claim about transformers or mains. It is about what the pack lets an
engine run.

## What the corpus already says

The C57.91 model node gives the whole thermal chain: θ_H = θ_A + Δθ_TO + Δθ_H, the ultimate
top-oil rise Δθ_TO,R·[(K²R + 1)/(R + 1)]^n, the ultimate hot-spot rise Δθ_H,R·K^(2m), each
approached over the hour with the oil and winding time constants, and F_AA from θ_H [inference].
The rated rises, the loss ratio R and the time constants are "from the manufacturer"; no node
holds them. Ambient temperature has no node. It "predicts insulation life consumed, not failure",
and the step from aging to a failure probability "needs a failure-rate source not held here"
[open]. The failure-mode node holds thermal aging's share of distribution transformer failures
as [open].

The peak-load node holds DOE's initial peak loading for liquid-immersed units, triangular from 50%
to 130% of nameplate with a median of 85%, and load growth of 0.5% a year up to 50% [verified]. It
is not exported, and it is a yearly peak, not the hourly profile C57.91 is run over.

The N(t0) node holds the base-year rate as [open] for a given material and age cohort, and holds
fits that give it: 0.054 breaks/km for Ottawa-Carleton's cast and ductile iron from 1973, and
Kleiner, McDonald and Rajani 2003's N0 of 0.073 (cast iron, 1961–71), 0.116 (cast iron,
retrofitted) and 0.064 (ductile iron, 1972–77), each from a fit year after laying [verified]. Their
ageing coefficients are 0.046, 0.079 and 0.037, two of them below the exported range of a. The a
node holds a by material as [open].

## What the engine asks

1. Would the corpus hold, and the pack export, the rated top-oil and hot-spot rises, the loss
   ratio R and the oil and winding time constants for a small ONAN distribution transformer, from
   Dong et al.'s units, a nameplate or C57.91's own typical values? Without them an engine has no
   θ_H and cannot run F_AA.
2. Would it hold an ambient temperature an engine may run against: a design ambient, such as the
   30 °C behind L_normal, or an hourly or monthly series with its place?
3. Would the pack export a load on a transformer: DOE's initial peak loading as a distribution
   with its growth, and an hourly shape of residential load per kVA to spread the peak over a day?
4. Is there a source the corpus would hold that turns days of life consumed into a failure rate,
   or thermal aging's share of failures, so an engine can fail a transformer and not only age it?
5. Would the pack export N(t0) as a parameter, with the fits held as sets by material and vintage,
   and say whether each is the rate of new pipe or of the network at its fit year? Would it export
   the held fits' own a beside Kutyłowska's range, so a material's a can be drawn from its own
   fit?

6. With the rises, R and a reference ambient exported, an engine running C57.91 at a steady
   load lacks only the load. Would the pack export DOE's initial peak loading, the triangular
   50%–130% of nameplate with its 85% median and the 0.5% a year growth, as a distribution an
   engine may draw from, and say whether the corpus holds a representative peak for a residential
   unit, given the measured peaks whose mode is 0.46? To move off a steady load an engine would
   also need an hourly residential load shape per unit of peak and the oil time constant; would
   the corpus hold either, or C57.91's Eqs. 14–15 from which τ_TO is computed?

7. The pack exports that peak-load aging raises SAIDI, from the consequence "Outage to all
   customers served by the unit until it is replaced". To turn units lost into customer minutes
   an engine needs how long an outage from a lost distribution transformer lasts, until
   replacement or until service is restored around it, and how many customers one unit serves.
   Would the corpus hold either, for a residential unit of 5–175 kVA, and the pack export them?
   And does the corpus hold what share of a lost unit's insulation life is spent at its failure,
   so a unit is not taken to fail at exactly one normal life (question 4)?

8. The engine's one daily shape is its own trips by hour, and it stands in for a block's
   electrical load through the day; a residential evening peak need not fall where a commute
   peak does, and the engine's day gives a mean of 0.44 of its peak where DOE's per-unit loads
   of 0.27 to 0.32 at a mean peak of 0.85 imply 0.32 to 0.38. Would the corpus hold an hourly
   load shape per unit of peak for a residential or mixed-use unit, from DOE's Virginia hourly
   loads or another source, and the pack export it? And the model node says C57.91 scales the
   rated oil time constant by the initial and ultimate rises (its Eq. 8), a form the corpus does
   not hold, so the engine steps the day with the rated constant unscaled; would the corpus hold
   that form, so a stepped day can be run as the standard runs it?

9. The engine has one unit to a block of street and loads it by the vehicle trips that start
   and end on that block's kerbs (`transformer-load-share`), because nothing the pack exports
   says what loads a unit. The peak-load node holds three figures that bear on that, none of
   them exported: Dominion's modes by bank type (residential 0.51, mixed 0.53, commercial 0.41),
   Kissimmee's design standard of 2 to 3 homes on a 25 kVA unit, and Central Hudson's sizing of
   new units at 80% of nameplate. Would the pack export the modes by bank type, with what makes a
   bank residential, mixed or commercial? Would it export a count of what one unit serves, and
   for which ratings and dwelling types, beside a rule for sizing a unit, or say that KUA's and
   Central Hudson's are single utilities' practice and not representative? The node says
   customer demand belongs to land-use-activity, and land-use-activity holds none
   ([land-use-activity-electric-demand.md](../land-use-activity/electric-demand.md)).

## Engine evidence

Laid new at 0.02 breaks a km a year (a gameplay default, below every held N0) and each drawing a
uniformly from 0.05 to 0.15, the starter city's 24 mains, 3.84 km, break 0.077 times a year at
founding and 23.7 times a year at year 50, about 300 times as often, and 478 times in years 50
to 60 (the `water-break-probe` example at `6c749e3`). At year 50 that is about 6.2 breaks a km a
year, some 990 per 100 miles, where Folkman 2018's cast-iron rate, the highest of any material,
is 34.8. The growth is a's range compounded over fifty years; a held fit's a of 0.037 to 0.079
grows a rate 6 to 52 times over the same span. That gap is evidence about the engine and its
defaults, not about any main.

At a steady 0.85 of rating and the 30 °C reference ambient, each of the 24 transformers drawing R
uniformly from 2.67 to 3.57, the hottest spot runs 94.8 to 95.5 °C and F_AA 0.198 to 0.213, so a
unit consumes one normal life of 20.53 years in 96 to 104 years (the `transformer-aging-probe`
example at `f039593`). Swept over load, that life is some 2,400 to 3,200 years at 0.5 of rating,
20.5 at 1.0 and under one at 1.3, while R's range moves it by under a tenth at any load. The
load, not anything the pack exports, decides how fast the engine's insulation ages, and at the
measured mode of 0.46 it would hardly age at all. That is evidence about the engine's default,
not about any transformer.

Summed over the city's 40 transformers, each replaced new as it consumes one normal life, the
city loses 0.3989 units a year when every unit carries 0.85 of rating, 1.9480 at 1.0 and 16.8198
at 1.2 (the `transformer-load-probe` example at `bc49fce0`). Held at a mean of 0.85 and spread
evenly by 0.1, 0.2 and 0.3 either side, it loses 0.4775, 0.7738 and 1.5267 units a year, since a
unit's aging rises faster than its load: how unevenly a city loads its units matters as well as
their mean. The engine stops at units lost, for want of an outage duration and a count of
customers. That is evidence about the engine, not about any transformer.

Run through a day shaped by each block's trip ends by hour instead, peaking at the same 0.85 in
the busiest founding hour, the 24 units' hottest spot falls from 94.8–95.5 °C to 79.0–87.1 °C at
the day's hottest minute, F_EQA from 0.198–0.214 to 0.007–0.013, and the city loses 0.0099 units
a year instead of 0.2389; the day ages a unit as a steady 0.50 to 0.57 of rating would, 0.52 on
average (the `transformer-cycle-probe` example at `856023b9`). Drawing each unit's founding peak
from DOE's triangle instead spreads the peaks over 0.62 to 1.13 and the steady city loses 0.6369
units a year, the cycled one 0.0139; at the measured mode of 0.46 the steady city loses 0.0061
and the cycled 0.0016. The oil time constant's range moves the cycled loss from 0.0113 at 181
minutes to 0.0087 at 332. The city's day runs a mean of 0.44 and a root mean square of 0.53 of
its peak, so at a 0.85 peak the units' mean load is 0.34 to 0.38 of rating, above DOE's 0.27 to
0.32. Which cycle the game runs decides the aging by a factor of about 24 at the same peak; the
peak decides it by orders of magnitude; the loss ratio and the time constant by tenths. That is
evidence about the engine's stand-in shape and its defaults, not about any transformer.

Read around the pack as comparators, the three figures stand against the game's founding 0.85
for every unit (the `transformer-share-probe` example at `cd2af07d`). Of the starter city's 24
units serving trip ends, 14 serve homes only, 2 work floor only and 8 both. Steady at the
reference ambient, the city loses 0.2389 units a year at 0.85, 0.1426 at Central Hudson's 0.80
and 0.0094 with each unit at Dominion's mode for its kind, against 0.0061 at the overall mode of
0.46. The 1,560 homes sit on 22 units, 30 to 120 homes a unit, median 60, where KUA's standard
would put them on 520 to 780 units; at the game's mean life for a home unit, that many would
lose 5.2 to 7.8 units a year where the game's 22 lose 0.22. The engine loads a unit against its
own rating, so the lumping moves no unit's aging and changes only how many units there are to
lose. Through twelve rounds of development the homes grow from 1,560 to 1,572 and the work floor
from 42,500 to 42,714 m². On every unit serving one kind only, the trip-end share loads it within
0.1% of its founding load scaled by its homes or floor, so the share decides nothing a size share
would decide differently; the 8 mixed units have no measure of size in common between homes and
floor, and the corpora hold none. That is evidence about the engine and its stand-ins, not about
any transformer.
