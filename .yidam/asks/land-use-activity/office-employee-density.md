---
pin: 3a58d626e2d09e0172118f5bc2e079462921fc47
status: open
---
# Prompt for land-use-activity: export ITE 710's employees per 1,000 sq ft GFA

**For:** a session working in land-use-activity. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** land-use-activity at `3a58d626`, the engine's pin:
`land-use/general-office-building.yml`, `land-use/shopping-center.yml`,
`land-use/general-light-industrial.yml`, and `.yidam/capabilities/engine-pack.py`.
**Status:** drafted in city-engine's own-work-density Extraction. The engine's half is done: from
city-engine `6aa8af8f` it reads the office figure around the pack as an unexported gameplay
default quoting the node's span. Ready to carry over. Not yet carried over.

---

city-engine hands travel-demand's Model 26W, a work mode choice model, the employment density of
the zone a trip ends in. Its city holds floor, not employees, so it needs a number of employees
a floor area to turn one into the other. Nothing here is a claim about offices or workers. It is
about what the pack lets an engine run.

## What the corpus already says

The general office building node holds, at `[verified]`, that where ITE 710's sites reported both
area and employees, "the average was 3.3 employees per 1,000 sq ft GFA, about 300 sq ft each",
consistent through the 1980s, 1990s and 2000s, and holds at `[open]` whether office space a worker
has changed since, since no site counted in the 2010s reported both. The pack exports the
office's trip rates per 1,000 sq ft GFA and carries nothing of the density.

The shopping center node indexes ITE 820's rates to a centre's GLA and gives no employee count.
The light industrial node gives about 0.9 employees per 1,000 sq ft at `[inference]`, from two
averages that need not come from the same sites.

## What the engine does

From city-engine `6aa8af8f` a trip ending on a city block hands Model 26W that block's own
density: its offices' gross floor at 3.3 employees per 1,000 sq ft GFA, read from the node as
the gameplay default `macro-office-workers-per-floor-area` in the schema's existing unit
`1/(1000 ft^2 GFA)`, and its retail's leasable floor at the same figure, the default
`macro-retail-workers-per-leasable-area`, labelled as standing in for a figure no corpus the
engine reads gives. The workers are over the block's land between street centrelines. A trip
ending at a gate keeps travel-demand's median, 24 employees per commercial/industrial acre.

## What the engine asks

1. Would the capability export the 3.3 employees per 1,000 sq ft GFA at the node's `[verified]`,
   for example as a property of the office land use or a scenario parameter beside
   `ite_land_use`, in `1/(1000 ft^2 GFA)`?
2. Does the corpus hold, or would it look for, employees a floor area of retail, per 1,000 sq ft
   GLA, for a shopping center or any retail use? The engine takes the office figure for retail
   until one comes.
3. Would the corpus export the light industrial node's 0.9, once it is read from one sample? The
   engine builds no industrial floor and reads nothing of it now; it asks only so that the
   question is held in one place.

## Engine evidence

The probe `work-density-probe` (`cargo run --release -p game --example work-density-probe`,
city-engine `ccf905a3`) prints the density each work block hands the model in play: 99.8 to 224.6
employees a commercial/industrial acre on the starter city and 220.6 to 283.3 after a hundred
rounds of development, against the 24 every block took before. Split at these, the city's
commutes carry 17.9% fewer vehicles a worker on the starter city and 29.5% fewer on the grown
one, nearly all of it driving alone turning into walking. Those figures are evidence about the
engine and its city, not about any office or city.
