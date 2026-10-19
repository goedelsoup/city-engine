# Scenario kinds

The scenario kinds the conformance harness runs, the models each runs on, what it reads from
the scenario and the parameter set, and the measures it gives. A corpus binds a fixture to the
engine by writing a scenario of one of these kinds, with these parameter names. Each scenario
parameter is a corpus value like any other: a value, a unit, a tier and a verbatim span.

A fixture whose scenario lacks an input is recorded as not runnable, with the input named,
rather than run on a guess. All measures are in SI; ratios and shares are fractions.

## Traffic (traffic-design)

| Kind | Model | Scenario parameters | Measures |
|---|---|---|---|
| `idm-ring` | `model/intelligent-driver-model.yml` | `ring_length` (m), `cars`, `perturbation` (m), `seed`, `time_step` (s), `duration` (s), `window` (s) | `equilibrium_speed`, `mean_speed`, `speed_sd`, `min_speed`, `max_speed`, `stopped_max`, `wave_speed` |
| `speed-density-curve` | `model/weidmann-speed-density-function.yml` | none | `peak_specific_flow`, `density_at_peak`, `speed_at_peak` |
| `speed-density-point` | Weidmann | `density` (1/m²) | `speed` |
| `level-bottleneck` | Weidmann | `width` (m) | `bottleneck_specific_flow` |
| `level-bottleneck-widths` | Weidmann | `width_min`, `width_max` (m) | `bottleneck_flow_per_width` |

## Land use and activity (land-use-activity)

### `smart-growth-site`

Runs on `model/handy-2013-smart-growth-adjustment.yml` and
`model/handy-2013-re-estimated-pm-adjustment.yml`, for the PM peak.

- **`sgf`** (`index`, required): the site's smart-growth factor; 0 at the calibration mean.
  It is required even at the mean, so that an empty site never runs.
- **One parameter per land-use or setting dummy** (`1`, value 0 or 1), named as the model's
  coefficient without `b_` and `_pm`: `office`, `residential`, `coffee_shop`,
  `university_1mi`, …. Leave out a use the model has no coefficient for: that use is its
  reference category, and giving it as 1 is an error.

From the parameter set it reads `b0_pm`, each `b_<dummy>_pm`, and the SGF coefficient `b1_pm`
(`ln/index`) when `sgf` is not 0.

**Measure:** `ratio_to_ite_vehicle_trips` = exp(b0 + b1·SGF + Σ b·dummy).

### `infill-site`

Runs on `model/nchrp-758-person-trip-conversion-adjustment.yml`.

Scenario parameters:
- **`ite_land_use`** (`1`): the ITE land-use code, e.g. 710 for general office or 820 for
  shopping centre;
- **`near_rail`** (`1`): 1 for the rail context, 0 for bus;
- **`occ_base`** (`persons/veh`), **`transit_base`** and **`walkbike_base`** (`1`): the
  baseline. Each falls back to the parameter set's value when the scenario leaves it out and
  the set gives a point value. A distribution in the set is not drawn from, so `occ_base`
  must come from the scenario while the set gives it as a range.

From the parameter set it reads `occ_`, `transit_` and `walkbike_infill_<code>_<rail|bus>_<set>`,
where `<set>` is the set's id with `-` as `_`, e.g. `occ_infill_710_rail_table_5_1`.

**Measure:** `ratio_to_ite_vehicle_trips` = [(1 − T_infill − W_infill) / Occ_infill] ÷
[(1 − T_base − W_base) / Occ_base].

## Environment and health (urban-environment-health)

### `active-travel-volume`

Runs on `model/who-heat.yml`, for walking.

- **`walking_volume`** (`min/week`): the population's mean walking volume.

From the parameter set it reads `rr_walking`, `reference_volume_walking` and
`benefit_cap_walking`.

**Measure:** `risk_reduction` = min((1 − RR) × volume / reference, cap).
