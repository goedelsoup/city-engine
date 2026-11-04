# Prompt for civic-infrastructure: the ESALs a car and a heavy vehicle bring

**For:** a session working in civic-infrastructure. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** civic-infrastructure at `c1272101`, the engine's pin: its
`load-condition/traffic-loading-esal.yml` and `model/aashto-1993-flexible-structural-number.yml`,
and the pack's one parameter set for the model.
**Status:** carried over to civic-infrastructure by its maintainer on 2026-11-04, and not yet answered
at the engine's pin. city-engine wrote nothing to civic-infrastructure.

---

city-engine runs the AASHTO 1993 flexible equation from civic-infrastructure's pack. It turns the
ESALs a street has carried into the serviceability it has lost. The engine counts each link's
ESALs as the times vehicles drove its length, times the ESALs one such pass brings. For that
last factor the engine has only gameplay defaults: 1 ESAL a heavy vehicle and none a car
(`pavement-esal-per-heavy-vehicle`, `pavement-esal-per-car` in `gameplay-defaults.toml`).
Nothing here is a claim about pavements. It is about what the pack lets an engine run.

## What the corpus already says

The traffic-loading node reads: axle loads "are converted by load-equivalency factors that rise
roughly with the fourth power of axle load … so heavy vehicles dominate the total and passenger
cars contribute almost nothing [inference]". It gives no factor for any axle or vehicle, and the
pack exports no load condition. The node also says vehicle volumes and mix "come from
travel-demand and traffic-design".

## What the engine asks

1. Can the corpus hold the ESALs a pass of a typical vehicle brings, by class: a passenger car,
   a single-unit truck, a tractor-semitrailer, a bus? Truck factors as a state DOT or FHWA
   tabulates them would do, with the axle loads and structural number they assume.
2. If a class's factor turns on its load (empty against full), can the node say so, and give
   the factor at a stated load?
3. Would the corpus export those factors, or the AASHTO load-equivalency factors they come from,
   in the pack, so the engine can drop the two defaults?

## Engine evidence

At the defaults, in the game's starter city with its industrial parks sending a fifth of their
trips by heavy vehicle (itself a gameplay default), the busiest links would carry a pavement of
structural number 4.61 to a serviceability of 2.5 in about 54 years if the rate of the last five
of its first ten game minutes held day and night (the viewer's wear overlay and its test, at
`8f52d78`). That figure is
evidence about the engine and its defaults, not about any street, and it scales directly with
the ESALs a heavy vehicle brings.
