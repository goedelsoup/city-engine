# Prompt for urban-environment-health: what its source terms need to run

**For:** a session working in urban-environment-health. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-environment-health at `cd5c3380`, the engine's pin:
`source-term/road-vehicle-non-exhaust-pm25.yml`, `source-term/cnossos-rolling-noise.yml`, and
the engine pack built from them.
**Status:** draft, not yet carried over.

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
  `ef_tsp`, Tier 2 gives no road-wear PM2.5 at all.
- **The tyre and brake speed factors stop at 40 km/h.** The node says "scaled by speed: 1.39
  and 1.67 below 40 km/h" and nothing at or above it. The engine's vehicles run free at
  19.99 m/s, about 72 km/h, where Tier 2 as exported has no factor.

## What the engine asks

1. Does the guidebook give a road-wear TSP factor for passenger cars at Tier 2, and can the pack
   export it beside `f_r_pm25`?
2. Does the guidebook give the tyre and brake speed correction at 40 km/h and above, and can the
   pack export it, as a function of speed or as values by speed band?
3. Should the `tier-2` set say which car it is for? The node's 0.0045 and 0.0048 g/km are for
   "a medium petrol or diesel car", tagged `[inference]`.

## A second source term the engine cannot yet run

`source-term/cnossos-rolling-noise.yml` gives rolling noise as
"L_WR = A_R + B_R·lg(v_m/70 km/h) + ΔL_WR" and says its coefficients are for category 1 from
Table F-1. The pack's `eu-2015` set exports `k_m`, `source_height`, `tau_ref` and `v_ref`, but no
A_R or B_R in any octave band. Could the pack export category 1's A_R and B_R by band?
