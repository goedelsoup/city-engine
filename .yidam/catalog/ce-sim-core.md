---
name: city-engine sim-core crate
description: The simulation core's crate root, whose module comment names each model module and the fidelity tier it serves.
type: document
location:
  - kind: file
    value: crates/sim-core/src/lib.rs
---

Read at commit 2657591. The crate is "deterministic, fixed-step and headless", holds model
implementations over plain SI parameters, "knows nothing of corpora, packs or rendering", and
declares nine modules: discharge, handover, health, idm, micro, network, pedestrian, rng and
trips. Its comment says "`idm` and `micro` serve micro, on the lane graph in `network`, and
`discharge` measures queues at its stop lines". Its Cargo.toml lists no dependencies. Corpus
nodes citing it name the module file they read beside it.
At 2657591 micro.rs gives a StopLine an amber after its green, "lawful" to go through, and
records on each Crossing whether the line was amber or red; StopDecision::dilemma_free_amber
returns "Gazis, Herman and Maradudin's τ ≥ δ + v/(2a) + (w + L)/v". MicroSim::add_conflict
names "the point where the paths from the ends of lanes `a` and `b` cross", and the log keeps
a Conflict for each arrival there after the crossing stream used it, with the
post-encroachment time "to the step; 0 if the first was still on it". The module comment says
"Nothing steers by a conflict point". Every pre-existing stop line, in sim-core and in
conformance, takes an amber of 0. The tests
an_amber_as_long_as_gazis_herman_and_maradudin_ask_leaves_no_one_crossing_on_red,
crossing_streets_with_no_signal_run_into_each_other_at_their_conflict_point and
signals_with_an_all_red_hold_the_post_encroachment_time_above_it pass, 31 in all.
At ad4546d MicroSim keeps each lane's predecessors, and a lane change with no follower behind
the changer in the new lane takes as its follower "the vehicle nearest the end of a lane before
`lane` whose route goes on into `lane`", judging room and b_safe on the gap across the
junction; one "that stops at its own line before the junction is not held by this one". The
test a_change_is_refused_in_front_of_a_vehicle_about_to_cross_into_the_new_lane, which fails
without the change, passes, 32 in all.
At 3879b3e the crate declares a tenth module, meso, and lib.rs says "`meso` loads the same
graph as a cell transmission model". meso.rs says each link "is cut into cells at least as long
as the fastest wave travels in one step, so no vehicle crosses a cell in a step", that "flow
and density are related by one flow–density curve per lane, tabulated from a car-following
model's uniform equilibrium", and that "vehicles are counted, not followed: a cell holds a
number of vehicles, split by the movement each will take out of the link, and a vehicle
entering a link is assigned a movement by the link's turning fractions. Routes are not kept
past a junction." At a junction "each movement draws on the last cell's demand in proportion
to the vehicles bound for it, up to its own lanes' capacity while its stop line is green, so a
held movement does not hold the others until its vehicles fill the cell". MesoSim::new panics
on a link "shorter than one" cell; add_stop_line takes the micro tier's StopLine. Eleven new
tests pass, among them vehicles_are_conserved,
a_red_line_queues_back_to_jam_and_holds_the_source,
a_saturated_line_serves_capacity_for_its_share_of_green and
a_held_movement_lets_the_others_go_until_its_vehicles_fill_the_cell, 43 in all.
At a4f910c the crate declares an eleventh module, lens, and lib.rs says "`lens` runs micro
inside a cordon and meso beyond it, with `handover` carrying vehicles across". micro.rs says
"a lane may be outside: the run does not drive it. A vehicle whose front crosses into an
outside lane leaves the run and is handed off, and a vehicle looking into one sees what its
caller says is there, a leader at a gap and speed or open road". meso.rs says "a link may be
held: the run does not load it, because another tier drives it. A held link takes in what its
caller says it has room for, and what it takes is kept for the caller to collect rather than
put in cells; vehicles the caller hands back onto a link that is not held wait to enter its
first cell as a source's do"; MesoSim::hold returns "the vehicles that were in each of its
cells", and release loads them again by position. lens.rs says "meso loads the whole city and
holds the links inside the lens; micro drives those links and treats every other lane as
outside", that a vehicle meso sends in "spawns at the micro model's equilibrium speed for the
density it came from (`handover::spawn_speed`), no faster than the gap ahead allows", that
micro vehicles approaching the cordon "see, beyond it, a leader at the spacing and equilibrium
speed of the meso density there, so queues spill back across it", and that "vehicles are
conserved; identities and routes are not. Each crossing waits on the other tier's clock, for up
to about a meso step." A spawned vehicle's route "is drawn link by link from meso's turning
shares until it leaves the lens, over only those movements its lanes can reach"; when the lens
moves, "a link leaving it gives its micro vehicles to meso's cells by position, and a link
entering it turns its cells' counts into micro vehicles spread through those cells". The
boundary leader "stands a standstill gap nearer than that spacing puts it, so that at jam a
follower stops that gap short of the line rather than on it, where any creep would hand it into
a full link". MicroSim::insert no longer puts a vehicle "in front of a vehicle on a lane
leading into `lane` that would then be within s0 of it, or could not brake to its speed at b
in time", and a lane change with no follower in the new lane "counts as its followers the
vehicles about to cross into that lane from each lane at the junction behind", where at
ad4546d it counted only the nearest. Twelve new tests pass, among them
a_vehicle_crossing_into_an_outside_lane_is_handed_off,
a_held_link_takes_only_its_room_and_keeps_what_it_takes_for_collection,
holding_and_releasing_a_link_keeps_its_vehicles, traffic_crosses_the_lens_and_is_conserved,
a_queue_beyond_the_lens_spills_back_through_it, moving_the_lens_keeps_every_vehicle,
insert_leaves_room_for_a_vehicle_coming_off_the_lane_behind and
a_vehicle_standing_at_a_red_on_another_lane_in_does_not_hide_one_arriving, which fails without
the change, 55 in all. light_traffic_takes_about_as_long_with_the_lens_as_without holds a
three-link road at a 10 s headway, the middle link in the lens, to no faster than meso alone
and under 3 s slower; it ran 32.2 s against meso's 29.7 s.
At a27490d the crate declares a twelfth module, assign, and lib.rs says "`assign`, `trips` and
`health` serve macro". assign.rs routes "trips between links, routed over the network so that
no trip could arrive sooner by another route, at the costs the routes' own flows give". Its
network is "a set of arcs, each a way through one link and out by one movement, or out of the
network", each costing "its free-flow time slowed by the BPR volume-delay function at its flow
over its capacity", in "its travel-time form: t = t₀·(1 + a·(v/c)ᵇ)". Routes are found "by
Frank–Wolfe: all trips on their cheapest routes, then a step toward the cheapest routes at the
new costs, as long a step as lowers Beckmann's objective most, until the relative gap closes",
and "which assignment to run is the caller's; this module knows nothing of where trips or the
BPR values come from". What meso takes from it "is each link's turning shares, and routes
belong to the trips that produced them, not to the vehicles meso loads". assign::arcs gives
"one for each movement out of each link, with the capacity of its lanes on meso's curve for
the share of the cycle its line is green, and one out of the network for each link with no
movement out. Free-flow time is the link's length at the curve's free speed", and the curve's
free speed is "the car-following model's desired speed". StopLine::green_share is "the share
of the cycle the line is green; amber is not counted". MicroSim::stoppable_speed is "the
fastest a vehicle `dist` short of the end of `lane` can go and still decide to stop at its
line by the run's `StopDecision`, if that line is not green now", and when the lens brings a
link in it places each vehicle no faster than that, where at a4f910c it capped only at
stopping from b before the lane's end; a vehicle placed a few metres short of a red line at
that speed was past its stopping distance and went through. Nine new tests pass, among them
two_equal_routes_share_the_trips_equally,
heavy_traffic_spreads_until_the_routes_used_cost_the_same,
a_meso_movement_carries_its_lanes_capacity_for_its_green and
a_vehicle_brought_in_just_after_its_line_turns_red_stops_at_it, which fails without the cap,
64 in all.
At 986a44c the crate comment adds "when trips start (macro and meso): a day's trips spread over
its hours by the share that start in each". trips::StartTimeProfile is "the share of a day's
trips that start in each hour, from midnight, as a fraction: Trips(h) = DailyTrips × s(h), the
NTS start-time distribution's s(p, h) / 100. Shares are as published, so they may sum to a
little more or less than 1." Its of_peak gives the "trips starting in `hour` as a share of those
starting in the busiest hour", and hour_of_day "the hour of the day, from 0, at `seconds` past
midnight". MesoSim::set_demand "multiplies every source's rate, one vehicle a headway, by
`factor` from now on; 1 by default. Zero stops them." At 9b0c004 Lens::set_demand passes it
through. Three new tests pass, an_hour_s_trips_are_its_share_of_the_day_s,
hours_count_from_midnight_and_wrap_at_a_day and
demand_scales_what_sources_send_from_when_it_is_set; 67 in all.
At 21abdbf trips.rs adds "where trips go (macro): an origin's trips spread over destinations in
proportion to what each attracts". Its distribute gives "each origin's trips, `(link, vehicles a
second)`, spread over the destinations `allowed` from it in proportion to each destination's
attraction: a singly constrained gravity model with no deterrence, so a near destination draws
no more than a far one. An origin with nowhere allowed to go, or whose destinations attract
nothing, sends nothing." One new test passes,
an_origin_s_trips_go_where_they_are_drawn_and_all_of_them_go; 68 in all.
Re-read at 986a44c for how meso counts a movement's lanes: MesoSim::new walks every lane of a
link and every successor of each, and for a successor on a link it already has a movement to,
`Some(m) => m.lanes += 1`. So a lane with two successors on the same next link counts twice
toward that movement, though Movement's comment says its lanes are the "lanes of the link that
connect to `to`".
At ebccf0a meso keeps a density for each lane group: "A link's lanes fall into lane groups:
lanes that serve a movement in common are one group, so a turning lane that serves only its
own movement is a group of its own." Each group's demand and supply come from its own vehicles
over its own lanes, and a link takes in vehicles "split by its turning shares among its
groups, so it takes no more than its fullest group has room for its share of". MesoSim::new now
counts each lane once toward a movement: a movement's lanes are the "lanes of the link that
connect to `to`, each once however many of `to`'s lanes it connects to". Two new tests pass:
a_lane_that_feeds_two_lanes_of_the_next_link_counts_once, where a lane feeding two lanes of the
next link gives its movement 2 lanes, not 3; and
a_held_movement_in_lanes_of_its_own_holds_back_none_of_the_others_until_they_fill, where with
a fork's off lane held the on movement takes in exactly what it takes free over 40 s, and over
120 s, once the held lane has filled to the link's entrance, at least 10 fewer. Both fail on
the meso at 235ffc2. 70 tests in all.
At 5306a4d meso can be given a stop decision: "A stop line is open while it is green and, if
the run has a stop decision, for as much of the amber as the vehicles too near the line to stop
take to reach it: δ + v/(2a), at the speed v of the movement's group in its last cell. Without
a stop decision amber counts as red." MesoSim gains set_stop_decision, amber_used, "Seconds of
`line`'s amber that vehicles arriving at speed `v` go through", capped at the amber, and
open_share, "the share of the cycle a movement passes flow when its vehicles arrive at the
curve's speed at capacity". assign::arcs prices a movement "for the share of the cycle its line
is open (see [`MesoSim::open_share`])" where it priced its green share. Two new tests pass,
vehicles_too_near_to_stop_use_the_amber_as_micro_s_do and
a_saturated_line_with_a_stop_decision_serves_capacity_for_its_open_share, which holds a saturated
line's served flow to capacity times open_share to 2%; green_within_a_step_counts_the_green_seconds
becomes open_within_a_step_counts_the_green_seconds_and_the_amber_used. 72 tests in all.
Re-read at 748cf9e: `DischargeObserver::move_off_intervals` gives how long after the car ahead
each counted car passed the standing speed, and the test
an_oversaturated_approach_discharges_a_counted_queue_every_green holds one interval to every
counted car behind a head, each above zero and within the move-off window.
Re-read at da23d99: `MesoSim::movement_vehicles` gives a link's vehicles bound for each of its
movements, in the order of `movements`, and
a_held_movement_lets_the_others_go_until_its_vehicles_fill_the_cell holds them to sum to the
link's vehicles and the held movement's to more than nine tenths of a link it has filled.
Re-read at the same commit for how the lens draws a route: `Lens::route` offers, on each link,
only the movements the lanes reached so far connect to, and shares meso's turning shares among
those; MOBIL in micro moves a vehicle only to a lane from which its drawn path goes on
(`route_continues`), so no vehicle changes lane to reach a turn its lane does not lead to.
`Lens::spawn` draws a route and, if micro has no room on the route's start lane, drops it; the
next step draws again.
Re-read at 757709f and dd80827 for lane changes made to follow a route. `Route::Path` may now
name a next lane its lane does not connect to, so long as some lane of its link does
(`LaneGraph::is_route`): the vehicle is "off course, and must change lane on the way. One that
reaches its lane's end off course misses: it goes on to the lane's first successor, as the
graph's builder connected them, its path ends there, and the run records a [`Miss`]." No
vehicle moves farther off course; `MicroSim::set_route_lane_changes` makes "one off course
[move] a lane nearer its course whenever the safety criterion holds and it would itself brake no
harder than b_safe there, whatever the incentive". The log counts `route_changes` and `missed`.
`Lens::route` now draws links "by meso's turning shares over the movements out of each", then
lanes "those that lead on to the next link's without a lane change where there are any";
`Lens::spawn` offers it only start lanes with room, so a full start lane no longer drops a
drawn route; and `Lens::step` draws a new route from where a vehicle that missed its turn went.
Tests a_vehicle_changes_lane_to_take_the_turn_its_route_asks_for and
a_vehicle_that_does_not_change_lane_misses_its_turn_and_goes_on_where_its_lane_leads hold both.
At e140b96 meso gains `StartUp`, "The seconds a car-following model loses, against driving at
its desired speed, accelerating on an empty road from a speed, tabulated", built by
`StartUp::from_idm`, and `MesoSim::set_start_up`. With one set, "a vehicle crossing into a link
from one whose last cell runs at speed v, onto a first cell that runs at w, waits for the time
the model loses accelerating on an empty road from v rather than from w, and only then enters
the first cell, as it has room, without being let in again. It counts on the link meanwhile but
in none of its cells". Vehicles from sources, handed back, or taken into a held link pay nothing,
and `hold` takes those still reaching speed. Tests
start_up_is_the_time_idm_loses_reaching_v0_on_an_empty_road (2.967 s from rest, 0.605 s from
13.0 m/s, within 0.01), a_saturated_line_serves_capacity_with_its_vehicles_reaching_speed,
vehicles_leaving_a_queue_pay_for_their_start_and_light_traffic_nearly_nothing and
holding_a_link_takes_its_vehicles_reaching_speed hold it.
At 4a23cbd the meso module comment adds: "A queue that stood at the line when it turned green
and has not all crossed by the amber is still gathering speed, and the shorter the green the
slower it is near the line: while vehicles of the movement that stood queued remain, the amber
used is no more than [`MesoSim::leaving_queue_amber`] gives, judging each vehicle at its own
speed on the curve's wave of a queue leaving." FlowDensity::leaving_queue gives the density "x m
behind a line g s after a queue standing there at jam density began to leave: the curve's
rarefaction wave, on which each density lies where its wave speed q′(k) carries it in that time";
FlowDensity::leaving_queue_amber counts, as seconds of capacity flow, the vehicles on it within
the stopping distance at their own speed. A link counts, for each movement, the vehicles in the
congested cells back from its line while the line is red, less those sent. open_share is
unchanged. Tests a_leaving_queue_runs_from_the_critical_density_at_the_line_to_jam_past_the_wave,
a_leaving_queue_uses_less_amber_the_shorter_the_green and
a_saturated_line_with_a_stop_decision_serves_capacity_for_its_green_and_the_leaving_queue_s_amber
(greens of 25 and 8 s, within 2%) hold it.
At e04e925 both tiers' logs keep link_metres, "Metres driven on each link, summed over
vehicles, by link id". Micro adds each vehicle's advance to its lane's link, and what it drove
past a lane's end to the next lane's link or, leaving, to none; meso adds "a cell's length for
each vehicle leaving it, so that one crossing the whole link counts its length". Tests
a_vehicle_that_crosses_the_network_logs_each_link_s_length (micro, 400 and 300 m to within
1e-9) and vehicles_that_cross_the_road_log_each_link_s_length_apiece (meso, to within 1e-6 of
200 m a vehicle) hold it. At 58d3c57 the crate declares a thirteenth module, emission, "What
vehicles emit as they drive (all tiers)"; NonExhaustPm25 holds road and tyre-and-brake wear
factors in kg per vehicle-metre and emitted multiplies their sum by the vehicle-metres given,
"as at Tier 1 of the EMEP/EEA guidebook, which has no speed in it". The crate comment ends
"`emission` serves every tier that drives vehicles."
At 018e64e trips adds the ITE average-rate method: Intensity (Dwellings, FloorArea,
LeasableArea, each area in m²), TripRate with a daily rate per unit, and TripRate::trip_ends,
"T = r × X, a site's vehicle trip ends a weekday at `size` in `intensity`. A size counted in
another intensity than the rate's is refused." departures halves trip ends, "when every trip
runs from one site to another: each trip makes one end at each". StartTimeProfile::busiest
gives the trips in the profile's busiest hour.

At 46ebe40 the meso module adds MesoSim::set_source_rate, which "sets every source onto `link`
to send `rate` vehicles a second from now on", a rate of 0 stopping it, and the lens passes it
through. At 7aa631a StartTimeProfile's comment says ITE's vehicle time-of-day shares fill it as
well as NTS's.

At dac29f6 micro's Vehicle keeps the metres it has driven and when it was placed, and Log::legs
keeps, for each vehicle that has left the run "at its end, by hand-off or taken off: its metres
and seconds on it"; Leg::mean_speed is "0 for a leg that took no time". Meso's Log::mean_speed
is "the metres they drove over the seconds they spent on the network". NonExhaustPm25 becomes
an enum of Tier1 and Tier2, and emitted takes "a trip mean speed of `mean_speed`"; Tier 2's
SpeedCorrected holds each correction's line "between its fast and slow values", since "the
line meets its flat values within a km/h of them, so the clamp stands in for the breakpoints".

At 1ba0f86 a new module, yielding, holds GapAcceptance, "the two headways of a yield", a
critical gap and a turn headway, and its capacity, "Drew's q·e^(−q·T0) / (1 − e^(−q·H)), which
tends to 1/H as q falls to none". Micro's set_yield makes a lane give way to others at its
junction: a driver goes when the soonest opposing arrival is at least the critical gap off and,
while an opposing line is not red, no sooner than the turn headway after the one before it went.
A vehicle held at an opposing line that is not green arrives "no sooner than its line turns
green". Meso's set_yield gives a movement the same headways, and it is offered Drew's capacity
at what the movements it gives way to were offered that step, while one of their lines is not
red. assign::arcs_at prices a yielding arc by the share of the cycle it goes alone and the
share it gives way, and assign_meso solves again until those capacities move by no more than
1%.

At d745805 MicroSim::yields_to gives "the lanes vehicles at the end of `lane` give way to, and
by what", and stop_line "the line at the end of `lane`", and meso's Log keeps movement_sent,
"vehicles each movement has sent on, by link id and the movement's index on it". A meso
movement that gives way, while an opposing line is not red, offers what it holds up to Drew's
capacity at the flow opposing it, so below that capacity it is charged nothing for giving way.

At 9cb4ed3 each micro vehicle "drives by its own IDM set and length, the run's unless it was
placed with another. A vehicle follows its leader by the leader's length." place_as and
insert_as place one with another set. "Room to place a vehicle (`MicroSim::fits`) and the times
a yield judges arrivals by take the run's set." A lane may be "closed to changes: no vehicle
changes lane into it, though vehicles on it may change out" (close_to_changes). At 3eccaa3 the
crate declares an onramp module: "Lane changes on a two-lane road upstream of an on-ramp,
counted in space–time cells and averaged within density intervals, as Kesting, Treiber and
Helbing's MOBIL run counts them". The merge lane "ends at a standing vehicle, which a lane past
its end, outside the run, shows". "Through vehicles do not change into the merge lane. Ramp
vehicles keep to a path that leaves the merge lane, so they change out of it as soon as it is
safe." Vehicles of two classes, each with its v0 "spread uniformly about the class's", enter at
a regular headway. Its tests: identical cars on an empty road change no lane, at the density
their inflow implies; mixed speeds change lanes and every ramp vehicle that entered either
merged or is still on the ramp; intervals pool cells by density and drop thin ones.

At 13e0701, `Mobil` gains `keep_right: Option<KeepRight>`, with Δa_bias and v_crit. Set, the
incentive is "Kesting, Treiber and Helbing's Eq. 6 moving right and Eq. 7 moving left", with
lane 0 the rightmost and the right-lane acceleration capped by the rule against passing on the
right, which "enters only the lane-change decision here; the car-following model does not
apply it". None keeps the symmetric rules. Two tests: a lone vehicle in the left lane moves
right under the keep-right rules and stays under the symmetric; with no bias, a car behind a
slower one at 25 m/s does not pass on the right with v_crit 60 km/h and does with 100 km/h.
`binding::mobil_keep_right` reads the set's `delta_a_bias`.

At f344a3e, `MicroSim::set_politeness_out_of` gives "a vehicle changing out of `lane` the
politeness `p` in MOBIL's incentive, in place of the run's"; the test
a_lane_may_set_the_politeness_of_a_vehicle_changing_out_of_it shows a change refused at p 1 made
at p 0, by the run's or the lane's. The on-ramp run gains `Merge`, `WhenSafe` or
`ByIncentive(p)`, where ramp vehicles "follow the merge lane toward its standing vehicle, and
change out of it by MOBIL's incentive with this politeness", and `Arrivals`, `Regular` or
`Random`, "a Poisson stream", drawn on a stream of its own "so the vehicles drawn are the same
under either arrivals". Tests: every ramp vehicle merges by incentive before the standing
vehicle; random arrivals keep the inflow and vary the count.

At aae6eed the on-ramp run's `Outcome` gains `changes`, "each change on the main road before
the ramp over the counted time, in order", each a `Change` with its time, vehicle, class,
place, the lane it changed into "counted across the road from the kerb", its speed and its
desired speed. The test the_kept_changes_are_those_the_section_counts_and_more checks that
the kept changes in the section are the cells' count, and that only trucks' desired speeds
lie below 96 km/h.

At d80ba9e `IdmParams` gains `desired_gap_with` and `acceleration_with`, the desired gap
"floored at zero or, unfloored, as the 2000 paper writes it: there a leader pulling away fast
enough makes s* negative, and its square brakes the follower"; `desired_gap` and
`acceleration` keep the floor. `MicroSim::set_desired_gap_floor` sets it for a run, "Floored
by default", and `OnRamp` gains `desired_gap_floor`. The test
only_the_unfloored_desired_gap_brakes_behind_a_leader_pulling_away shows a car 15 m behind a
leader 10 m/s faster accelerating when floored and braking harder than b when not.

At c0fab68 `micro::Update` names how a step advances speed and position: `Ballistic`, where
"The position moves at the mean of the step's two speeds", or `Euler`, "Forward Euler: the
position moves at the speed the step starts with, and the speed is floored at zero".
`MicroSim::set_update` sets it for a run, "Ballistic by default", and `OnRamp` gains `update`;
the conformance harness sets the ballistic one. The test
euler_moves_a_vehicle_at_its_starting_speed_and_ballistic_at_the_mean steps a vehicle once
from rest: both reach a·dt, and only the ballistic update moves it, by half a·dt².

At 705b52d meso.rs says networks at or above `PARALLEL_LINKS`, 4,096 links, spread "a step's
passes over each link alone" over the machine's cores with `std::thread::scope`, since "below
it the threads cost more than they save", and that "Each link's figures are worked out from
its own state alone, so the result is the same either way". What crosses links — offers to a
junction, yielding, arrivals and the log's totals — is gathered serially in link order. The
crate still lists no dependencies.

At a8f1b6b meso.rs keeps `Feeds`, "The order offers into each link are gathered in, so that
what a link takes in can be worked out by that link alone and sums the same however the step
is spread": the movements into each link "that do not give way in link order, then those that
do", then its sources, then vehicles handed back. A step's intake is a third pass over the
cores, in which "Each link's first cell takes what it can, shared in proportion to the offers,
which it gathers in the order of its feeds; a movement that gives way is held to its lanes'
capacity at what the movements it gives way to offer". The order is worked out again after a
yield or a source is set.

At 0379bce meso.rs works out "Where each movement's line is in its cycle" once a step, in the
link's first pass, through micro.rs's `StopLine::position` and `green_at`, and the queue and
the green's opening read that rather than taking the cycle's remainder again. `Feeds` keeps
`opposed`, the link and movement each yielding feed gives way to, resolved once, so the
intake finds them by index. A link's offers keep the latest start among its starting
vehicles as they are added, and each link's cells are held in one run, `Cells`, a class's
figures together. Results are unchanged.

At 97906ed meso.rs keeps a step's working state apart from the state it reads: each link's
`next`, "What the step leaves of the link's state, until the step ends", which the link takes
on once its second pass is done. `MesoSim::work_ahead(part, parts)` "Works out part of the
next step ahead of it, on the calling thread, so that a caller that steps meso once every
`parts` of its own steps can spread the step's work over them", and "A link changed after its
figures are worked out has the step work them out again, with those that follow from them, so
the step's results are the same however much was worked out ahead". A change to a link's
turns, hold, release or room marks its state changed, and handing vehicles in or taking
arrivals marks its intake; a room set to what it was, or arrivals taken when there were none,
marks nothing. Setting a stop decision, a start-up, a yield or a source forgets what was
worked out ahead. A pass runs on the cores only when at least `PARALLEL_LINKS` links are
worked out in it. lens.rs's `Lens::step`, while any link is inside the lens, calls
`work_ahead` after each micro step with that step's place between meso steps. The test
a_step_worked_out_ahead_ends_the_same_whatever_changes_between runs a network with a turn
and a yielding crossing both ways for 300 steps, changing it while the step is worked out
ahead, and finds the same log, sources, links and arrivals.

At 09c977a meso.rs keeps each link's vehicles out of its `LinkState`, in `MesoSim::now`,
"Each link's vehicles, by link id, kept apart from the rest of its state so that a step takes
on what it leaves of them all at once". The second pass leaves each link's next vehicles, its
totals in the log and a `Tally`, "kept together so that they are summed in one short pass", in
arrays of the step's scratch; the step swaps the vehicles and the log's `link_metres` and
`movement_sent` in whole, then sums the tallies in link order. The first pass keeps the queue
it works out in its own scratch, and the second pass copies it before taking crossings off, so
"It reads only what the passes before it worked out, so it can be worked out again". Before,
the second pass took crossings off the first pass's queue in place, so a second pass worked out
again without its first, as a hold or a collection downstream makes it, took them off twice:
the test a_step_worked_out_ahead_ends_the_same_whatever_changes_between, given lines out of
two links and each link's queue to compare, failed at step 40 on 3b39885 and passes at
09c977a. The passes are spread by `each_link` over runs of any number of slices split
together.

At 216f428 lens.rs's `Lens::step`, while any link is inside the lens, calls
`MesoSim::work_ahead` with the step's place between meso steps on a scoped thread of its own
while `MicroSim::step` runs on the calling thread, rather than after the micro step: "Micro's
step reads nothing of meso's, and what micro hands meso after it marks the links it changes to
be worked out again, so the two run at once." Vehicles handed between them are taken after
both are done.

At b72fd11 micro.rs's `watch_conflicts` finds the vehicle on each junction point a vehicle
crosses from a map of the first vehicle on each point, built once a step: "The first vehicle on
each point, so that many arriving at once, as when a city's lights all turn green together,
each find whoever is on a point they cross without a search." Before, each arrival searched
the list of every vehicle on a point for each lane it crosses. The map keeps the first entry
for each lane, as the search found.

At c061172 lens.rs's `Lens::spawn` tries no insert for a vehicle when every free lane of its
link is crowded at its spawn speed by vehicles on the lanes leading in, as micro.rs's new
`MicroSim::crowded` finds: "A vehicle enters no faster than v, so where every free lane is
crowded at v no insert can succeed. Its route's links are drawn all the same, as the draws
move the run's random numbers on, but no lanes are chosen for them." The link draws are split
out of `route_for` into `draw_ways`. At c3d33e4 micro.rs keeps its lists of vehicles by lane
between steps, "known only until a vehicle moves or leaves, and its lists then cleared for
reuse rather than allocated afresh". At 0bca8ba `MicroSim::vehicle` finds a vehicle by id by
binary search, the vehicles being "in the order they were put on, and so of their ids", where
the lens and route edits searched them all. At a81c462 `change_lanes` takes the lanes of a
vehicle's link that lead to its next lane once, as a mask from that lane's predecessors, for
its own lane and those beside, and looks for its place in its lane only when some lane beside
is neither farther off course nor closed. At 39853b6 `note_yields` finds "when the first
vehicle bound across each lane given way reaches the point, found once however many lanes
give way to it", by `first_across`. The probe's hashes at 20, 30 and 45 blocks a side, and at
30 with a lens over the whole city, matched the run before each change.

At 6373d5f lens.rs keeps each link's spawn speed in `from_speed`, found at each change of the
density its vehicles came from; at 860b045 it is "found at the first try to spawn since it
changed rather than at each, as finding it takes many evaluations of the IDM". `handover.rs`'s
`spawn_speed` takes `IdmParams::equilibrium_speed`, 80 rounds of bisection. At db9f51e and
6a08a5a `populate` finds the placing speed once for each cell with a vehicle to place, rather
than for each vehicle; at b924221 it reads the vehicles already on a link's lanes from micro's
new `MicroSim::on_lane`, "found from the vehicles on each lane, indexed once between steps",
rather than a pass over every vehicle for each link. At 1d263c3 `step_meso` returns the rears
of the last vehicles on each lane, "found in the same pass as those near each link's start",
and `spawn` takes them. The probe's hashes at 20, 30 and 45 blocks a side and the whole-city
lens at 30 matched the run before each change.

At 62c7878 assign.rs's `Assignment::all_turns` gives `turns` "for every link of a network of
`links` links that has them, in the order of the links, found in one pass over `arcs` rather
than one for each link", and `arcs_at` finds the arc of each movement a movement gives way to
in a map "by the links it is from and to" rather than by a search through every arc. The
assign tests pass, and the probe's hashes at 20, 30 and 45 blocks a side and the whole-city
lens at 30 matched the run before.

At cb8873b assign.rs's all-or-nothing orders the trips by origin once, "each origin's in the
order given", keeps each link's arcs on in one list, and reuses its working arrays across
origins. At 7f21ceb, on networks of `PARALLEL_LINKS`, 4,096, links or more, it "finds its
origins' cheapest routes on the machine's cores", `ORIGINS_A_THREAD`, 4, origins a core at a
time, by `tree`; "Each origin's routes are found from the costs alone and its trips' flows
added in the order of the origins, so the flows are the same either way". At dd76c19 a route
is walked back by `back`, "The link each arc is through". The assign tests pass, and the
probe's hashes at 20, 30 and 45 blocks a side and the whole-city lens at 30 matched the run
before each change; at 45 the network has more than 4,096 links.

At eb84ff0 social_force.rs holds "Helbing and Molnár's social force model, as the micro tier's
pedestrian kernel": a walker's preferred velocity w "relaxes toward its desired velocity and
is pushed by repulsive potentials from other walkers (elliptical) and from borders, each push
weighted 1 inside the angle of sight 2φ and c outside it", with "The realised velocity is w
capped at v^max", no mass term, no attraction and no fluctuations. Forces are "summed for every
walker from the positions and velocities at the start of the step", so "a step reads the same
on any number of threads", and a test holds 1 and 5 threads to the same positions. A potential
is followed out to `NEGLECTED`, 1e-3 of its contact value, "a numerical truncation, not part of
the model". At 2b6efb1 "Walls are held: a step never carries a walker across one", stopping
`HELD_OFF`, 1e-3 m, short with "the parts of w and v into the wall" dropped, and `held` counts
the stops; a test packs 200 walkers against a wall with goals behind it at an ellipse step of
2 s, and fails without the rule. rng.rs gains `normal`, by Box–Muller.

At bfe5c21 mode_choice.rs holds "a nested logit over any tree of nests, and a work-trip model on
it with six modes, whose terms are those of Koppelman and Bhat's Model 26W". "Each nest's θ is
on the root's scale, as Koppelman and Bhat state theirs: a nest's θ lies in (0, 1], and a nest
inside another lies at or below its parent's"; `NestedLogit::new` refuses a tree that does not
hold each alternative exactly once, an empty nest, or a θ outside that range. "With every θ at
1 the model is the multinomial logit", and a test holds it to that and to the closed form of a
two-level tree. "an alternative of utility −∞ is unavailable and has none, and a nest of none
available drops out". `WorkModeChoice` holds the model's terms in SI, drive alone the base, with
"Money is in 1990 US dollars", and its tree "root → {motorized → {drive alone, transit, shared
ride → {shared ride 2, shared ride 3+}}, bike, walk}". Travel time and out-of-vehicle time over
distance enter for the motorized modes, travel time alone for bike and walk. Its tests use "round, made-up
coefficients, so the test checks the model's" arithmetic, not a corpus figure.

At 3896c26 assign.rs gains `cheapest_routes`, "Each of `trips`' cheapest routes at arc costs
`cost`, as the arcs it takes in order, the last its arc out of the network: the routes
all-or-nothing puts each trip on." Its adjacency is now built by one function both use, and a
test holds a route to the arcs all-or-nothing loads. At 9658abd trips.rs gains "Person trips
(macro): a site's ITE vehicle trips as the person trips they carry, at a baseline's occupancy
and mode shares", `person_trips` being "NCHRP 758's Eq. 1: PersonTrips_base = VehTrips_ITE ×
Occ_base / (1 − Transit_base − WalkBike_base)." mode_choice.rs gains `vehicles_per_person`:
"one for each driving alone, a half for each in a shared ride of two, and one over
`occupancy_3plus` for each in a shared ride of three or more. Transit, bike and walk drive no
vehicle of the city's."

At 58e49c3 a border's push is no longer weighted: "A walker's push is weighted 1 inside the
angle of sight 2φ and c outside it; a border's takes no weight."

At 144025d micro.rs says "A run may give a queue's head its own a", through
MicroSim::set_free_start(a, clear): a vehicle on the run's set "that has decided to stop at a
line with no vehicle within a clear distance ahead, front to front, the head of the line's
queue, moves off with it when the line releases it, and keeps it until a vehicle comes within
that distance." It "brakes for the line by its set's a, as every other vehicle drives, and a
lane change is judged by the set's a." The tests
a_queue_s_head_moves_off_with_the_free_start_a_and_the_cars_behind_it_by_the_set_s and
a_head_with_a_vehicle_within_the_clear_distance_past_its_line_moves_off_by_the_set_s_a pass,
40 micro tests in all and 135 in the crate.

At fe338b7 meso gains HeadLag: "What a queue's head moving off slower than the cars behind it
costs a released queue: how much later each car crosses the line than when every car moves off
by the set's a, against when it crosses in that run, tabulated." With one set on a run, "while
vehicles that stood queued remain, the line passes the movement's capacity less the rate at
which the lag grows", the amber a leaving queue uses is reckoned at its green less the lag,
and open_share falls by the lag at the green's end. Its tests hold the lag at nothing when the
two a are the same, and a saturated line's flow to capacity for its green less the lag at 27
and 8 s greens.

At 78c5423 the run HeadLag is reckoned from becomes public as released_queue: "When each of
`cars` cars crosses a line, in seconds after they move off together from standing s0 apart, the
head's front at the line". HeadLag's two runs call it; nothing the engine does changes.

At 0594917 GapAcceptance gains adams_delay: "The mean seconds a driver with no one queued ahead
of it waits for its gap in an opposing stream of `q` vehicles a second arriving at random:
Adams' delay, (e^(q·T0) − q·T0 − 1)/q", and its test reads 2.20 s at 600 an hour on Fambro's
4.5 s gap. Meso gains set_giving_way_delay, off by default, charging each vehicle crossing on a
movement that gives way that wait "taken off the cells, as a start-up is". Its test runs a
south movement giving way, one vehicle every 20 s, to a west stream every 12, 6 and 3 s, and
holds the extra time a south vehicle to within 3% of Adams' delay.

At d9e1f31 a vehicle giving way "crosses once it is over, so vehicles that cross meanwhile are
not held behind it": the batches waiting to enter a link's first cell carry when they cross,
each is ordered behind those that crossed before it, and they enter in the time each reaches
speed. Before, a turner's wait pushed back every later vehicle onto the same link, through
traffic included. And "while the movement offers more than its capacity passes, no vehicle on
it is charged", since such a vehicle has a queue ahead in the cells. The test
a_vehicle_giving_way_holds_back_none_that_cross_while_it_waits_and_one_in_a_queue_waits_in_it
runs two streams merging onto one link with start-up charged; it fails on 0594917's ordering.
With the charge off, runs are as they were. The crate's 140 tests pass.

At a011932 each assignment arc gains a wait, "Seconds added to every crossing whatever the
arc's own flow, which BPR does not slow". If meso charges a vehicle giving way the wait for its
gap, arcs_at charges its movement's arc Adams' delay "at that flow, over the share of the time
the movement is open that a movement it gives way to is too", and "BPR's slowing is the delay
of the arc's own flow against its capacity, and the wait a lone driver's, so the two add". The
rounds between assignments run "until no arc's capacity moves by more than 1%, nor its wait by
more than 1% of its free-flow time and wait". Meso gains giving_way_delay, reading the flag.
The test a_movement_that_gives_way_waits_adams_delay_while_what_it_gives_way_to_is_open_if_meso_charges_it
finds no wait with the flag off, Adams' delay unsignalled, and half of it when the movement it
gives way to is open for half the movement's own green. The crate's 141 tests pass.

At f710947 every arc with a line waits, on top of its BPR time, red_wait: "The mean seconds a
driver arriving at a moment of `m`'s cycle drawn at random, with no one queued ahead of it,
waits for its line to open: over each stretch of r seconds the line is closed, r²/2 over the
cycle; none if it has no line", which is "Webster's uniform delay at no flow". A movement giving
way adds its Adams' delay "on top of its wait at red". The tests find 20 s for a line closed
60 s of each 90 and the red wait beside the giving-way wait when signalled, within the
sampling's thousandth of the cycle. The crate's 141 tests pass.

At d329f93, a trial, arcs_at gives each arc arrival_wait: "A driver from a movement whose
line keeps `m`'s cycle crosses it at a moment drawn at random from the time it is open, and
one from a movement with no line or another cycle arrives at random, as do all if no flow
comes in. The mean over the drivers, by flow." 257813b reverts it, back to red_wait.

At 8b1e8ce Crowd::remove "Takes walker `i` out of the crowd. The last walker takes its index,
as `Vec::swap_remove` moves it." At a211149 a module walkway: "Walkers on a network of
walkways, for the micro tier: sidewalks between waypoints, and crossings a signal opens and
closes. Walkers move by the social force model in `social_force`; this module only gives each
one the waypoint it heads for." A walker takes "a next way on a shortest path to its end, by
length, drawn uniformly among those open"; "While none is open the walker waits, standing where
it is. A walker on a crossing finishes it whatever the signal does." It has arrived "within a
reach of it, or within a reach of a walker waiting there, so a crowd waiting at a kerb queues
back from it and starts across together." "These rules are the engine's, not a model's." At
915a287 "A walker pushed further than its reach off its way goes back to the nearest point of it
before going on", tested by a_walker_off_its_way_goes_back_to_it_before_going_on, which fails
without it; e0e5656 names the rule in the module's doc. The crate's 148 tests pass.

At 6f04bf6 MicroSim::set_crossing_in_use "Marks the crossing over `link` at the junction it
ends at, if `at_end`, or starts from, as in use or not. A vehicle at the end of a lane gives way
to anyone on the crossing over its own link's end or over the start of the link it goes on to:
while one is in use it holds at the lane's end if it can still stop short of it. Not latched: it
judges again each step." The log's over_walkers counts "Vehicles that crossed a lane's end while
a crossing they drove over was in use, as they could no longer stop short of it." Lens passes
set_crossing_in_use through to micro; "Meso's vehicles do not see it." The tests
a_vehicle_holds_for_a_crossing_in_use_at_either_side_of_the_junction_and_goes_once_it_clears, which
fails with the hold taken out, and
a_vehicle_that_can_no_longer_stop_drives_over_a_crossing_in_use_and_is_counted pass. The crate's
150 tests pass.

At 62b8668 MicroSim::held_for_walkers gives "The vehicles the last step found stopping at a
lane's end for a crossing in use, with no leader before it and the line, if any, green; as each
saw it before changing lane. They may be braking toward it or standing at it." The log's
held_for_walkers sums "Seconds vehicles spent with a lane's end they stop at for a crossing in
use as what is ahead of them, summed over vehicles." Both are instrumentation: the walk probe's
lines are as at c8cbfbc. The test
only_the_vehicle_whose_lane_end_is_ahead_is_held_for_walkers_and_never_at_red passes, with the
crate's 151 tests.

At b067b38 MicroSim::giving_way gives "The vehicles the last step found waiting at a lane's end
to give way, with no leader before it and the line, if any, green, as each saw it before
changing lane; and whether a crossing in use would hold each there too, which a vehicle giving
way does not ask." Instrumentation: the walk probe's lines are as at c8cbfbc. The test
a_vehicle_giving_way_is_named_with_whether_walkers_would_hold_it_too passes, with the crate's
152 tests.

At bdaddd7 the lens draws each vehicle's path lane by lane: on each link after the first it
takes "The fewest lane changes from `prev` to a lane of its link that connects to `next`", and
MicroSim's course for a vehicle is "The lanes of `lane`'s link that connect to the next lane of a
vehicle on leg `leg` of `route`". change_lanes lets a vehicle move only to lanes "none farther
off course". The test
a_vehicle_whose_path_names_its_own_lane_on_the_next_link_stays_behind_a_stopped_one passes, with
the crate's 153 tests: a vehicle following the graph moves past one stopped at a red in the kerb
lane, and one whose path goes on into the next link's kerb lane does not.

At dfcefb5 MicroSim::onward gives "The lane `lane` goes on to along leg `at` of `path`, `lane`
being on that leg's link: the path's next lane, if `lane` leads to it; else a lane `lane` leads
to on that lane's link which leads on to the link after it, or any there where the path ends,
the nearest the path's lane across the link." A vehicle's course is now "The lanes of `lane`'s
link that go on along leg `leg` of `route` by [`MicroSim::onward`]", next_lane reads it, and a
vehicle "Onto another lane of the link its path names next, it goes on along its path from
there." The test of bdaddd7 is replaced by
a_vehicle_moves_past_a_stopped_one_onto_any_lane_that_leads_to_its_next_link, which passes with
the crate's 153 tests: on a path into the next link's kerb lane a vehicle moves past one
stopped in the kerb lane to the open lane and on into that link's other lane, missing nothing;
on a path into a side street only the kerb lane leads to, it stays. The conformance outcomes and
their values are as before.

At e750323 MicroSim::step keeps beside each vehicle's acceleration its acceleration "by its own
set, as a lane change is judged", and change_lanes says "`acc` is what each vehicle drives by and
`judged` what it would by its own set: a change compares `judged` before with the set's a after,
so a queue's head on its free start is not drawn to every lane beside it by its own lower a."
The test a_queue_s_head_on_its_free_start_is_judged_by_its_set_s_a_and_keeps_its_lane, which
made 171 lane changes with the old judging, passes with the crate's 154 tests. The conformance
outcomes and their values are as before.

At 5233803 MicroSim::kept_lanes gives "The vehicles the last step weighed a lane change for and
that kept their lane, by id, each with a lane beside it MOBIL weighed and why it did not move
there", a Kept of Busy, NoRoom, OwnBraking, Follower, Across or Incentive. "Lanes farther off its
course, or closed to changes, are never weighed, nor any lane for a vehicle whose leader or
follower moved in or out earlier in the step." The test
a_vehicle_that_keeps_its_lane_is_recorded_with_why passes with the crate's 155 tests: a vehicle
standing at a red with one coming at 15 m/s just behind it in the lane beside is kept by
Kept::Follower, and with none moves over. Nothing steers by the record; the held probe's totals
are as on e750323.
At 73b90df micro records "the vehicles the last step found closer behind another vehicle than
their own s0, by id, each with its leader's id and the gap between them, m, as of the step's
start" (close_gaps). The test
a_vehicle_closer_behind_its_leader_than_its_s0_is_recorded_with_the_gap passes with the crate's
156 tests: of three standing vehicles 2 m and 4 m apart, only the one 2 m behind is recorded.
Nothing steers by the record.
At 3e87e5c micro records "the lane changes the last step made, by id, each with the lane left,
the lane taken, and whether it was made for the vehicle's route rather than by MOBIL's
incentive" (changed_lanes). The test
a_lane_change_is_recorded_with_the_lanes_and_whether_it_was_for_the_route passes with the
crate's 157 tests: with the kerb lane red for good, a vehicle with no route moves out by MOBIL
and is recorded so, and one in the outer lane bound on through the kerb lane moves in for its
route and is recorded so, each for the step that made it and no other. Nothing steers by the
record.

At 52b0f2d, HeadLag::from_standing_idm: "the queue whose head moves off by `free_a` stands as
micro's does at a red line, its head's front s0 short of it, against one at the line whose head
moves off by the set's a; the head's own lag is the time it takes to reach the line, and the
lag can fall while the cars behind it close up"; rising(), "the lag never falling"; and
held_by, "the lag, or all of it while the lag is longer than the green so far", which the line,
its leaving amber and its open share now charge in place of the lag itself. The tests
a_head_standing_s0_back_lags_by_its_way_to_the_line_and_the_lag_dips_as_the_queue_closes,
a_saturated_line_with_a_head_lag_serves_capacity_for_its_green_less_the_lag, run now on the game's
lag and on the standing lag's rising form, and a_line_does_not_carry_a_head_lag_s_dip_past_capacity
pass with the crate's 159 tests: a saturated line with the standing lag serves within 1% of what
it serves with that lag's rising form, at 27 and 8 s greens. The game's head lag never exceeds
the green so far, so held_by leaves it as it was; the headless run and the conformance outcomes
are unchanged.

At 46fed9a, which adds StartUp::with_slowing, "what IDM set `p` loses against v0 slowing from v0
to that speed on an empty road behind something standing ... IDM only creeps up to a stand, so
the run ends at the table's first speed above rest": the test
slowing_adds_the_time_idm_loses_coming_down_to_a_speed_behind_a_stand passes with the crate's 160
tests. On the game's IDM set the slowing down to 1 m/s loses 7.33 s, to 0.1 m/s 9.38, to the
table's first speed, 0.05 m/s, 9.83, and to 2e-5 m/s 11.66, the creep up to the stand losing
nearly a second a second; from 2 km back rather than from where the stand first slows the car
by 1e-6 of a, about 0.1 s less. Nothing uses it by default.

At 2f8b014, which adds MesoSim::set_stood_slowing, "Charges each vehicle that stood queued at a
red line, as it crosses on, `seconds` beside its start", and StartUp::slowing_to_a_stand, what
with_slowing adds to a start from rest, 9.827 s on the game's IDM set: the test
a_slowing_charged_to_a_stood_queue_falls_only_on_vehicles_that_stood passes with the crate's 161
tests. A vehicle crossing behind one charged is held until that one has reached speed, so on a
signalized road fed every 20 s the extra was 1258.6 vehicle-seconds against 9.827 times the 90.75
that stood, 891.8, and the 165 sent, 1621.5; on a queue fed at a red and released at a green the
20 vehicles were all counted as stood, and the extra was 196.14 against 196.54. Off, as by
default, it charges nothing.

At b7665d4, which adds MesoSim::set_approach_slowing, "Charges each vehicle crossing onto a link,
beside its start, what IDM set `p` loses slowing to a stand until it is within one of the link's
cells of it, while a cell of the link past the first is past the critical density and the first
is not", and StartUp::slowing_back_from, the run's slowing until within a gap of the stand: the
test a_slowing_charged_behind_a_queue_falls_only_on_vehicles_crossing_on_while_one_stands passes
with the crate's 162 tests. On the game's IDM set and a 20 m cell it charges 3.874 s of the
9.827 the run loses down to a stand. Sources' vehicles are charged as a link's are. Off, as by
default, it charges nothing.

At deac6c2, which adds HeadLag::against_capacity, "A released queue whose head moves off by
`free_a`, against a queue leaving at `capacity`, vehicles a second, from when it began to leave,
its k-th car crossing once k have", and lets MesoSim carry such a lag past capacity: while it
falls, the line passes more than capacity, the stood queue leaves its congested cells by as much,
and what crosses beyond the next link's capacity waits off its cells as a start does. The tests
a_lag_against_capacity_rises_with_the_head_then_falls_as_the_queue_closes_up and
a_line_carries_a_lag_against_capacity_past_capacity_while_it_falls pass with the crate's 164
tests; on the test set with a free-start a of 1.9 the lag peaks at 2.411 s, is 0.619 s 40 s into
the green, and a line green 40 s of 60 served 0.3489 vehicles a second against 0.3515 by the lag
and 0.3355 with the lag held at its peak. The released queue of the game's set crosses 1.663 to
1.843 s apart from its 4th car to its 60th, closer than the curve's capacity of 1.867 s, so the
lag falls once the head is away. A lag taken against the set's a is held as before.

At b1a3138 MesoSim::set_crossing_in_use marks a crossing over a link's start or end in use, and a
movement "out of a link over whose end, or into a link over whose start, a crossing is in use
sends nothing while it is"; "Being a flow, meso holds the whole movement at once, and has no
vehicle that can no longer stop." Lens::set_crossing_in_use forwards to meso only once
set_meso_walker_holds is on, and turning it off clears meso's crossings. The tests
a_crossing_in_use_holds_every_movement_over_it_until_it_clears and
meso_sees_a_crossing_in_use_only_with_its_walker_holds_on pass, and
a_step_worked_out_ahead_ends_the_same_whatever_changes_between, now changing crossings between
parts, fails with the touch on a crossing change taken out; the crate's 166 tests pass.

At cccdf88 MicroSim::letting_in gives, its rustdoc link to set_let_in written here as plain code,
"The vehicles the last step held back to let a vehicle in, by `set_let_in`, by id, each with the
id of the one it let in: those whose acceleration the holding lowered. Empty where the run lets
no one in." Behaviour is unchanged;
let_in_a_vehicle_standing_at_its_lane_end_beside_a_queue_moving_off_gets_its_lane now also checks
that a vehicle held back for the one let in with letting in and none without, and the crate's 178
tests pass.

At 305a6e2 MicroSim::set_fall_in, with route lane changes, "lets a vehicle off course that was
refused a lane nearer its course fall in behind it: it slows in its own lane for the rear of that
lane's rearmost vehicle whose front is ahead of its own rear, as it would for a leader but
braking no harder than b_safe, or stands if it stands, while braking at b_safe would stop it s0
short of that rear, so it comes up beside the room behind that vehicle rather than pass it. One
already too near goes on as before. A gameplay default, as a trial: traffic-design holds no rule
for how a driver slows to reach the lane its turn needs. Off by default." MicroSim::falling_in
reads the vehicles whose acceleration it lowered, and Lens and Game pass the setting through,
nothing in the game turning it on. fall_in_a_vehicle_off_course_beside_a_long_queue_reaches_its_lane
has a vehicle at 12 m/s, a lane off, beside a kerb queue reaching to 40 m of a 120 m approach take
the kerb lane with the trial and miss without it; the crate's 179 tests pass.

At f99f1a4 MicroSim::set_heavy "Marks vehicle `id` as a heavy vehicle, whose metres from then on
the log counts in" Log::heavy_link_metres too, and Vehicle::heavy reads the mark; heavy_link_metres
is "Of those, the metres driven by heavy vehicles", kept at the three places link_metres is. At
582ad27 Lens::set_heavy "Has micro's vehicles drive by `driver` where they are heavy, and the share
of those entering micro on each link that are, by link id: entering on a link, a vehicle is heavy
once the link's share summed over those that entered there, less the heavy ones, reaches 1", and
it adds "meso keeps none apart". spawn and populate take the next vehicle's driver from it, and the
rears and spacing they check use each vehicle's own length. a_link_s_heavy_share_of_those_entering_micro_are_heavy
gives one link of a straight road a share of 0.25 and a 12 m heavy set, runs 1800 s, and holds
that heavy metres on the next link are within 0.02 of a quarter of its metres; the crate's 180
tests pass.

At eddb8d3 the pavement module holds "How axle loading wears a flexible pavement (macro): the
AASHTO 1993 flexible design equation, read both ways." Aashto93::esals gives "The ESALs `s` carries
before its serviceability falls by `delta_psi`" and Aashto93::delta_psi "The fall in
serviceability that `esals` bring to `s`: the equation solved for ΔPSI", in closed form. Pavement
is "A street's pavement: a structure the equation wears, from its serviceability when new to the
serviceability at which it is worn out", with life_esals and serviceability.
the_equation_gives_the_worked_example_s_loads_for_its_structural_number holds that SN 4.61 at Z_R
−1.282, S0 0.45, ΔPSI 1.7 and M_R 7,500 psi carries within 1% of 6.1 million ESALs (it gives
6.06 million); two more tests hold that the inverse undoes the forward form and that a street is
worn out once it has carried its life's loads. The crate's 183 tests pass.

At f0380aa pavement gains Aashto93::structural_number, the equation solved for SN by bisection
between 0 and 20, 0 where SN 0 already carries the loads. Its test holds that it gives back SN
1, 3, 4.61 and 8 from the ESALs each carries.

At f08e97f pavement gains Design, "How a street's pavement is designed for its traffic": its
design ESALs are its ESALs a day times 365, the design period and the growth factor, and its
structural number the one the equation gives for them. Its test holds that a street designed
for 100 ESALs a day over 20 years carries 100 × 365 × 20 in its life, that ten times the
traffic needs a higher SN, and that the growth factor scales the design ESALs.

At c3c37e8 pavement gains Improvement, "FHWA HERS's rule for improving a pavement, read on the
serviceability the AASHTO equation wears", with Treatment (resurface or reconstruct), and
Condition, a street's serviceability when last new or improved and the ESALs it has carried
since. Improvement::over runs the rule a period at a time; "An improvement leaves the structure
as it was and restores only serviceability, from which the equation wears it again as from
new." Its tests hold the rule's two triggers and gains, and that a street designed for 500
ESALs a day over 20 years is first resurfaced in years 19 to 22, again later, and never
reconstructed.

At 6c749e3 sim-core gains water, "How a water main's breaks grow with its age (macro): Shamir
and Howard's exponential break-rate model, λ(t) = λ(t0)·e^{a·(t−t0)}". BreakRate holds the rate
a kilometre a year when laid and a; ::at gives the rate at an age, ::between its integral, the
breaks a kilometre between two ages, and ::age_at the age at which the rate reaches a given
one. Its test holds that the rate grows by e in 1/a years, that a year's integral lies between
the rates at its ends and the years sum to the span's, and the flat case a = 0. At 317ae21 the
crate comment names water among the modules serving macro.

At f039593 a module transformer joins them: IEEE C57.91 held at a steady load. Thermal holds
the ambient, the rated top-oil rise, the rated hottest-spot rise over top oil and the exponents
n and m; ::hot_spot gives θ_A + Δθ_TO,R·[(K²R + 1)/(R + 1)]^n + Δθ_H,R·K^(2m) for a load K and
loss ratio R. Aging holds B, the reference hottest-spot and the normal life; ::factor gives
F_AA = exp(B/(θ_H,ref + 273) − B/(θ_H + 273)) and ::life_at the time a steady hottest-spot takes
to consume one normal life. Its test holds that rated load at a 30 °C ambient reaches 110 °C and
ages at the normal rate, that F_AA is about 17 at 140 °C and doubles in about 7 °C near 110, and
that a lighter load runs cooler and a heavier hotter. The crate comment names transformer among
the modules serving macro.

At 8640f3d a module webster joins them: Webster's optimum cycle. Webster holds the lost time
coefficient and the constant; ::cycle gives (coefficient·L + constant)/(1 − Y) for a total lost
time L and a sum of critical flow ratios Y, and None at Y of 1 or more. split shares the
effective green C − L among the phases in proportion to their flow ratios. Its test holds that
the cycle grows steeply as Y nears 1, is refused at 1, and that the split fills the effective
green. The crate comment names webster among the modules serving macro.

At 1d29459 yielding gains PedestrianGap, a walker's crossing where nothing stops traffic, as the HCM
times it. It holds the start-up time ts; ::critical_gap gives tc = L/Sp + ts for a crossing L
metres long walked at Sp, and ::wait the mean wait of a walker arriving at random, Adams' delay
at that gap in a random stream of q vehicles a second over every lane crossed. Adams' delay is
now one function the driver's GapAcceptance::adams_delay shares. Its test holds NCHRP 562's 9 s
and 15 s for 24 ft and 48 ft at 4 ft/s, that a walker's wait is a driver's at the same gap, that
doubling the crossing more than doubles the wait, and that no traffic means no wait. The module
comment names the walker among those that yield.

At 977a300 a module ttc joins them: Karamouzas, Skinner and Guy's time-to-collision power law, as
an anticipatory micro kernel beside social_force. time_to_collision gives the time until two
discs whose radii sum to r first touch, one at p from the other moving at v relative to it, and
None if they never do or already overlap. Ttc holds k, τ0, the disc radius, the driving
relaxation time ξ and a cap; ::energy gives k τ⁻² e^(−τ/τ0), read per unit mass, and ::push its
gradient over the walker's position, k e^(−τ/τ0) τ⁻² (2/τ + 1/τ0) (p + vτ)/√((p·v)² − |v|²(|p|² −
r²)), capped. TtcCrowd drives each walker toward its goal by (v_pref e − v)/ξ and sums the pushes
from the start of each step, under forward Euler with no speed cap and no walls. Its tests hold
the 2.4 s of two discs 5 m apart closing at 2 m/s, no τ for discs moving apart, keeping pace,
passing wide or already touching, an energy 5.58 times as great at 1 s as at 2 s, the push equal
to the energy's gradient by differences, the cap near contact, and two walkers 0.1 m off a
head-on line turning aside more than 2 m apart and passing without touching. The crate comment
names ttc as probing an anticipatory alternative to social_force.

At cece9b5 a module capture joins them: internal trip capture on the macro tier, as NCHRP 684's
estimator takes it. Use names the method's six uses. CaptureRates holds a peak's shares,
exit[i][j] of use i's exiting trips that go to j and enter[j][i] of use j's entering trips that
come from i, zero where the peak has none; ::capped divides a use's exiting shares, or its
entering shares, by their sum where it passes one. Proximity holds the PM factor's floor, two
lines for office or residential to retail or restaurant and one for any use to residential;
::factor takes the lowest line that applies, held between the floor and one, and one for any
other pair. Screen gives every reason a development falls outside the method. capture balances
each ordered pair, I_ij = min(exit_i·r_exit·f, enter_j·r_enter·f), over the capped rates, with f
one unless a proximity and a walk are given, and returns the internal trips and each use's
external trips; Capture::share is twice the internal trips over all trip ends. Its tests hold a
pair at the fewer of what one sends and the other receives, the 124% to office scaled to one,
the near, far and residential lines at 1000 and 2000 ft and the floor at 3000 ft, and the screen
naming three refusals at once. The crate comment names capture as probing internal trip capture.

At c4fcc11c sim-core gains a density module, Ciccone and Hall's density production function at
the macro tier. Zone holds a zone's employment and area in any unit held throughout;
DensityProduction holds the elasticity, with ::output a zone's a(n/a)^γ, none for a zone with no
employment, and ::per_worker the summed output over the summed employment, the density index.
Its tests hold a doubling of density at 2^0.036, an elasticity of one giving one whatever the
layout, all of two zones' workers packed into one at 2^0.036 against an even split, and that
ratio unchanged when every area is rescaled. The crate comment names density as probing
agglomeration's output per worker.

At 95a501bc meso gains sinks. MesoSim::add_sink marks a link whose vehicles may leave the
network as they enter it, set_sink sets the share that leaves, and sink reads it; a link's
intake scales its room by the share that stays, and its arrivals lose the sink's share to
the vehicles that left. assign gives a sink link an exit arc, and Assignment::sinks gives each
sink's share as the flow leaving there over all the flow through it, zero where none passes.
Lens::set_sink sets the meso share, and the lens draws that share of the routes it builds to
leave at the sink, a route ending there leaving at the end of the link's lane. Micro no longer
logs a stop-line crossing or a conflict-point arrival for a vehicle that leaves at its lane's
end, which "goes no further, so crosses no line and reaches no point it could conflict at".
New tests hold meso's sink taking its share of entering vehicles, the assignment's share at
0.25, the share leaving micro as it leaves meso, and a vehicle whose path ends at a stop line
leaving there with no crossing and no conflict.

At 20cc0ca7 sim-core gains arsw, Ahlfeldt, Redding, Sturm and Wolf's quantitative city model at
the macro tier. Arsw holds ε, ν, λ, δ, η and ρ, the travel-time rates per second, and the shares
α, β and µ; land_ratio turns a floor price ratio into a land price ratio by the power
1/(1 − µ). A Block has its residential and commercial floor, its land and its productivity and
amenity fundamentals. equilibrium solves where one worker lives and works on blocks of given
floor, a closed city with no choice of use, by damped iteration from an even spread over floor:
commutes by the Fréchet shares over home and work pairs, wages and commercial floor prices from
Cobb-Douglas output, residential floor prices from residents' spending, productivity and
amenity raised by the travel-time-weighted density of workers and residents around a block. It
refuses a city with nowhere to live or work, a travel-time table of the wrong size, and one that
does not settle in 100,000 iterations. The module says every relation is a power or an
exponential, so a common rescaling of workers, floor or land leaves shares and price ratios
unchanged. Four tests hold residents falling off by exp(ντ/(1 + (1 − β)ε)) with no spillovers,
homes alike but for their side holding alike, shares and ratios unmoved by the units of floor
and land, and a city with nowhere to work refused.

At 9841bfa6 meso's settle prices each assignment round at the running mean of the rounds'
flows, weighting the k-th round's flows by 1/(k + 1), and starts each round from that mean; the
first round's mean is the assignment's own flows, so one that has settled stops at once. The
assign module's comment says this damps the two-cycle in which a round's waits flip routes that
are nearly tied and the next round's flip them back. A new test sets two routes of 225 and 230 m
whose second movements give way to the first links' flows, and holds both carrying more than
0.02 of the trips at route times within 1% of each other, and the assignment repeating its own
flows when started from them; the loop before failed it with every trip on one route.

At ec1c8c82 arsw's Equilibrium gains land_rent, a block's land rent as the share 1 − µ of the
rent its floor earns, floor price times residential floor plus commercial price times
commercial floor, over its land: what the land earns from the floor as it stands, in any mix of
uses. A new test holds it scaling with neither the unit of floor nor that of land. The module's
5 tests pass.

At 84fef33d a proforma module holds the residual land value pro forma's ProForma: the mean
floor's value over its building cost, the developer's profit as a share of gross development
value, fees as a share of cost, a finance rate per second and a build period in seconds.
residual gives what a unit of new floor at a price against the mean leaves for land, as a share
of its building cost, with the sale at the period's end net of profit and the cost and fees at
its middle, both discounted continuously; break_even gives the price at which it leaves
nothing. The module's comment says nothing in it weighs the residual against the land's present
use. Two tests hold the residual with no finance at value after profit less cost and fees, and
the residual rising through nothing at break-even, with finance and a longer build raising it.

At e63e0128 micro gains set_give_way_at_b_safe, off by default and documented as a gameplay
default trial for which traffic-design holds no rule: a vehicle in a lane that gives way, too
near its end to stop by the run's StopDecision, still gives way while braking at MOBIL's b_safe
with no reaction time would stop it there, and change_lanes weighs a change into a lane whose
end gives way, where the vehicle would give way, as one toward a line that is not green. A new
wants_gap holds the gap judgement apart from whether the vehicle can stop. A test holds a vehicle
at 15 m/s 40 m short going with the trial off, giving way with it on, and going 20 m short.

At ecdce135 assign gains ControlDelay, HCM 2000's control delay d1·PF + d2 with PF 1 and no
initial queue, its uniform term the lone driver's red wait over 1 − min(1, X)·g/C and its
incremental term T/4 times the HCM's bracket in SI, from k, I and T; and Signal, a movement's
reds, its open share and that delay. An Arc with a Signal costs its free time plus the delay at
its flow, and the objective integrates it by Simpson's rule over 64 strips. arcs gives every
signal-controlled movement a Signal when the meso network carries a control delay, set with
MesoSim::set_control_delay, which nothing in meso reads. Tests hold the delay at one red equal
to the HCM's formula and to the lone driver's wait at no flow, and heavy traffic spreading
across two routes until they cost the same.

At f1004db5 walkway gains crossing_flows, each crossing's expected walkers an hour when every
pair of ends exchanges walkers at a rate, those passing a node split evenly over its onward ways
and those setting out over its sidewalks only. assign gains PedestrianTurns, HCM 2000's
pedestrian adjustment for permitted turns, and Crosswalk, a crossing's walkers, the second its
walk starts and how long it is walked. When the meso network carries the adjustment, arcs scales
the capacity of each signal-controlled movement onto a link with a crosswalk by the factor, its
protected share the open time while nobody walks; a movement that gives way is an opposed left
against the flow it gives way to, and the rest are unopposed. MesoSim gains
set_pedestrian_turns and set_crosswalk, which nothing in meso reads. Tests hold the procedure's
worked right turns, 0.80, 0.50 and 0.40 into one lane at 200, 500 and 1,000 walkers an hour,
and a give-way movement's factor at its opposing flow.

At c07c5632 emission gains RollingNoise, a vehicle category's CNOSSOS-EU rolling noise by octave
band, L_WR = A_R + B_R·lg(v/v_ref) with no correction, with a_weighted, the bands' levels each
with its A-weighting summed as energy, and per_metre, that level plus 10 lg of the vehicles a
metre; and energy_sum, levels each taken a weight of times added as energy. A test holds the
level at v_ref to A_R band by band, category 1's 102.580 dB at 70 km/h and 97.635 at 50, 3 dB
for twice the vehicles a metre, and two equal levels 3 dB above one.

At 49916516 water::BreakRate gains replacements, the years at which a main of a given age is
replaced each time its rate reaches a level, by one wearing as it did from new, none if the
level is never reached and at once if it has been; and between_replaced, the breaks a kilometre
over a span with those replacements. A test holds the replacements to the life at which the
rate reaches the level, sooner by the main's age, and the breaks over two lives to twice one.

At 0587bc6f the tariff module holds a utility's charge to one account: a fixed charge a month
and blocks, each with its lower bound, its upper bound unless it is the last, and its rate.
monthly_bill sums the fixed charge and each block's rate times the slice of the month's use
within its bounds. A test holds the bill at no use to the fixed charge and at uses in the first,
second and last blocks to the sum of their slices.
At 8ebc9e8c the emission module gains AsphaltAlbedo, a surface's reflectance when laid and the
reflectance it reaches after a number of years, and at, which rises in a straight line from one
to the other and then holds. A test holds it at 0.05 laid, 0.125 at 3.5 of 7 years, and 0.20 at
seven years and at thirty. The crate's 221 tests pass.

At 2e21992b the mode choice module gains Commute::charged, which adds a charge in 1990 dollars
to the cost of each leg that drives a vehicle, shared among its riders, whole on driving alone,
a half on a shared ride of two, and one over the occupancy of three or more. A test charges 3
at an occupancy of 3.5, and holds the three driven legs' costs at 3.3, 1.65 and 0.1 plus 3
over 3.5, the walk and bike legs unchanged, fewer vehicles a person, and more walking and
cycling. The crate's 222 tests pass.

At bc153b57 the mode choice module gains Traveller, a worker's income, vehicles a worker, work
zone, car cost a metre, out-of-vehicle times, shared rides' extra times, occupancy of three or
more and bike and walk speeds, whose commute builds a Commute from a car time, a distance and a
charge, the vehicle's cost and charge shared among its riders and no transit leg; and
vehicles_per_ite_vehicle, the vehicles a split drives for each vehicle ITE counts, through
NCHRP 758's baseline. A test holds a traveller's legs and that a split counts fewer vehicles
than ITE. The crate's 223 tests pass.
At 0e42e235 sim_core::assign can follow marked trips on the routes it finds. Assignment gains
marked, the marked trips' flow on each arc, empty when none are marked; assign_meso_marked takes
the marked trips beside the trips and a warm start of both flows. Every all-or-nothing step loads
each marked trip on the same cheapest-route tree as the trips from its origin, and Frank–Wolfe
takes the marked flows the same step as the trips', the settling rounds averaging them alike,
while only the trips price the arcs, so the trips' flows are bitwise those found unmarked. A warm
start without marked flows starts them all-or-nothing at the costs the flows give. Its test
marked_trips_follow_the_trips_routes_and_leave_their_flows_as_they_were holds that a quarter of a
single pair's trips, marked, carry a quarter of every arc's flow and leave the flows unchanged.
The crate's 224 tests pass.
At 552e390b the quantitative city reports Equilibrium::utility, the expected utility of the
city's one worker, the log of the sum over pairs of blocks of e^(ε u), over ε, up to the Fréchet
scale's constant. Its module comment names the paper's own closure, population moving freely
between the city and the wider economy at a reservation utility, as the scale; H workers on fixed
floor and land move every pair's utility alike, by θ ln H with θ = η + λ + α − 1 − (1−β)(λ+α),
which Arsw::utility_in_workers gives, and every price by H^(λ+α), which Arsw::price_in_workers
gives. Arsw::open gives the workers a city draws at a reservation utility, at
ln H = (Ū − U₁)/θ, and refuses a θ that is not negative. Its test
workers_on_a_share_of_the_floor_move_utility_by_theta_and_prices_by_lambda_plus_alpha holds that
a city on a third of the floor and land moves utility by θ ln 3 and prices by 3^(λ+α), and that
each city opened at the other's utility draws three workers or a third of one. The crate's 225
tests pass.

At b2881f65 emission::line_level takes a road's sound power per metre to a distance as a line
source on hard ground spreading over a half cylinder, Lw' − 10·lg(π·d), with no air absorption,
ground effect, screening or façade reflection, and emission::Lden weights a day's 24 hourly
levels into a day–evening–night level, each period from its first hour with its penalty. Its
test a_line_s_level_falls_3_db_a_doubling_of_distance_and_lden_weights_its_periods holds that
doubling the distance takes 10·lg 2 dB off, and that with hours 7, 19 and 23 twelve hours carry
no penalty, four carry 5 dB and eight 10 dB. health::NoiseRisk gives a relative risk of 1 up to
its threshold and its ratio again for every 10 dB above; its test
noise_risk_is_one_up_to_its_threshold_and_rises_by_its_ratio_each_10_db_above holds that at 1.05
per 10 dB above 54 dB the risk is 1 at 54 dB, 1.05 at 64 and 1.05² at 74. The crate's 227 tests
pass.

At 11cc6330 idm::SpeedLimit holds a signed limit, m/s, and the share of a desired speed's excess
over it that drivers give up; desired_speed takes that share of the excess off a v0 and nothing
from a v0 at or below the limit, and on gives an IDM set with that v0. Its test
a_limit_takes_its_share_of_the_excess_off_a_desired_speed_and_nothing_below_it holds both. The
crate's 228 tests pass.

At e60bda38 MicroSim::set_drivers gives the vehicles on the road a new IDM set, the heavy ones
the heavy set if one is given and the rest the new set where they drove by the old, and
MesoSim::set_flow_density loads a new flow–density curve on the cells already built, refusing a
curve whose wave would cross a cell in less than a step. The tests
new_drivers_take_over_the_cars_and_the_heavy_vehicles_on_the_road and
a_slower_curve_loads_the_cells_already_built_and_a_faster_one_is_refused hold both. The crate's
230 tests pass.

At 7f44a5bc a link can carry its own speed. MesoSim keeps a table of flow–density curves and
each link a curve from it; set_link_flow_density gives one link a curve, refusing one whose wave
would cross the link's cells in less than a step, and link_flow_density and capacity_speed read
a link's curve. set_flow_density gives every link the run's curve again and now rebuilds the
cache of the amber a queue leaving a line needs, which it had left built from the old curve. The
assignment reads each arc's free time and capacity, and a yield's capacity, from its link's
curve. MicroSim keeps each vehicle's set with no limit beside the set it drives by;
set_link_limit signs a link with a limit, a vehicle on it drives by its set under that limit and
by its free set again once it leaves, and link_idm gives the run's set as signed on a link.
LensSim::set_link_limit signs a link in both. The tests
a_link_given_a_slower_curve_loads_by_it_and_the_rest_by_the_run_s and
a_vehicle_drives_by_the_limit_on_its_link_and_leaves_it_behind hold both. The crate's 232 tests
pass.

At a0cf3c94 MesoSim::set_closed closes a link to vehicles or opens it again. The assignment's
arcs give no way into a closed link, and set_turns sends no vehicle into one whatever share it
is given, so meso's vehicles keep off it, as do micro's, which draw their routes from meso's
shares. assign::unreachable names the first trip that has no way to its end. The test
a_closed_link_has_no_arc_into_it_and_no_share_until_it_opens holds that closing a link drops
the one arc into it, strands the trip bound for it, routes the other as before and drops any
share given it, and that opening it restores the arcs. The crate's 233 tests pass.

At 25fe771d MicroSim::start_at and MesoSim::start_at start a run's clock later "for a run that
carries on another's", and LensSim::start_at starts both tiers so many micro steps on, "micro at
that step, and meso at the end of the meso step that holds it, which it would have run
already". The test a_lens_started_later_runs_as_one_started_at_zero holds that a lens started at
step 12345 runs as one started at zero, within two vehicles over ten minutes. The crate's 234
tests pass.

At 4ec53271 the residual land value pro forma carries a levy, "A charge the city levies on
building, a share of construction cost paid with it", added to the fees in both the residual
and the break-even, and ProForma::cost gives "What building a unit of floor costs whose mean
sells for `value`". The test a_levy_is_paid_as_the_fees_are holds that with no finance a levy of
0.1 leaves 1.3 times 0.8 less 1.2, that it raises the break-even, that fees of 0.2 with no levy
leave what fees of 0.1 and a levy of 0.1 do, and that a unit whose mean sells for 130 costs 100
at a value over cost of 1.3. The crate's 235 tests pass.

NoiseRisk::over, in sim-core's health module, read at commit 9dc764c1, gives the relative risk
over a population spread across levels, each level's relative risk weighted by the people or homes
at it and taken as 1 where nothing is heard, with the number above the threshold, and none for no
population. The test
risk_over_a_population_weights_each_level_by_its_number_and_unheard_homes_are_at_one holds that
300 at 64 dB, 100 at 50 dB and 100 hearing nothing give 300 times 1.05 plus 200, over 500, with
300 above. The crate's 236 tests pass.

The debt module, read at commit 3e4fdbc8, gives the interest on an amount owed over a span of years at
a rate a year compounded yearly, the amount times the growth less one, and none when nothing is
owed. The test a_year_in_steps_compounds_to_a_year_s_interest_and_nothing_owed_costs_nothing holds
that 100 at 0.04 over a year is 4, that 365 steps adding their interest reach 104, and that
nothing or less owed costs nothing.
The network module, read at commit a4dbc418, gives LaneGraph::on_foot, the shortest ways on foot
from a link, along any link either way at its length, from either end of the link, and OnFoot::to,
the walk to another link, the whole of each link counted as a route's length counts them and the
shortest way between their ends between them, or the link alone when it is the same. The test
a_walk_goes_along_any_link_either_way_and_takes_the_shortest holds that a walker goes against a
direction of two one-way links, 200 m, rather than take the 500 m link the right way and that a link no other reaches is out of reach. The
mode_choice module's Traveller::commute now takes the walk apart from the drive, biking still the
drive's length. The crate's 238 tests pass.
The trips module, read at commit 47caf84b, gives distribute_near, which spreads each origin's
trips as distribute does except over the destinations a time is given to from it. Those keep their
share of the whole and divide it in proportion to each one's draw times e^(-nu t), nu per second.
The test near_trips_keep_their_share_and_fall_off_with_time_between_them holds that of an
origin's 4 trips a gate drawing half its destinations' weight still draws 2, that the two timed
destinations share the other 2, that at nu 0.001 the one 600 s farther draws e^(-0.6) as much as
the nearer, and that with nu 0 it is distribute's to within 1e-12. The crate's
239 tests pass.
At abd55f06 the lens keeps micro's misses, each vehicle that missed its route's next lane with
the lane it went into and when, over the last MISSES_KEPT, 60 s, which its doc comment calls
"a memory bound, not a model value", and Lens::misses gives them oldest first. Before, it took
them each step only to carry the vehicles on, and dropped them. The crate's 239 tests pass.

At eaedb311 the social force finds a walker's neighbours by walkers sorted by cell rather than
by a grid of counts over every cell the walkers span. The grid was rebuilt and prefix-summed
each step over an area as wide as the whole city, at about 2.07 m a cell. Now the walkers are
sorted stably by cell and each row of cells a push can come from is a run found by binary
search, so they are visited in the same order as before and every force is unchanged. The
crate's 239 tests pass.

At caef109c cheapest_routes grows one tree an origin rather than one a trip. It takes the trips
in order of origin, grows each origin's tree once and walks every trip of it back from its
destination, putting each route where its trip was. A tree depends on its origin alone, so
every route is the one it was. The crate's 239 tests pass, in 3.61 s against 8.88 s before.

At 166b6f1f the micro model keeps lanes closed to entry, set by close_to_entry. A vehicle that
misses its path's next lane takes an open successor of its own lane, then of another lane on
its link, before the first successor, so a closed street is not driven when the way on runs
through it. Lens::set_closed closes a link in meso and its lanes in micro together.

At 52587c9b emission::AsphaltAlbedo takes the aging model's form, α0 + A·N^B with N the years since
the surface was laid, held at α0 before then, in place of a straight line from an initial to an
aged reflectance over a number of years.

At c7decf31 proforma's ProForma gains cost_timing, the share of the build period elapsed at the
mean construction dollar, and discounts the building's cost and fees over that share of the
period rather than half of it. ProForma::growth gives the share floor grows by at a price, the
price over break-even raised to an elasticity, less one, and nothing where the price is at or
below break-even. The crate's 243 tests pass.

At 8317988e trips::distribute_near takes its friction factor as a closure of the time in place
of ARSW's nu, so the near trips pass e^(-nu t) and the gravity model the gamma curve. The new
trips::gamma_friction gives t^b e^(c t), and a test holds that it shares trips alike whether
the times are in seconds or minutes with c scaled to match. The crate's 244 tests pass.

At 1d062a6d assign.rs routes by conjugate Frank–Wolfe: "a step toward a mix of the cheapest
routes at the new costs and the point the last step headed for, conjugate to the last
direction", after Mitradjieva and Lindberg, with the mix's weight on the last point at most
0.99; marked trips "take every step the trips take, toward the same mix of the cheapest routes
the trips are put on and as long a step". The relative gap it stops at, and its iteration cap,
are as before. The crate's 244 tests pass.

At 8026a398 idm.rs adds CurveSpeed, "a power relation of speed to radius", with `at(radius)` and
`cap(radius, params)`, which lowers a set's v0 to the relation's speed. micro.rs carries `caps`,
"the speed each link's bend caps a desired speed at, m/s, by link id", set by `set_link_cap` and
read by `link_cap`; `signed` gives a vehicle its set "as the limit on lane's link has it, its v0
then no more than the link's cap", and the step signs every vehicle when either limits or caps
are set. The test a_cap_holds_a_vehicle_under_the_limit_it_drives_by_and_lifts_with_it finds a
cap of 8 under a limit of 10 at share 0.5 giving v0 8, a cap above the limit leaving the
limit's v0, the cap alone giving 8, the vehicle under 8.5 m/s along the link, and the set's v0
back after the next step on the link beyond. lens.rs's `set_link_limit` takes the cap beside
the limit and the curve. The crate's 245 tests pass.

At cb44e0e6 Traveller gains car_cost_per_trip, what each of a vehicle's trips costs beside its
distance in 1990 dollars a trip, and commute prices a vehicle at car_cost × metres plus it,
shared among the riders [1, 2, occupancy_3plus] as before. The test adds a traveller at 0.5 a
trip over 3,000 m at 0.10 a km, whose drive-alone leg costs 0.8, shared ride of two 0.4 and of
three or more 0.8/3.5, with every leg's time unchanged. The crate's 245 tests pass.

At 8a40ba37 health gains Annoyance: coefficients of a quadratic in a level, %HA = a + b·L + c·L²,
the range the curve was fitted between, and the odds ratio per 10 dB. highly_annoyed reads the
curve at the level held within the range, "since a quadratic turns up again below its minimum";
odds_ratio gives the ratio per 10 dB to the power of a tenth of the difference between two
levels; over weights the share across a population with the level each number is exposed to,
none where nothing is heard, and gives the share and the number, None for no population. The
test guski_s_curve_gives_ten_percent_at_53_3_db_and_holds_outside_its_range holds the curve
within 0.05 of 10% at 53.3 dB, within 0.01 of 20.87% at 65 dB, between 7.9 and 8.0% at 45.6 dB,
equal at 30 and 40 dB and at 90 and 80, and the odds 3.033 from 60 to 70 dB, its inverse back
and 1 at no change; annoyance_over_a_population_weights_each_level_and_counts_none_where_nothing_is_heard
holds the weighting with an unheard hundred counting toward the population and not the annoyed,
and None for no population. The crate's 247 tests pass.

At 856023b9 transformer gives the day beside the steady form. Thermal::top_oil_ultimate and
hot_spot_ultimate return each rise's ultimate value at a load K; Thermal::day takes 24 hourly
loads, R, the oil and winding time constants in seconds and a step, runs the top-oil and
hottest-spot rises toward their ultimate values exponentially, repeats the 24 hours until the
top-oil rise returns to within 0.01 °C of its start or a thousand days pass, and returns the
hottest-spot temperature at every step; Aging::equivalent returns F_EQA, the mean of F_AA over
a slice of temperatures. The test a_day_s_aging_follows_the_hours_through_the_time_constants
holds that a steady day equals the closed form at every step, that a day peaking at rated load
with a trough stays under 110 °C and gives F_EQA below 1, and that a shorter winding constant
reaches a higher hottest spot sooner. The crate's 28 tests pass.

Re-read at 8ba96f4c. pavement::Improvement::over_raising(pavement, esals, periods, sn_floor)
runs the period loop as over did and, after each improvement, sets the condition's
structure.sn to its max with sn_floor; over calls it with 0.0. The test
raised_to_a_floor_above_its_design_at_its_first_improvement_a_street_is_not_improved_again_for_decades
designs a street for 500 ESALs a day over 20 years at the worked example's constants, holds that
the schedule raised to 4.5 shares its first improvement with the plain one and has one in 60
years where the plain has more, and that a floor one below the structure returns the plain
schedule. The crate's tests pass.

Re-read at eace5bf2. DischargeObserver no longer carries one vehicle length: in observe it reads
each vehicle's own driver().length and times the rear over the line by it, so a heavy vehicle's
headway is its own rear's. The four discharge tests pass unchanged.

Re-read at 76b83c7a. micro: Vehicle::from returns the lane whose end the front last crossed, None
when placed or inserted. MicroSim::hanging_back(first, lane) scans graph.successors(lane) for the
rearmost vehicle, by the lens's first, that crossed there from lane with s - length < 0, and
returns the one whose rear hangs farthest back with that rear, negative from the start. ahead's
loop asks it first on each lane, before stops_at: a hit judges the line (stops_at with no leader,
setting line_behind_leader on true) and returns gap dist + rear, the leader's v, vehicle true,
leader Some(j) and headway dist + rear + length. The first(nxt) branch clips a leader whose from is
some other lane to rear.max(0.0). change_lanes skips a vehicle with from Some and s < length;
with no new leader it reads hanging_back on the target as `beyond`, refuses the change at a gap
of 0 or less and marks that vehicle near. The a_c_new loop over beyond from the first draft is
gone, since ahead on the target now reads it. Three tests:
a_change_is_refused_under_a_rear_hanging_back_from_the_lane_after (two-lane approach, kerb lane
to straight and turn, 19.8 m vehicle just into the turn; a change at 390 m refused, at 370 m
made), a_rear_hanging_back_from_a_lane_the_route_does_not_take_leads_a_vehicle_all_the_same (gap
30 + rear to the vehicle in the turn from a car routed straight on),
a_vehicle_whose_rear_is_still_over_the_junction_does_not_change_lane_until_it_is_clear (changes at
s between 19.8 and 23.8 with a car standing 30 m past the line) and
a_leader_that_crossed_from_another_approach_is_read_at_the_exit_lane_s_start (gap 3.0). discharge:
Track carries queued; a car behind a registered head is marked queued with head_ready cleared,
heads are taken from the line back, a queued car heads nothing until it moves off, and the test
a_car_behind_a_head_belongs_to_its_queue_and_heads_none_of_its_own holds 58 to 60 queues at
strictly increasing cycles with every queue at least four cars. The crate's 255 tests pass.

Re-read at e4b4b11f. micro: from 368bcd8d Ahead carries across, Some(leader index) when the
leader came onto the lane after from another approach and was read at its start, and
MicroSim::across keeps per step (vehicle, leader, gap, lanes on), given by across_leaders. From
e4b4b11f Asked names the term that bound a vehicle's acceleration, Leader, HangingRear, Across,
LineBehindLeader, Outside, Walkers, GivingWay, Line, Free and LaneChange; Ahead carries
hanging; Hardest holds vehicle, asked, measure, by and v; the step loop sets asked_by beside
acc, change_lanes is read against a copy of the searched accelerations so a change's own
setting is LaneChange, and the update loop keeps the hardest (v_start − v) ask as hardest, given
by hardest_asked, None when no vehicle braked. Log.max_braking's doc reads "Largest deceleration
any vehicle's model asked of it, m/s². A vehicle asked to brake at a stand moves nothing, and
the IDM's ask grows without bound as the gap it reads closes, so this can far exceed anything
applied: see max_braking_applied", and max_braking_applied is "Largest deceleration any
vehicle applied over a step, its speed lost over the step divided by the step, m/s²", set from
(v_start − veh.v) / dt. The test
a_leader_that_crossed_from_another_approach_is_read_at_the_exit_lane_s_start now places the
car at 398.5, a 1.5 m gap under s0, and holds across[0] at 1.5, the hardest by Across at v 0
with measure 1.5 and asked over 0, the car's v 0, max_braking equal to the ask and
max_braking_applied 0. The crate's 255 tests pass.

At 0c3cec31 proforma gains Stages, approval and lease_up in seconds, default none, and
residual_staged, break_even_staged and growth_staged price them: the sale is discounted over
approval, the build period and lease-up, the building over approval and its cost timing's share
of the build period. residual, break_even and growth call the staged methods with no stages, and
no_stages_price_as_the_build_period_alone holds them equal exactly;
approval_discounts_the_residual_and_leaves_break_even_where_lease_up_raises_it holds the
residual scaled by exp(−r·A), break-even unmoved by approval and raised by exp(r·L) by lease-up.
The crate's 257 tests pass.

At 4bd5fd5b trips gains balance and Balanced: a table's trips scaled to each destination's
attraction and back to each origin's sending, pass by pass, until the most any destination
misses by is within a tolerance or a number of passes is reached, returning the passes made and
that misfit; a_balanced_table_keeps_what_each_origin_sends_and_draws_what_each_destination_attracts
holds a seed from distribute_near to its rows and columns and a balanced table to no further
pass. The crate's 258 tests pass.
