---
name: city-engine binding crate
description: The crate that turns pack values and gameplay defaults into the SI parameters sim-core runs on.
type: document
location:
  - kind: file
    value: crates/binding/src/lib.rs
---

Read at commit 4f5a52d, where it moved unchanged from crates/conformance/src/binding.rs. Its
header says it is "the only place that knows both sides: the pack's parameter names and units,
and the SI structs sim-core runs on". It depends on pack and sim-core. Its functions include
idm, stop_decision, mobil, weidmann, smart_growth_pm and active_travel_walking, which turn a
parameter set into sim-core's inputs, and game_micro_idm, game_stop_decision and game_mobil,
which read the game's micro picks from gameplay-defaults.toml and their values from the pack.
conformance and its examples use it as a crate; game uses it too, from f343626.
At 6fabd52 it adds game_meso_flow_density, which reads meso-vehicle-flow-density and, when it
is micro-idm-equilibrium, returns FlowDensity::from_idm on the set game_micro_idm reads; its
comment says that "is the gameplay default `meso-vehicle-flow-density`, not a corpus claim; the
IDM values come from the pack".
At 969a262 it adds bpr, "the BPR volume-delay function's a and b", and game_assignment, "how the
game's macro tier routes trips: to user equilibrium, as the gameplay default
`macro-assignment` names, on BPR arcs whose capacity is meso's for each movement's lanes and
green, as `macro-movement-capacity` names. Both are the engine's; a and b come from the pack's
one BPR set." It requires exactly one BPR set in the pack, and BPR_NODE names
model/bpr-volume-delay-function.yml.
At 906fdf8 it adds start_time_profile, "the share of trips for `purpose` starting in each hour
of the day, `s_<purpose>_h00` to `s_<purpose>_h23`. A set without all 24 hours for the purpose
is refused", and game_demand_profile, "when the game's trips start: the start-time
distribution's set and purpose that the gameplay default `macro-demand-profile` names, as
`<set>/<purpose>`. The pick is the engine's; the shares come from land-use-activity's pack."
START_TIME_NODE names model/nts-2025-weekday-start-time-distribution.yml.
At a332d8a it adds game_trip_distribution, "where the game's trips go: from each of the city's
edge gates to every other gate's exit, in proportion to what that gate sends in, as the gameplay
default `macro-trip-distribution` names. It is the engine's; no corpus exports a trip
distribution." It refuses any value but gravity-without-deterrence, the only one sim-core runs.
At 3b7adb5 it adds game_meso_amber: "How the game's meso tier treats the amber: as micro's
vehicles do, by the stop decision the gameplay default `micro-stop-decision-set` names". It
refuses any value of `meso-amber` but micro-stop-decision. game_assignment now requires
`macro-movement-capacity` to be meso-curve-while-open, where it required
meso-curve-for-its-green.
At cfc82c9 it adds game_route_lane_changes: "Whether a micro vehicle changes lane to reach the
turn its route takes: by MOBIL's safety criterion alone, as the gameplay default
`micro-lane-change-for-route` names. The rule is the engine's; no corpus holds one, and MOBIL
puts route-driven changes outside it." It refuses any value but mobil-safety.
At 509b7e6 it adds game_meso_start_up: "What the game's meso tier charges a vehicle crossing
into a link for reaching speed: the seconds the micro IDM set loses accelerating on an empty
road, as the gameplay default `meso-start-up` names". It refuses any value but
micro-idm-free-acceleration.
At 5652e4c it adds NON_EXHAUST_PM25_NODE, "source-term/road-vehicle-non-exhaust-pm25.yml", and
game_non_exhaust_pm25: "The non-exhaust PM2.5 the game's vehicles emit per vehicle-metre
driven, from the source term's set named by the gameplay default
`emission-non-exhaust-pm25-set`." It reads ef_pm25_road and ef_pm25_tyre_and_brake from the
set and refuses any value but tier-1, "sim-core runs only the speed-free tier-1".
At 888ba53 it adds ITE_NODE, "model/ite-average-rate-method.yml", ite_daily_rate, which
reads `r_<land use>_weekday_daily` and takes the intensity from the rate's unit, and
game_trip_generation: "How many trips the game's sites make: the ITE weekday-daily rates the
gameplay default `macro-trip-generation-rates` names, each as `<set>/<parameter>`, by land
use." It refuses two picks for one land use.

At 7aa631a it adds ITE_TIME_OF_DAY_NODE, "model/ite-2022-weekday-vehicle-time-of-day.yml",
and game_demand_profiles, which gives each land use the ITE set's shares that
`macro-demand-profile` names and, "for a land use that set has no shares for", the start-time
distribution's set and purpose that `macro-demand-profile-without-ite-shares` names; it
replaces game_demand_profile.

At bdcd655 game_non_exhaust_pm25 builds Tier 1 or Tier 2: Tier 2's factors are "each wear's
total suspended particulate factor times its PM2.5 share, with tyre and brake wear scaled by the
set's speed corrections, which take a trip's mean speed". It refuses any set but tier-1 and
tier-2.

At 4d28028 left_turn_gap reads traffic-design's Fambro 1977 permitted left-turn model, set
with-left-turn-lane or without-left-turn-lane by the junction's geometry, as a GapAcceptance of
its critical_gap and its turn headway. "The geometry picks the set, not a gameplay default.
That a macro capacity model's two headways serve as micro's and meso's rule is the engine's
reading; the values come from the pack."

At e5bc612 `game_social_force` gives the game's walkers the social force model on the set
`pedestrian-micro-model` names, "the social force model on the set named by the gameplay
default `pedestrian-micro-model`, with desired speeds drawn from the set's v⁰". τ, σ, R, c,
v^max/v⁰ and v⁰ come from the pack, "and V⁰, U⁰ and 2φ, which the pack omits, from the entries
that quote their nodes"; `unexported` errors once the set has the value. At 649808a it also
requires `pedestrian-walls` to be "impassable", since "sim-core always holds walls".

At e1668f6 `work_mode_choice` reads Model 26W's coefficients from a set by each mode's suffix,
with "vehicles per worker is one term for both shared rides, and the shared" rides given no income
term. `game_work_mode_choice` gives "How the game's workers would choose a mode: Koppelman and
Bhat's Model 26W on the set the gameplay default `macro-work-mode-choice` names, with
`income_bike` from the entry that quotes its node. The pick is the engine's; every other
coefficient comes from the pack." It refuses any pick not under `koppelman-bhat-2006/`, and
`unexported` refuses the bike income entry once the set carries `nl_income_bike`.

At 79cf5ea `person_trip_baseline` gives "NCHRP 758's baseline, from which ITE vehicle trips
become person trips (its Eq. 1)", refusing sets that disagree on transit_base or walkbike_base
and an occupancy outside any set's occ_base. `game_person_trip_baseline` takes "the occupancy the
gameplay default `macro-person-trip-baseline-occupancy` picks within the range the pack holds.
The pick is the engine's; the range and shares come from the pack." `game_shared_ride_3plus_occupancy`
reads `macro-shared-ride-3plus-occupancy`, "no corpus holds one", and refuses a value under 3.

At 58e49c3 `game_social_force` reads every value from the pack: "The pick, leaving out
fluctuations (`pedestrian-micro-fluctuations`) and holding walls (`pedestrian-walls`) are the
engine's; every value, the ellipse step Δt among them, comes from the pack." It no longer
refuses sets other than the 1995 one, and no gameplay default stands in for V⁰, U⁰, 2φ or Δt.

At d547824 it adds idm_free_start, "The a an IDM set gives a queue's head on its start,
where the set carries one", and game_micro_free_start, which returns that a for the game's set
with "the clear distance ahead, front to front, within which a vehicle ends a head's free start:
the gameplay default `micro-free-start-clear-distance`, the finding's 60 m, which the pack
names only in the value's note". It errors if the set carries the a and the default is
missing.

At 9658a63 game_meso_start_up runs either value: "`micro-idm-free-acceleration` accelerates by
the set's a; `micro-idm-free-start-acceleration` by its free-start a, as micro's queue heads
move off". It errors if the set has no free-start a.

At 22f364d game_meso_head_lag reads meso-head-lag: "`micro-idm-free-start-head` holds it back
as a released queue of the micro IDM set falls behind when its head moves off by the set's
free-start a; `none` charges nothing". It errors on any other value, or if the set has no
free-start a.

At 9a634cc binding adds game_meso_giving_way_delay, reading meso-giving-way-delay:
"`adams-lone-driver` charges Adams' delay for a driver with no one queued ahead at the flow it
gives way to, by the movement's own critical gap; `none` charges nothing below capacity." It
errors on any other value.

At a011932 game_meso_giving_way_delay's comment adds "The assignment over meso's movements
charges what meso does."

At ba9e70e game_assignment also checks macro-red-wait: arcs "each charged a lone driver's
mean wait at its red, as `macro-red-wait` names".

At 0fd3144 binding adds game_walk_signals, which reads pedestrian-walk-interval and
pedestrian-clearance-speed in SI, each "must be positive", and game_walker_arrivals, which reads
pedestrian-arrivals an hour as a rate a second and refuses pedestrian-signal-compliance other
than walk-only and pedestrian-route-choice other than shortest: "sim-core's walkers run only"
those.

At 8836487 binding adds game_vehicle_yielding, which refuses vehicle-yielding-to-walkers other
than own-half-or-heading: "the game's vehicles give way only own-half-or-heading".

At 6a0b85e, game_meso_start_up offers `micro-idm-free-acceleration-with-slowing`, the start-up
table at the set's a with StartUp::with_slowing, for a trial; the default stays
`micro-idm-free-start-acceleration`. Set to it, uncommitted, conformance reports "12.79 s from
rest, 2.88 s from the curve's 13.0 m/s at capacity", against 5.95 and 1.22 by the default, and
20 of 39 outcomes pass, all matching the baseline.

At 5d6625b, game_meso_stood_slowing reads the gameplay default `meso-stood-slowing`, `none` by
default, and `micro-idm-slowing-to-a-stand` charges each vehicle that stood queued at a red line
StartUp::slowing_to_a_stand on the game's set. Set to it, uncommitted, conformance reports "9.83
s (gameplay default `meso-stood-slowing`, not a corpus claim; the IDM values are the pack's)", and
20 of 39 outcomes pass, all matching the baseline.

At 9a8038a, game_meso_approach_slowing reads the gameplay default `meso-approach-slowing`, `none`
by default, and `micro-idm-slowing-back-from-a-stand` sets MesoSim::set_approach_slowing on the
game's set. Set to it, uncommitted, conformance names it in its report and 20 of 39 outcomes
pass, all matching the baseline.

At 962c84b, game_meso_head_lag also reads `micro-idm-free-start-head-against-capacity` for the
gameplay default `meso-head-lag`, whose value stays `micro-idm-free-start-head`; it sets
HeadLag::against_capacity on the game's set, its free-start a and the capacity of the curve
`meso-vehicle-flow-density` names. Set to it, uncommitted, 20 of 39 outcomes pass, all matching
the baseline.

At 22077d6 game_vehicle_yielding returns whether a vehicle gives way to a walker heading for the
half beside its lanes: true for own-half-or-heading, the game's value, false for own-half,
"offered for a trial", and it refuses any other value.

At 7751150 game_meso_walker_holds returns whether meso's movements are held for the walkers'
crossings: false for none, the game's value, true for live-crossings, "offered for a trial", and
it refuses any other value.

At 2c2cc0e game_meso_walker_holds names live-crossings the game's value and none "offered for a
trial".

At 915d272 game_let_in reads the gameplay default micro-let-in: true for hold-back, "the game's",
false for none, "offered for a trial", and it refuses any other value.

At 30b8e38 game_fall_in reads the gameplay default micro-fall-in: true for fall-in, "the game's",
false for none, "offered for a trial", and it refuses any other value.

At 2b0ea1b game_heavy_share_land_use_130 reads the gameplay default fleet-heavy-share-land-use-130
as a fraction, refusing a share outside 0% to 100%, and game_heavy_driver gives "`car`, the game's
micro set, with the length of the gameplay default `fleet-heavy-length` and its v0 scaled by
`fleet-heavy-desired-speed-ratio`", refusing a heavy vehicle no longer than a car or wanting more
than its speed.

At b5cc072 aashto_93 reads the equation's nine constants from a set of
model/aashto-1993-flexible-structural-number.yml, and game_pavement reads them from
civic-infrastructure's one set with "the structure every street has, with the serviceability at
which it is worn out"; "A street starts at the equation's reference initial serviceability,
which is the engine's reading. The pack gives S0 only as a range, so a Z_R other than 0 is
refused: it would need a pick of S0 as well." game_esals_per_vehicle reads the ESALs a car and a
heavy vehicle bring, refusing a heavy vehicle that brings no more than a car.

At e51a1bd game_heavy_share_land_use_130 reads land-use-activity's pack, not a gameplay default:
"land-use-activity's weekday daily truck share, ITE's truck rate over its vehicle rate. That a
daily share holds in each hour of the day is the engine's reading; the share is the pack's." It
takes ite-2021/s_130_weekday_daily from the ITE average-rate method and refuses a share outside 0
to 1. game_esals_per_vehicle now reads civic-infrastructure's design-ESAL model, "the heavy
vehicle's the factor the gameplay default `pavement-esal-heavy-factor` names, and a car's its
set's one factor for light vehicles or passenger cars. The pick is the engine's; the factors
are the pack's." Both return the `<set>/<parameter>` each value came from, as a Picked.

At f08e97f game_pavement returns a Design rather than one Pavement. It no longer reads
pavement-structural-number, and reads pavement-design-period-years and
pavement-design-growth-factor, refusing either at 0 or below, as it refuses a Z_R other than
0.

At c3c37e8 game_improvement reads the HERS rule's one set: the deficiency and reconstruction
levels of the functional class pavement-hers-functional-class names, the high-type flexible
gains psrinc, psrrmx and psrrec, and the period pavement-improvement-period-years. It refuses a
rule whose reconstruction level is not below its deficiency level, or that level not below the
resurfaced cap, or no gain or period. "The levels and gains are the pack's; the class and the
period are the engine's."

At f609ea7 binding::game_arterial_improvement reads the HERS levels of the class
pavement-arterial-class names and the share pavement-arterial-share gives, checked to lie from
0 to 1. It and game_improvement share hers_set and hers_rule, which check that a class's
reconstruction level lies below its deficiency level below the resurfaced cap.

At 6c749e3 binding::game_water_mains reads Shamir and Howard's one set (SHAMIR_HOWARD_NODE),
its a as an observed range checked to be positive and per year, with the gameplay defaults
water-main-initial-break-rate, checked positive in 1/(km*yr), water-main-break-coefficient-draw,
which takes only "uniform", and water-main-age-at-founding, checked not negative. "The range is
the pack's; the starting rate, the draw and the age are the engine's."

At f039593 binding::game_transformers reads the C57.91 model's two sets (C57_91_NODE), the
one with b for B, l_normal, m, n, theta_h_ref and theta_a_ref and the one with
delta_theta_to_r for the rated rises and r, an observed range checked positive and
dimensionless, with the units of the temperatures and B checked. It takes the gameplay
defaults transformer-loss-ratio-draw, which takes only "uniform", and transformer-load-per-unit,
checked positive with unit 1. "That the reference ambient is the ambient a transformer runs in,
and that a steady load stands for a day's, are the engine's readings; the values are the pack's
but the load." It returns the type alias Transformers.

At 8640f3d binding reads traffic-design's Webster model (WEBSTER_NODE,
model/webster-optimum-cycle-length.yml) by game_webster, which requires exactly one parameter
set and checks lost_time_coefficient dimensionless and constant in seconds, returning the set's
name and a sim-core Webster. It takes the gameplay defaults webster-green-split, which takes
only "proportional", and webster-design-flows, which takes only "critical-hour-busiest-approach".

At 1d29459 binding reads traffic-design's HCM pedestrian critical gap (PEDESTRIAN_GAP_NODE,
model/hcm-pedestrian-critical-gap.yml) by game_pedestrian_gap, which requires exactly one
parameter set and checks start_up_time in seconds, returning the set's name and a sim-core
PedestrianGap. It takes the gameplay defaults midblock-crossing-wait, which takes only
"adams-lone-walker", and midblock-crossing-speed, which takes only "pedestrian-clearance-speed".
The same commit formats the Webster code, which had merged with cargo fmt's check failing.

At 977a300 binding reads traffic-design's time-to-collision power law (TTC_NODE,
model/time-to-collision-power-law.yml) by game_ttc, which requires exactly one parameter set and
reads its disc_radius, tau0 and preferred_speed, the last required to be a normal distribution,
which it returns as a DesiredSpeed. k comes from the unexported gameplay default
ttc-interaction-strength, refused once the set carries k. The relaxation time is the tau of the
social force set the default ttc-driving-relaxation names after "social-force/". The default
ttc-push-cap takes only "drive-from-rest", and the cap is the mean preferred speed over the
relaxation time. It returns the two sets' names, a sim-core Ttc and the DesiredSpeed.

At cece9b5 binding reads land-use-activity's NCHRP 684 estimator (NCHRP_684_NODE,
model/nchrp-684-internal-capture-estimator.yml) by game_internal_capture, which requires one
parameter set and reads every r_exit_<peak>_<i>_to_<j> and r_enter_<peak>_<j>_from_<i> into an AM
and a PM CaptureRates, refusing a name outside the six uses or the two peaks. It reads the
proximity floor and lines, and checks that the lower line gives one at each full_below_ft and the
floor at each floor_above_ft, to within 0.01; and the screen's site area, floor area and count of
uses. The defaults nchrp-684-use-cap, nchrp-684-proximity-form and nchrp-684-trip-basis must be
scale-pro-rata, lower-line-clamped and vehicle-trips. The PM peak rates are the ITE
r_<code>_weekday_pm_peak picks the default nchrp-684-pm-peak-rates lists as
<use>=<set>/<parameter>, one a use, each with its intensity by unit and the share entering from
ite-<code>-pm-entering-share, read through unexported where the entry is of that kind. It returns
an InternalCapture of the set's id, both peaks, the proximity, the screen and the PeakRates.
ite_daily_rate's mapping of a rate's unit to an intensity moves into a helper both share.

At c4fcc11c binding reads urban-land-markets' pack for the first time. CICCONE_HALL_NODE names
the density production function, and game_density_production reads its one set, requiring gamma
and theta in unit 1 and theta a normal distribution with a mean and sd, and the gameplay default
ciccone-hall-elasticity, which must be gamma. It returns an Agglomeration of the set's id, γ,
θ's mean and sd, and a DensityProduction at γ.

At 20cc0ca7 ARSW_NODE names Ahlfeldt, Redding, Sturm and Wolf's quantitative city, and
game_quantitative_city returns its Arsw from gameplay defaults alone, refusing if the pack
carries the node. It reads arsw-epsilon, -nu, -lambda, -delta, -eta and -rho, each required to be
unexported, converting the decay rates per minute to per second, and
arsw-production-floor-share, -housing-floor-share and -building-land-share, each required to be
absent, setting α, β and µ to one less each share.

At 13481686 PRO_FORMA_NODE names the residual land value pro forma, and game_pro_forma returns
its ProForma from gameplay defaults alone, refusing if the pack carries the node. It reads
pro-forma-developer-profit, required to be unexported, pro-forma-value-over-cost,
-finance-rate and -build-period, each required to be open, and pro-forma-professional-fees,
required to be absent, converting percent to a share, the rate per year to per second and the
period to seconds.

At 957d95fc game_development_step reads development-step from gameplay defaults, required to
be absent, and converts its percent to a share.

At 469de33c game_quantitative_city reads the set arsw-set names from the pack, each estimate
at its normal mean and the three shares as values, and returns the set's id beside the model.
game_pro_forma reads the profit and fees as picks within the pack's bands, refusing a pick
outside one, and the value over cost, finance rate and build period as open defaults; the
landowner's premium goes unread. game_development_step requires an open gap.

At 497a426d game_assignment also reads traffic-design's HCM control delay, set arrival-type-3,
and refuses the pack unless its uniform_delay_coefficient is 0.5 and its f_pa_at_3 and
platoon_ratio_at_3 are 1, so the progression factor is 1, which is the red wait sim-core
charges. HCM_CONTROL_DELAY_NODE names the model.

At e63e0128 game_give_way_at_b_safe reads the gameplay default micro-give-way-at-b-safe,
b-safe or none, and refuses any other value.

At ecdce135 game_assignment no longer reads the control delay. game_control_delay reads
macro-red-wait and, after the same arrival-type-3 check, whose error names the progression
factor, gives none for lone-driver-uniform-arrival and, for hcm-control-delay, the set's id
with k_pretimed, upstream_filtering_isolated and analysis_period in SI.

At f1004db5 game_pedestrian_turns reads the gameplay default macro-pedestrian-turns, giving
none for none and, for hcm-2000, traffic-design's set of that id for the pedestrian-bicycle
adjustment in SI, its bicycle parameters unread, and refuses any other value.
HCM_PEDESTRIAN_TURN_NODE names the model.

At 7f376cec game_block_by_mode_share reads the gameplay default arsw-travel-time, mode-share or
walking, and refuses any other value; game_own_block_time reads arsw-own-block-time, which must
be a gap of kind open, in SI.

At acb956cb game_heat_walking reads WHO HEAT's walking benefit from the pack's one set of the
model, and refuses a pack with more than one; game_heat_commutes reads heat-commutes-a-week,
which must be a gap of kind absent and give a count of 0 or more.
At c07c5632 game_rolling_noise reads CNOSSOS-EU rolling noise's A_R, B_R and A-weighting for
each of the eight octave bands from 63 Hz to 8 kHz from the one set of the source term giving
them, and v_ref from the one set giving it, and refuses a pack where either is given by more
than one set.

At 1526ce63 game_street_costs reads the resurfacing and reconstruction costs of the HERS-ST cost
class a functional class falls in, interstates and other freeways together, other principal
arterials, and minor arterials with collectors, as the cost lines' labels group them, at the
urban area size of street-cost-urban-area-size. It refuses a cost class with more or fewer
than one cost line for either treatment, a cost not a lane-mile, a size the cost does not give
and a resurfacing and reconstruction in different years' dollars.

At 49916516 game_main_renewal reads the replacement level from
water-main-replacement-break-rate, refusing one not in 1/(km*yr) or not above the rate a main is
laid at, and the cost a metre from the lifecycle cost water-main-replacement-cost names at the
key water-main-replacement-cost-key, refusing a cost not a foot or a mile of main.

At ff25eb0e active_travel reads WHO HEAT's relative risk, reference volume and cap for a mode,
walking or cycling, from a set, and game_heat reads both from the pack's one set, refusing a pack
with more than one; game_heat_walking gives way to it.

At 0587bc6f game_water_charge reads the pack's one fixed and one volumetric revenue rate, in one
year, refusing a pack with more of either or with the two in different years, takes the fixed
charge for the meter size the gameplay default water-meter-size names, and converts the
volumetric blocks to m³ and dollars a m³. It reads water-use-per-account in CCF, converted to
m³, and water-accounts-per-dwelling, each refused unless positive in its unit.

At 2d12652a game_property_tax reads civic-infrastructure's one ad-valorem revenue rate,
refusing a pack with more or none, as dollars a dollar, and the value line of urban-land-markets'
pack whose label the gameplay default property-tax-base names, refused unless it is per
dwelling, with the value's year and both nodes.
At 8ebc9e8c game_asphalt_albedo reads urban-environment-health's asphalt pavement albedo term's one
set, refusing a pack with more or none, its initial and seven-year solar reflectances as
fractions, with the years from the gameplay default asphalt-albedo-aged-years, and refuses any
asphalt-albedo-course but linear.
At bc153b57 game_traveller reads the gameplay defaults macro-traveller-income,
macro-traveller-vehicles-per-worker, macro-work-zone-cbd, macro-work-zone-employment-density
per square mile, macro-car-cost-per-km, the three out-of-vehicle and two extra-time entries in
minutes and macro-bike-speed in km/h, refusing a negative value or a bike that does not move;
and game_mode_split_car_time refuses any macro-mode-split-car-time but free-flow.

At cd4536ac work_mode_choice_price_year gives 1990 when the pack's nl_income_transit and
nl_income_walk are both in units of one over a thousand 1990 dollars, and refuses the pack
otherwise; game_cordon_days reads cordon-charge-days-a-year and refuses a value not above 0 or
above 366.

At 6ff5294b game_transformers reads transformer-load-share and refuses any value but
founding-trip-ends.

At 918831c9 game_pavement reads pavement-design-load and refuses any value but founding-esals.

At 64f8f25d game_lden reads lden-hours as three ordered hours of the day and
lden-evening-penalty and lden-night-penalty in dB, and game_road_noise_ihd reads the effect
road-noise-raises-ihd-incidence, refusing a magnitude that is not relative, dimensionless and
per 10 dB, with its threshold from road-noise-ihd-threshold in dB.

At d00a9875 game_speed_limit reads speed-limit-share, refusing any gap kind but absent and a
share outside 0 to 1, and refuses a limit that is not above 0 km/h. game_micro_idm_under builds
the micro IDM set with its v0 the speed drivers choose under a limit if one is given, and the
meso flow–density curve, start-up, head lag, stood slowing and approach slowing are each built
from that set.

At 08374a15 game_pro_forma binds no levy, "one is the player's to set", and game_levy_value
reads the line of urban-land-markets' pack that gameplay default levy-dwelling-value names,
which must be per dwelling, giving its value in dollars of its year, the year and its node. The
lookup is the one game_property_tax makes for property-tax-base, now shared.

binding::game_ledger_index, read at commit fa6ee81a, finds in civic-infrastructure's pack the
price index series whose node the gameplay default ledger-price-index names, and refuses one
that is not an annual average in unit index.

At ef6c1c99 game_asphalt_albedo reads the age of the aged reflectance from the set's seven_year_age,
refusing one not in years, in place of the gameplay default asphalt-albedo-aged-years.
game_non_exhaust_pm25 no longer takes the gameplay defaults. It takes set tier-2, after checking
that tier-1's context says "its decision tree sends vehicle-km disaggregated by speed to Tier 2",
and refuses a pack whose context does not. Its doc says every metre the engine drives has a mean
speed.

At 8f81dc03 game_micro_free_start reads the clear distance from the IDM set's
free_start_clear_distance; game_walk_signals takes the pack and reads the walk from the MUTCD
timing's set; and signal_site_inputs returns the FHWA manual's lost times and HCM 2000's base
saturation flow for the probes alone.

At e26546b9 work_mode_choice reads bike's income term from the set and takes the employment density
terms as given; game_work_mode_choice gives them from the open default, refusing to run if the
pack's set carries density terms again.

At 92ad336c game_internal_capture reads each use's PM-peak share entering as e_<code>_weekday_pm_peak
from the rate's set if it gives one and otherwise from the one ITE set that does, refusing if
none or several do or if the value is not a share, and records the pick in PeakRate's
entering_pick. Office takes montgomery-2024's share beside san-mateo-2025's rate.

At 6864e01c game_pavement reads Z_R and the terminal serviceability from the AASHTO set by the
parameters their defaults name, and the design period, in years, from the design-ESAL set the
pavement-esal-heavy-factor pick names. The subgrade modulus and the growth factor stay defaults.

At 3503c53a game_asphalt_albedo's doc says that a resurfacing restarts the street at the first
reflectance is the set's context; its reads are unchanged.

At 33d6ecd2 the binding adds CTM_NODE and meso_model, which requires the cell transmission model
at meso, and game_meso_merge_shares and game_meso_lane_group_diverge, which refuse any value but
in-proportion-to-offers and lane-group-share. mobil_keep_right reads v_crit from the set and no
longer takes it as an argument.

At 5d50eabf the binding adds MTC_1990_SAMPLE_SET and estimation_sample. game_traveller takes the
travel-demand pack and reads the out-of-vehicle times, the shared rides' extra times and the bike
speed from the sample set; game_shared_ride_3plus_occupancy takes the pack and reads the
sample-set parameter its selection names, refusing a bare number.

At bcdfe582 the binding adds ARSW_AUTHORS_SET and CICCONE_HALL_ZONE_RULE. game_quantitative_city reads
the one set whose context begins "The set the authors use", refusing none or more than one, and
no longer reads arsw-set. game_density_production takes only the pack and sums the relation by γ
once the set's context says a model summing it zone by zone with no capital to move reads gamma.
game_pro_forma reads the bands from the one set carrying developer_profit and professional_fees,
and value_over_cost from the one set carrying it, NAHB's 2024 set, in 1; the finance rate and the
build period are read as unexported entries.

At f9b44eba game_pedestrian_gap reads the critical gap set midblock-crossing-gap-set names, refusing
an id the model lacks, and returns its start-up time and its walking speed, each held to its unit.
It no longer reads midblock-crossing-speed.

At 42dbc87c the binding adds QRFM_NODE and game_heavy_ends_a_dwelling, which reads the QRFM model's
fhwa-1996 set, refuses a truck rate not counted per dwelling, and returns twice the sum of
household_single_unit_daily and household_combination_daily, 0.274 heavy trip ends a dwelling a
day, with the two parameters it read. The doubling, a truck that arrives leaving again, and
leaving the four-tire vans and pickups to drive as cars, are the engine's reading.

At 52587c9b game_asphalt_albedo reads aging_alpha_0, aging_a and aging_b from the set the gameplay
default asphalt-albedo-set names, and no longer reads asphalt-albedo-course or refuses a source
term with more than one set. game_lden takes the pack and reads the exposure LDEN_NODE's
evening_penalty, night_penalty and day, evening and night periods when the pack carries them,
refusing periods that do not start on the hour, do not meet end to start, or are out of order;
game_road_noise_ihd reads the effect's magnitude threshold, in dB, when it carries one. Each
refuses a pack that carries its figures while lden-hours, lden-evening-penalty,
lden-night-penalty or road-noise-ihd-threshold still stands, and otherwise reads the defaults as
before.

At ffeec9a4 game_pavement reads the AASHTO 1993 equation from the one set of the model that
carries it, refusing a model where none or more than one does, and its terminal serviceability
from the set and parameter the gameplay default pavement-terminal-serviceability names as
<set>/<parameter>. game_water_mains reads the set the default water-main-break-set names, not the
model's only set. game_street_build_cost is new: it finds the cost the default street-build-cost
names, refuses one not priced a mile or without a single value, and returns its price year and
its cost a metre with the node and value it read.

At c7decf31 game_pro_forma reads the developer's profit and the professional fees as single
values from the set the gameplay default pro-forma-profit-and-fees names, refusing a
distribution, the value over cost from the one set carrying it, and the finance rate, the build
period and the cost timing as selections, each refused outside the band the set carrying it
exports. game_development_step is retired. game_development_pace is new and returns a round of
development-round-years in seconds and the elasticity a round, the mean of the floor supply
elasticity times the round over the years floor-supply-years spans, with the set it came from.
game_regional_growth now reads its rate from the pack, refused outside the band, and compounds it
a year at a time over the round. game_own_block_time reads own_block_travel_time from the pack,
refusing a unit other than minutes, in place of the default arsw-own-block-time. game_levy_value
is replaced by game_levy_cost, which reads the cost line levy-dwelling-cost names and refuses one
not priced a dwelling or without a single value.

At 8317988e game_trip_distribution reads travel-demand's pack beside the defaults and returns a
TripDistribution, the set and purpose picked, b, c and the feedback's share. It refuses
macro-trip-distribution-form other than singly-constrained, macro-trip-distribution other than a
selection of home-based-work, home-based-other or non-home-based, a pack without
NCHRP_365_GRAVITY_NODE, model/nchrp-365-1998-gamma-gravity-model.yml, or a set without that
purpose's b and c, and trip-distribution-feedback outside 0 to 1. c is carried in SI, per second.
It replaces the check that macro-trip-distribution named gravity-without-deterrence.

At 0340dddb game_mode_split_car_time takes settled-congested and refuses any other value, in place
of free-flow. game_heat_commutes requires heat-commutes-a-week to be a gap of kind unexported, in
place of absent.

At dc75586c game_bend_speed reads bend-speed-cross-slope as a selection of one of the
fastest-path relation's sets, finds the set's parameter with symbol B, requires
fastest-path-speed-radius-coefficient to be a gap of kind unexported in mph, reads A through
`unexported` under the exponent's name with "exponent" replaced by "coefficient", requires A
above 0 and B in (0, 1), and returns the set's id and a CurveSpeed with coefficient A over
0.3048^B in SI. game_bend_radius reads bend-radius as absent, in m, above 0. FASTEST_PATH_NODE
is model/fastest-path-speed-radius.yml.

At 5b159c07 game_design_measures reads the Clifton 2015 urban-context adjustment's set model-i
and its beta_std_intersection_density from the pack, design-buffer-radius through `unexported`
against that set's buffer_radius, above 0, intersection-legs as absent, a count, a whole number
of three or more, and the two elasticities design-vmt-elasticity and design-walking-elasticity
as unexported and dimensionless, finite; it refuses the two the day any effect in the pack has
the design dimension as its cause, naming the deletion owed. DesignMeasures carries the buffer,
the legs, the two elasticities and the set's id with its β_std. CLIFTON_URBAN_CONTEXT_NODE is
model/clifton-2015-urban-context-adjustment.yml and DESIGN_DIMENSION_NODE
built-environment-dimension/design.yml.

At e9ee8a9b game_design_measures reads design's effects from the pack: every effect whose cause
is DESIGN_DIMENSION_NODE and whose measure is VMT_MEASURE_NODE, each required to be a decrease
with a relative, dimensionless, negative magnitude, and exactly one whose measure is
WALKING_MEASURE_NODE, an increase and positive, each carried as DesignEffect with id,
elasticity, tier and basis. It refuses to run while the gameplay defaults still hold
design-vmt-elasticity or design-walking-elasticity, naming the deletion owed, and requires
intersection-legs to be a count whose gap is open on the design node. DesignMeasures carries
the buffer, the legs, the VMT effects, the walking effect and model-i's β_std.

At 50ddd8c2 KerbSplit is Equal or Frontage, Equal by default, and game_kerb_split reads the
gameplay default kerb-split, requiring its gap to be absent and its value to be "equal" or
"frontage", refusing any other.

At 9257b845 KerbSplit's docs name Frontage the game's, and Equal a city's until the game sets
the split and the game's until the kerb-split probe measured frontage; Equal stays the enum's
default and game_kerb_split is unchanged.

At db3d9c6b game_cul_de_sac_radius reads the gameplay default cul-de-sac-radius as
game_bend_radius reads bend-radius, through one game_radius: an absent gap, a value with a
unit converted to SI and above zero.

At f834bcab game_work_floor_values reads the gameplay defaults office-floor-value and
retail-floor-value, each through floor_value: the named line of urban-land-markets' pack, required
to be priced a square foot, converted by its unit to dollars a square metre, with its year and
node; it refuses two lines in different years, as the game books floor for work in one year's
dollars. It returns the office value and node, the retail value and node, and the year.

At ab90a5b2 floor_value is a lookup of the gameplay default's label through floor_value_line,
public, which takes the label and the name to report in an error: the named line of the pack,
required to be priced a square foot, as dollars a square metre with its year and node. It reads
no gameplay default, so the apartment tax probe can measure the pack's apartment line, which
the game applies to nothing.

At 46a043e0 dwelling_value, the property tax base's lookup, is the gameplay default's label
through dwelling_value_line, public, which takes the label and the name to report in an error:
the named line of the pack, required to be priced a dwelling, with its value, year and node. It
reads no gameplay default, so the apartment tax probe can measure the pack's apartment value a
flat, which the game applies to nothing.

At 8837c9d4 game_design_measures also reads the corpus's elasticities to the share of
intersections that are four-way around the pack, through four_way_effect: the gameplay defaults
four-way-vmt-elasticity-ewing-cervero-2010 and four-way-vmt-elasticity-stevens-2017 on the
vehicle-miles measure and four-way-walking-elasticity on walking, each required to be a gap of
kind unexported on the design node or on a pathway the pack's design effects on that measure
name as their mechanism, to carry its span and tier, to be dimensionless and to agree with the
sign the corpus holds, a decrease for all three. Each is read as UnexportedDesignEffect, id,
elasticity, tier, node and span, and refused the day the pack exports a design effect on its
measure whose id or basis names the four-way share ("four-way", "four way" or "4-way"), when the
entry is to be deleted and the pack's read. DesignMeasures carries them as four_way_vmt and
four_way_walking; nothing applies them.

At cb44e0e6 game_traveller reads the sample set's sample_income in 1000 USD1990,
sample_vehicles_per_worker in veh/worker, sample_da_cost_per_mile in cents1990/mi and
sample_da_cost_per_trip in cents1990/trip whenever the set carries them, through a closure
sample_or that falls back to the gameplay default macro-traveller-income,
macro-traveller-vehicles-per-worker, macro-car-cost-per-km or the new macro-car-cost-per-trip
while it does not, refuses the default the day the set carries the parameter ("delete gameplay
default … and read the pack's"), and refuses a value in any unit but the 1990 one, since Model
26W's money is 1990's. Traveller gains car_cost_per_trip, 1990 dollars a trip, from the
per-trip default (0) or the pack. The pack at 3f879794 carries none of the four, so every
reading is the default's and the game's traveller is unchanged.

At c84b3330 the binding adds MTC_1990_SAMPLE_WORKERS_NODE and MTC_1990_SAMPLE_LEVEL_OF_SERVICE_NODE,
SampleValue (id, value in SI, unit, tier, node, span) and SampleTraveller (the traveller and the
four values). game_sample_traveller takes the pack, the defaults and the game's traveller and
reads sample-traveller-income in 1000 USD1990, sample-traveller-vehicles-per-worker in
veh/worker, sample-car-cost-per-mile in cents1990/mi and sample-car-cost-per-trip in
cents1990/trip, each required to be a gap of kind unexported on its node, to carry its span and
tier, to be in that unit alone and to be positive, converted to SI and set into the game's
traveller in place of the four defaults; each is refused the day the estimation-sample set
carries sample_income, sample_vehicles_per_worker, sample_da_cost_per_mile or
sample_da_cost_per_trip ("delete gameplay default … and read the pack's"). Nothing in play
calls it; the traveller probe does, through game::SampleTravellerDefaults.

At 8a40ba37 the binding adds ROAD_NOISE_ANNOYANCE_NODE,
dose-response/guski-2017-road-noise-annoyance.yml, and HIGH_NOISE_ANNOYANCE_OUTCOME,
health-outcome/high-noise-annoyance.yml, and RoadNoiseAnnoyance (the sim-core Annoyance, the
node and the weaker of the three tiers). game_road_noise_annoyance refuses the defaults the day
the pack exports an effect whose measure is the outcome ("delete the road-noise-annoyance
gameplay defaults and read it"), and otherwise reads road-noise-annoyance-curve,
road-noise-annoyance-curve-range and road-noise-annoyance-odds-ratio, each required to be a gap
of kind unexported on the node with span and tier, the curve with no unit, the range in dB and
the ratio dimensionless; three finite coefficients, a range running from a lower level to a
higher, a ratio above 1, and a curve whose share at both ends of the range lies between 0 and
100. Read by game::NoiseExposureDefaults::load.

At 856023b9 game_transformers returns a Transformers struct: sets, thermal, aging, r and tau_oil
as observed ranges (tau_oil read in Minute and returned in seconds), tau_winding (Minute,
positive), load, cycle (gameplay default transformer-load-cycle, gap absent, "steady" or
"trip-ends-by-hour"), peak_draw (transformer-peak-load-draw, gap selection, "median" or
"doe-triangle"), the oil time constant's draw (transformer-oil-time-constant-draw, gap
selection, "uniform"), triangle (transformer-initial-peak-load-triangle, percent to per unit,
0 < lo ≤ apex ≤ hi and lo < hi), per_unit_load (transformer-per-unit-load-range, dimensionless),
measured_peak_mode (transformer-measured-peak-mode), node and tier. The last three are read by a
closure requiring a gap of kind unexported on TRANSFORMER_PEAK_LOAD_NODE,
load-condition/distribution-transformer-peak-load.yml, with span and tier, the tier the highest
of the three; the function refuses them the day any parameter in either C57.91 set has that node
as its source ("delete the transformer peak-load gameplay defaults and read it"). Read by
game::PowerDefaults::load.

At 60d4cc01 PROPERTY_TAX_RATE_NODE (revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml),
PROPERTY_TAX_INSTRUMENT_NODE (revenue-instrument/fort-worth-property-tax.yml) and
DebtServiceRates { levy, operating, debt_service, cap, rate_node, nodes: [String; 2], tier } with
debt_service_share(). game_debt_service_rates(civic, defaults) requires exactly one ad-valorem
revenue ("the pack has N ad-valorem rates; delete property-tax-rate-split and
property-tax-rate-cap from gameplay-defaults.toml and read the split from them"), its node the
rate node, then reads the two defaults by a closure requiring gap Unexported on the named node
with span and tier and unit Percent, converted by Unit::Percent.to_si: the split's two parts, the
first positive, summing to the levy within 1e-9, and the cap at or above the levy; the tier is
the lower of the two. Read by game::DebtServiceDefaults::load.

Re-read at 387c9d91. the_ad_valorem_rate(civic, delete, what) selects the pack's one ad-valorem
rate, which must be PROPERTY_TAX_RATE_NODE's, naming in its refusal the defaults to delete and
what to read from the pack instead; read_around(defaults, id, node, unit, as_) is the
unexported-gap check with span, tier and unit. game_debt_service_rates now uses both.
game_street_revenue(civic, defaults) -> StreetRevenueRates { levy, paygo, per_lane_mile, node,
tier }: street-paygo-rate in Percent, above nothing and below the levy; street-paygo-per-lane-mile
in Thousands, above nothing, to_si giving dollars; tier the lower. paygo_share and per_lane_metre
(by Unit::Mile.to_si) derive from it. Read by game::StreetRevenueDefaults::load.

Re-read at 090aae9e. QuarterlyYear { Mean } is how the game reads a year from a price index series
that prints quarters: the mean of the quarters it prints for the year, the game's step and not the
corpus's, read by nothing in play. game_quarterly_index_year(defaults) -> Result<QuarterlyYear,
String> reads quarterly-index-year through choice_str and accepts "mean" alone, refusing any other
value with "the game reads a year from a quarterly series as the mean of its printed quarters".
game_ledger_index is unchanged and still requires an annual average in unit index. Read by
game::index_year_rule.

Re-read at a0ef8b93. WATER_VOLUME_RATE_NODE and WATER_SERVICE_CHARGE_NODE name the two
civic-infrastructure nodes the water shape defaults are read around. the_water_rate(pack,
component) is the one-rate selection game_water_charge used, now shared. game_water_use_shape(civic,
defaults) -> Result<WaterUseShape, String>, WaterUseShape { indoor, fixed_share, meters, tier }:
refuses a pack whose fixed or volumetric water rate line is not the named node; reads
water-indoor-use-per-account by read_around in HundredCubicFeet, to_si giving m³, above nothing;
water-fixed-revenue-share by read_around in Percent, to_si giving a ratio, above nothing and below
one; meters is the fixed rate's by_key as (key, to_si(value)) in the pack's order, refused when the
rate has no by_key; tier the higher Tier of the two, Tier being Ord with Verified lowest, so the
lower of the two tiers. Read by game::WaterUseShapeDefaults::load.

Re-read at e6ba169b. read_around(pack, defaults, id, node, unit, as_) takes the pack and, after its
unexported-gap, span and unit checks, calls refuse_carried_points(pack, id, node), which collects
the keys of every design point on any revenue line whose source.node is the node and, if any,
returns "the pack carries design points read from {node}, {keys}; delete {id} from
gameplay-defaults.toml and read it from them". Its five callers, the water shape's two, the debt
service closure and the street revenue's two, pass civic. game_water_charge calls
refuse_carried_points for water-use-per-account against the volume rate's node before its
positive() reads. Three game tests push a point onto the pack's lines and read the refusals, the
cap's with its source moved to the instrument node.

Re-read at 8ba96f4c. HersThickness { newsnc1, newsnc2_per_m, bands: Vec<(f64, f64)> }, Debug,
Clone, PartialEq, each band its most forecast ESALs, the last f64::INFINITY, and its thickness in
metres; thickness(esals) is the first band whose most is at least esals, else the last;
sn_floor(esals) is newsnc1 + newsnc2_per_m × thickness. HERS_THICKNESS_BANDS is the six default
ids with their most ESALs, 50,000 to 7,000,000 and unbounded. game_hers_thickness(pack, defaults)
-> Result<(String, HersThickness), String> takes hers_set(pack), refuses when any parameter name
starts with "df_" naming the names carried and the entries to delete, reads each default by
get(id).and_then(as_f64), refuses a thickness not above zero, converts inches by 0.0254, refuses
bands that thin, and takes newsnc1 and newsnc2 by si from the set, the per-inch value converting
to 29.5276 per metre; it returns the set's id. Nothing in the game's load path calls it.

Re-read at c06c2a4a. HERS_THICKNESS_BANDS is now six triples, default id, pack name and most
ESALs, the pack names df_flexible_50000_esal, df_flexible_150000_esal, df_flexible_500000_esal,
df_flexible_2000000_esal, df_flexible_7000000_esal and df_flexible_over_7000000_esal.
game_hers_thickness takes the pack names the HERS set carries and the default ids the file holds;
where the set carries none, each default must give a number and a unit, a unit other than Inch
refuses "{id} is in {symbol}; Table 4-9 states its thicknesses in in", and the value converts by
unit.to_si; where it carries any beside a standing default it refuses naming the names carried
and the entries to delete; where it carries some and not all it refuses "the HERS set carries
thicknesses {carried} and not {missing}; Table 4-9 is read whole"; where it carries all six, each
must be in Inch, refusing by set id and name otherwise, and the value is read by si. The thin
check and the newsnc1 and newsnc2 reads are unchanged. Clippy is clean.

Re-read at 3a74251f. game_pavement reads pavement-subgrade-resilient-modulus-psi through a
block in place of a bare get: it gathers the AASHTO set's parameters named m_r_* as carried. A
numeric entry beside any carried refuses "the equation set {id} carries moduli {carried}; {entry}
must name one of them, not give {v}"; with no unit it refuses "{entry} gives {v} with no unit; the
AASHTO 1993 equation takes M_R in psi"; in a unit other than Psi "{entry} is in {symbol}; the
AASHTO 1993 equation takes M_R in psi"; else it converts by to_si. A string entry must name a
carried parameter, else "{entry} names {name}; the equation set {id} carries moduli {carried}";
the parameter must be in Psi, refusing "{set}/{name} is in {symbol}; …"; and it is read by si.
An entry neither a number nor a string refuses. The pascals convert back by Unit::Psi.from_si
into Design.mr_psi, as the regression takes log10 of M_R in psi. The z_r, years and growth reads
are unchanged. Clippy is clean.

Re-read at 67ef622e. game_walk_signals now reads the clearance speed in two ways. If the MUTCD
timing's set carries clearance_walking_speed it refuses a default beside it, "the pack's set {id}
now carries clearance_walking_speed; delete gameplay default pedestrian-clearance-speed and read
the pack's", refuses the parameter unless its unit is MetrePerSecond, KilometrePerHour,
MilePerHour or FootPerSecond, "{set}'s clearance_walking_speed is in {symbol}; the clearance speed
is a speed", and reads it by si. Otherwise the default must be a number with a unit, "gives {v}
with no unit", in one of the same four, "is in {symbol}", converted by to_si. The walk's reading
and the positivity check are unchanged. Its doc says the pack's parameter is read the day the
pack carries it and the default is refused then. Clippy is clean.

Re-read at 2ebf428e. Two constants name the N(t0) and a nodes of Shamir and Howard's model,
SHAMIR_HOWARD_N_T0_NODE and SHAMIR_HOWARD_A_NODE. MainBreakFits holds cast_iron and ductile_iron
as (N0, a) pairs, age_zero and the weakest tier; game_main_break_fits reads the five defaults by
read_around in PerKilometreYear and PerYear, kept in the pack's units as game_water_mains keeps
its own, requires each above nothing, and calls refuse_carried_parameter, which walks every set
of the model and refuses "the pack's set {set} now carries {name} from {node}, {value} {unit};
delete gameplay default {id} and read the set" when a parameter's source node, unit and value
within 1e-12 match the default's. Its doc says the fits are read by nothing in play. Clippy is
clean.

Re-read at fe7a9850. require_component(cost, id, prices) returns Ok when the line carries no
component or the one the reader prices, and otherwise "{node} is a {component} line; the game
prices {part} — name a {part} line for gameplay default {id}". game_main_renewal calls it with
Renewal on water-main-replacement-cost before the unit check, and game_street_build_cost with
Capital on street-build-cost; both docs say the line is refused the day it carries another part.
game_street_costs, reading the HERS resurfacing and reconstruction lines by prefix, checks nothing.
Clippy is clean.

Re-read at 666b32f0. game_heavy_driver_comparators reads the thirteen held truck figures from
gameplay defaults into HeavyDriverComparators, a freeway truck, a simulator truck, an order-of-2-s
truck, a semitrailer and the Kentucky passenger car equivalent, with the weakest tier of the
thirteen, and refuses each through refuse_carried_parameter the day a set of the IDM model carries
a parameter from the default's node with its value in its unit; TRACTOR_SEMITRAILER_NODE names the
vehicle-type node the pack has no section for. Clippy is clean.

Re-read at b5cfdb6f. game_narrowing_comparators reads four speed falls from gameplay defaults into
NarrowingComparators, each in mph and held in m/s: the rumble strips' fall, the two ends of the
kerbed chokers' falls and Ewing's average over seven narrowings, with the weakest tier of the
four. It refuses a pair of chokers whose smallest fall is not below their largest, and refuses
each fall through refuse_carried_parameter the day a set of any model carries a parameter from
the default's node with its value in its unit; LANE_NARROWING_NODE names traffic-design's
lane-narrowing mechanism, which the pack at ee5badb4 exports nothing from. Clippy is clean.

At afddd516 the binding reads from the re-pinned packs what it read around them. game_bend_speed
reads each fastest-path set's coefficient, the exponent's name with coefficient for exponent,
when the set carries it, required to be A in mph, and refuses
fastest-path-speed-radius-coefficient beside it; game_walk_signals reads the MUTCD set's
clearance_walking_speed, 3.5 ft/s or 1.0668 m/s, and refuses pedestrian-clearance-speed beside
it, and errs when neither gives the speed. game_lden reads the Lden's penalties and periods from
the pack's exposures, and game_road_noise_ihd the heart disease effect's 54 dB threshold,
refusing lden-evening-penalty, lden-night-penalty, lden-hours and road-noise-ihd-threshold.
game_traveller reads the estimation-sample set's sample_income, sample_vehicles_per_worker,
sample_da_cost_per_mile and sample_da_cost_per_trip in their 1990 units into the game's
traveller and refuses the macro- and sample- traveller defaults beside them; SampleValue,
SampleTraveller and game_sample_traveller are deleted with the traveller probe.

At fcc32b02 game_pro_forma_stages reads ProFormaStages from the pro forma: approval_period's
observed range as its two ends, and lease_up_to_half and lease_up_to_nine_tenths as single
values, each from the one set carrying it, required in mo and held in s, with the node, span and
tier of each in sources. It chooses nothing from gameplay defaults, and nothing in play reads it.

At 851a02b3 TripDistribution carries doubly, and game_trip_distribution reads
macro-trip-distribution-form as singly-constrained or doubly-constrained, refusing any other;
gameplay defaults still give singly-constrained.

At 6aa8af8f game_work_floor reads WorkFloor from three gameplay defaults, each required in its
own unit and above zero and held per m²: per_floor_area from macro-office-workers-per-floor-area
in 1/(1000 ft^2 GFA), per_leasable_area from macro-retail-workers-per-leasable-area in
1/(1000 ft^2 GLA), and most from macro-work-zone-employment-density-most in
employees/commercial-industrial acre. game_traveller's employment density is now the one for
work zones beyond the city's blocks.

At 2691ed98 the binding reads from civic-infrastructure's pack at 6024615 what it read around it:
the rate split and the Charter cap, the PAYGo portion, the billed water and sewer volumes and the
fixed revenue target by key from each revenue line's design points, and HERS's six thicknesses
in inches from the HERS-ST set. refuse_carried_points asks whether a carried point stands for the
default rather than refusing on any point from the node, so the PAYGo ceiling a lane-mile stays a
default beside the lane-miles. pavement-subgrade-resilient-modulus-psi is read as a selection of
the AASHTO set's moduli, refusing a name the set does not carry and a number beside them.
