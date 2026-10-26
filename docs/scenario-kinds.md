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

### `signal-queue-discharge`

Runs on `model/intelligent-driver-model.yml`, on the micro tier: one through lane, its line
green at the start of each fixed cycle, an empty exit past it, and cars fed at a steady
headway. The scenario says how a queue is counted and how long the cycle is; the rest of the
street the queues form on is the harness's, from the `signal-discharge-*` rules in
`conformance/harness.toml`, since a discharge finding need not record its signal phases. Which cars stop when the line turns is
decided by Gazis–Herman–Maradudin's x_c on the GHM set the rule
`signal-discharge-stop-decision-set` names.

Scenario parameters, all required:
- **`standing_speed`** (m/s): a car stands below it;
- **`head_standing_time`** (s) and **`head_distance`** (m): a queue's head is a car that stood
  at least this long with its front within this distance of the line; the queue begins when
  it moves off;
- **`move_off_within`** (s): a car behind the head is in the queue's run while it stood on the
  approach before the head moved off and moved off within this time of the car ahead;
- **`held_past_line_window`** (s): a car that stands within this time of its rear crossing
  the line is dropped from the run, with every car behind it;
- **`min_through_cars`** (veh): a run shorter than this is not counted;
- **`first_position`** (1): the first position, from 1 at the head, whose headway counts;
- **`cycle_length`** (s): the line's cycle; its green is the rule `signal-discharge-green`.

Headways are timed rear to rear at the line, interpolated within a step.

**Measures:** `mean_discharge_headway` (s), every counted headway pooled over queues;
`discharge_headways` and `discharge_queues`, how many of each were counted.

### `onramp`

Runs on `model/mobil-lane-changing.yml`, on the micro tier, from `c3bcbda`. It is built for
the source run behind traffic-design's held-out fixtures `mobil-onramp-peak-rate-p0` and
`-p1`, and no fixture in the pinned pack names it yet. A two-lane road has an on-ramp. At the
ramp, a merge lane joins on the kerb side and ends at a standing vehicle. Through vehicles do
not change into the merge lane. Ramp vehicles follow it toward that vehicle and change out
of it by MOBIL's incentive at p = 0, in place of the scenario's p (harness rule
`onramp-ramp-merge`, `by-incentive-at-p0`; `change-when-safe` moves them out whenever it is
safe instead). Vehicles of two classes enter each main lane and the ramp at a regular headway
(`onramp-arrivals`, `regular`; `random` makes each entry a Poisson stream). The main-road inflow is swept,
one run per step, with each run on its own seed.

From the parameter set it reads MOBIL's `b_safe` and `delta_a_th`. It runs the symmetric
rules, which the source's run used, so it does not read `delta_a_bias`. Everything else is in the scenario.

Scenario parameters, all required:
- **`road_length`**, **`ramp_position`** and **`merge_length`** (m): the main road, where
  the merge lane begins, and how long it is;
- **`inflow_min`** and **`inflow_max`** (`veh/h`, per main lane) and **`ramp_inflow`**
  (`veh/h`, the ramp in all): the sweep runs from the first to the second in steps of
  `onramp-inflow-step`;
- **`politeness`** (`1`): MOBIL's p for every vehicle;
- **`time_step`** (s);
- **`section_start`**, **`section_end`** (m), **`cell_length`** (m) and **`cell_duration`**
  (s): the measuring section, before the ramp, and its cells;
- **`time_headway`** (s), **`max_acceleration`**, **`comfortable_deceleration`** (m/s²) and
  **`jam_distance`** (m): the IDM values both classes share, named as in an IDM set;
- **`car_v0`**, **`truck_v0`** (m/s or km/h), **`v0_spread`** (`1`), **`car_length`**,
  **`truck_length`** (m) and **`truck_share`** (`1`): the two classes, each vehicle's v0
  being its class's times a uniform draw in 1 ± `v0_spread`;
- **`acceleration_exponent`** (`1`) and **`jam_distance_sqrt_term`** (m): the IDM's δ and s1.

The ramp's length before the merge lane is a harness rule, since the source does not state
it. So are the warm-up, the counted duration, the seed, the density interval and the fewest cells an
interval needs.

A lane change counts in a cell when it is completed on the main road inside the section.
Both lanes count together, per metre of road. A cell's density is its mean number of
vehicles over its time, per metre and lane. Cells from every run are pooled and grouped by
density in intervals of `onramp-density-interval`, from 0. Each interval with at least
`onramp-min-cells` cells has a rate, the mean of its cells' rates.

**Measures:** `peak_lane_change_rate` (1/(m·s); a fixture in `1/(h*km)` converts to it), the
highest interval rate; `density_at_peak` (1/m per lane), that interval's lower bound;
`cells`, how many were pooled; `vehicles_left_waiting`, how many could not enter by the end
of their run, summed over runs.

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
