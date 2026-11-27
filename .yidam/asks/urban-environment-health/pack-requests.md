---
pin: b2725ff506d6328122a55a470d2a65c29355595c
status: answered
answered_at: b2725ff506d6328122a55a470d2a65c29355595c
---
# Prompt for urban-environment-health: what its source terms and AirQ+ need to run

**For:** a session working in urban-environment-health. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-environment-health at `cd5c3380`, the engine's pin:
`source-term/road-vehicle-non-exhaust-pm25.yml`, `source-term/cnossos-rolling-noise.yml`,
`model/who-airq-plus.yml`, `exposure-pathway/traffic-pm25-mortality.yml`, the parameter nodes
behind them, the engine pack built from them, and its `engine-pack-omissions.yml`.
**Revised:** the first version asked for a road-wear factor and CNOSSOS coefficients the corpus
already holds. The questions below ask what keeps them out of the pack instead.
**Status:** answered at urban-environment-health `0a01d4fc`, the engine's re-pin, except for the
CNOSSOS units and which car the `tier-2` set is for. The pack exports EF_R as g/(veh*km),
`[inference]`. The tyre and brake speed corrections now run to every speed, on the mean trip
speed. The pack exports their constant values below 40 and above 90 and 95 km/h and the
intercepts between. It leaves the two slopes out as "unit 'unstated'", though their nodes infer
per km/h. The PM2.5 pathway now says dispersion, the whole annual mean, a baseline incidence and
a population at risk lie outside it, a scenario's to bring. The CNOSSOS A_R and B_R are still
left out as unstated. Nothing has been written to urban-environment-health.

**Answered**, read at urban-environment-health `b2725ff`, its main, in city-engine's asks-refresh
Assessment; every answer is in the pack the engine pins at `f370452`. Question 1: EF_R is per
vehicle-kilometre, 0.015 g/(veh·km). Question 2: the two slopes the status above says were left out
are exported in 1/(km/h), −0.027 and −0.00974, and V is the mean trip speed. Question 3: the tier-2
factors are each one class, the medium ICE passenger car. The CNOSSOS A_R and B_R coefficients are
exported in dB, all sixteen, from set `eu-2021`, Delegated Directive 2021/1226, not `eu-2015`, with
eight A-weighting corrections. Questions 4 and 5 stay answered as asked, AirQ+ supplying a relative
risk and a cut-off and no baseline incidence or population. Nothing is left to carry over.

---

city-engine reads urban-environment-health through its engine pack. From `5652e4c` it runs
the first of the pack's source terms: every vehicle the engine drives emits non-exhaust PM2.5
at the `tier-1` set's road-wear factor, 0.0041 g a vehicle-kilometre, plus its tyre-and-brake
factor, 0.0093, on every metre it drives. The engine picked `tier-1` as a labelled gameplay
default, `emission-non-exhaust-pm25-set`, because it cannot run `tier-2` as the pack exports
it. The engine figures below are evidence about the engine. They are not evidence about
streets or air, and they are not offered as claims for this corpus.

## Why the engine is asking

The engine's tiers already know each vehicle's speed on each link, and the node says speed
matters in town: "Below 40 km/h they become about 0.0062 and 0.0080, so in urban driving brake
wear is the larger of the two." Tier 1 cannot show that, since it has no speed in it. Over ten
minutes of the engine's starter city at its busiest hour, the engine's two traffic tiers drive
692.9 and a mean of 688.8 vehicle-kilometres, about 9.3 g of PM2.5 at Tier 1. At the Tier 2
factors below 40 km/h the tyre and brake share would rise by about half. That is arithmetic on
the node's own figures, not an engine result.

## What the pack's `tier-2` set holds, and lacks

The set exports `ef_tsp_b` 0.0122, `ef_tsp_t` 0.0107, the PM2.5 fractions `f_b_pm25` 0.39,
`f_r_pm25` 0.27 and `f_t_pm25` 0.42, and the speed factors `s_b_v_below_40` 1.67 and
`s_t_v_below_40` 1.39. Two things stop it running:

- **Road wear has a PM2.5 fraction but no TSP factor.** With `f_r_pm25` and no road-wear
  `ef_tsp`, Tier 2 gives no road-wear PM2.5 at all. The corpus holds the factor,
  `parameter/road-vehicle-non-exhaust-pm25-ef-r-tier-2.yml`, 0.015 g/km, but the omissions
  file leaves it out with "unit 'g/km' with no per-vehicle statement on the node", since the
  node holds open "Whether the road-wear factor is per vehicle-kilometre, as the tyre and brake
  ones are".
- **The tyre and brake speed factors stop at 40 km/h.** The node says "scaled by speed: 1.39
  and 1.67 below 40 km/h" and nothing at or above it. The engine's vehicles run free at
  19.99 m/s, about 72 km/h, where Tier 2 as exported has no factor.

## What the engine asks

1. Is the road-wear factor EF_R per vehicle-kilometre? If the chapter settles it, the pack can
   export it beside `f_r_pm25`.
2. Does the guidebook give the tyre and brake speed correction at 40 km/h and above, and can the
   pack export it, as a function of speed or as values by speed band?
3. Should the `tier-2` set say which car it is for? The node's 0.0045 and 0.0048 g/km are for
   "a medium petrol or diesel car", tagged `[inference]`.

## A second source term the engine cannot yet run

`source-term/cnossos-rolling-noise.yml` gives rolling noise as
"L_WR = A_R + B_R·lg(v_m/70 km/h) + ΔL_WR". The pack's `eu-2015` set exports `k_m`,
`source_height`, `tau_ref` and `v_ref`. The corpus holds category 1's A_R and B_R in all eight
octave bands, but the omissions file leaves all 16 out with "unit 'unstated': the cited source
states no unit for it". The A_R nodes add "The table states no unit; L_WR is a sound power level
in dB." Can the corpus settle their unit, so the pack can export them?

## The stage between emission and AirQ+

The pathway's chain runs "non-exhaust and exhaust PM2.5 per veh-km → dispersion to the
residential annual mean → inhaled dose → raised natural-cause mortality". The engine now
produces the first link, grams a link. AirQ+, the model the pack exports for the rest, "takes
concentrations as given, so the emission and dispersion stages of a pathway are outside it".
Nothing in the pack, nor any node in the corpus at the pin, carries the dispersion stage. AirQ+
also counts exposure above a cut-off, so it needs the whole annual mean, not traffic's
increment alone, and it needs a baseline incidence and a population at risk. The pack exports
none of those. The engine will not supply them itself (see its decision
`design-decision/no-concentration-from-engine-emissions.yml`), since every input to the health
figure except the relative risk would then be the engine's.

4. Does the corpus mean to hold a dispersion stage for this pathway, from emissions along roads
   to the annual mean where people live? If not, should the pathway say the stage lies outside
   it, as the AirQ+ node does?
5. Does it mean to hold a background annual mean, a baseline incidence and a population at
   risk that an engine could run AirQ+ on, or are those inputs a scenario must bring?
