---
name: city-engine game crate
description: The headless game loop — a clock over sim-core's fixed micro steps, the lens it steps from a8daa56, the assignment it runs every five game-minutes from 12ce4c9, and the starter city it runs.
type: document
location:
  - kind: file
    value: crates/game/src/lib.rs
---

Read at commit c3b13c3, and again at 86ba7d0, with crates/game/src/clock.rs and crates/game/src/city.rs. lib.rs says
a front end calls Game::frame "once a frame with the real time the frame took, reads the
simulation through Game::sim, and sends commands in", and that the loop "runs the micro tier
only, over the whole city: meso and macro do not exist yet, so there is no lens". MICRO_STEP
is 0.05 s and MAX_STEPS_PER_FRAME is 400. MicroDefaults::load reads the IDM set, the stop
decision set and MOBIL through binding::game_micro_idm, game_stop_decision and game_mobil;
Game::new turns lane changes on. clock.rs says game time owed beyond max_steps "is dropped, not
carried, so a slow machine runs the city slower instead of falling ever further behind".
city.rs builds the grid from starter-city.toml: each lane runs straight on through every
junction, each lane into a junction inside the grid has its direction's signal, and each lane
leaving the city's edge is fed at the demand headway, with Route::Follow. The crate's five
tests are sixty_frames_a_second_run_twenty_steps_of_0_05_s,
speed_scales_game_time_and_zero_pauses, time_beyond_the_frame_budget_is_dropped_not_carried,
the_starter_city_fills_and_drains and the_frame_rate_does_not_change_the_city, which runs two
minutes at 30 and at 60 frames a second and requires the same vehicles at the same positions
and speeds.
At 86ba7d0 city.rs gives each stop line the city's amber and names every crossing of an
east–west lane's path with a north–south lane's inside a junction as a conflict point,
"opposing lanes pass side by side". Two tests join: the_starter_city_amber_leaves_no_dilemma_zone,
which holds the city's amber at or above dilemma_free_amber at the IDM set's v0 and vehicle
length, and the_starter_city_fills_and_drains now requires no crossing on red, some on amber,
and a least post-encroachment time no shorter than the all-red.
At 7780604 city.rs says the city "drives on the right, so the turn across oncoming traffic is
the left", that every approach "has a left-turn lane outside its through lanes, and left turns
go only on their own arrow while oncoming traffic is held: protected-only phasing, so no driver
judges a gap", and that right turns go "from the kerb lane on the through green, and never on
red". Signals::green gives four phases, east–west left, east–west, north–south left,
north–south, each followed by amber and all-red. Every vehicle drives a Route::Path: each
through lane is fed at the demand headway, and each street direction feeds a left and a right
stream for each junction it crosses at the turn headway, their starts spread over it. Two
approach lanes are a conflict point "unless they come from the same approach or go on the same
phase"; "opposing through lanes pass side by side, and so do opposing left turns". The new test
no_two_phases_are_green_at_once_and_each_has_its_change_interval_after_it passes, and
the_starter_city_fills_and_drains now requires more than 10 left turns, 7 tests in all.
At db5ef7e lib.rs says "meso_city loads the same city on the meso tier, beside the loop
rather than in it; macro does not exist yet", at MESO_STEP, 1.0 s, on MesoDefaults read through
binding. city.rs lays the city out once as a plan of graph, lines, streams and conflict points;
build_meso feeds "each stream ... its first link as a steady flow, and each link's turning
shares are the streams' flows through it, so the meso city carries the micro city's demand",
and "conflict points belong to the micro tier and are not used". The new tests
the_starter_city_fills_and_drains_on_the_meso_tier and
the_two_tiers_carry_the_starter_city_in_about_the_same_time pass, the second holding time in
the city, vehicle-seconds over vehicles entered, within 5% between tiers over ten minutes, 9
tests in all.
At a4f910c lib.rs says a front end "reads the simulation through Game::lens, and sends commands
in, among them where the camera looks", and that "the loop runs the lens (decision §2): meso
over the whole city, and micro on the links in view, with vehicles handed over at the cordon
between them. Above LENS_MAX_SPEED the lens empties and the whole city runs on meso, and it
comes back when the game slows (decision §4)". LENS_MAX_SPEED is 20.0, "the speed the frame
budget is sized for, an engine setting, not a model value or a gameplay default: what it
trades is frame time, not how traffic behaves". A View is a box in the plan's metres, and the
links inside the lens are those "whose ends are both in view"; Game::new starts with the whole
city in view. The lens is seeded with LENS_SEED, 1, for its route draws. city.rs gains
build_streets, the city's "lines and conflict points and no sources: for the lens, where
vehicles come in from meso". Game::sim is gone. The game's micro clock still runs while the
lens is empty, stepping meso every twentieth step. Three new tests pass:
a_lens_on_the_middle_of_the_city_keeps_every_vehicle, on the 24 links among the nine
junctions; moving_the_camera_keeps_every_vehicle; and
above_its_speed_the_lens_drops_to_meso_and_comes_back. the_starter_city_fills_and_drains now
runs on the lens with the whole city in view and requires meso's cells to hold no vehicle, and every test that runs the loop checks after each frame that vehicles entered equal
vehicles left plus those in the city; 12 tests in all.
At 12ce4c9 lib.rs says "every [`ASSIGNMENT_INTERVAL`] of game time, macro routes the city's
trips to user equilibrium and sets meso's turning shares from the result (decision §2), and
the lens draws the routes of vehicles entering it from those shares". ASSIGNMENT_INTERVAL is
300.0, "game seconds between macro assignments (decision §4)", and ASSIGNMENT_CONVERGENCE stops
at a relative gap of 1e-4 or 200 iterations, "an engine setting, trading how near equilibrium
the routes are against the time it takes, not a model value or a gameplay default".
MacroDefaults::load "reads the game's macro picks from gameplay-defaults.toml and BPR's a and b"
from the pack; Game::new takes it and assigns the city's trips before the first frame. city.rs
gains StarterCity::trips, "the city's demand as trips: each stream from the link it enters on
to the link it leaves from, at one vehicle a headway". Two new tests pass:
the_city_s_trips_are_routed_to_equilibrium_and_all_reach_the_edge, which requires the gap
under 1e-4, every trip leaving by an arc out of the network and the busiest movement under
v/c 1; and the_assignment_runs_every_five_game_minutes. Before 9857cf6 two tests failed once
the assignment set the shares, moving_the_camera_keeps_every_vehicle and
above_its_speed_the_lens_drops_to_meso_and_comes_back, the second with a smallest gap of
−2.56 m at 360.65 s: when the lens came back, vehicles it put in short of red lines went
through on red and cut in. 14 tests in all.
At 9b0c004 lib.rs adds that "the city's demand follows the time of day: each game hour its
streams run at that hour's share of the day's trips against the busiest hour's, and macro
assigns again as the hour turns". MacroDefaults gains demand, "when the city's trips start,
with the set and purpose it came from", loaded from land-use-activity's pack. Game::time_of_day
is "seconds past midnight on the game's clock", from the level's starts_at, and Game::demand is
"the city's demand this hour, as a share of its busiest hour's". Each step that crosses an hour
sets meso's demand factor and assigns at once; otherwise the assignment keeps its five
game-minutes. Two new tests pass: demand_follows_the_hour_of_day_and_is_assigned_again_as_it_turns,
which starts two minutes before 08:00 and requires the demand to rise to 1 and an assignment
at 120 s carrying the level's unscaled trips; and
the_game_clock_counts_from_the_level_s_start_and_wraps_at_midnight. 16 tests in all.
At 2813fda lib.rs says "each gate's trips go to the other gates' exits by the game's trip
distribution, so which way vehicles turn is the assignment's". city.rs drops the level's
turning streams and its micro-only builder, and adds Gate, "where one street meets the city's
edge: the link vehicles enter on and the link they leave by, and how many vehicles a second it
sends in in the day's busiest hour"; StarterCity::gates gives "the city's gates, in the day's
busiest hour", and the meso build puts one source on each gate's entry and sets no turns.
city_trips gives "the city's trips in its busiest hour: each gate's vehicles spread over the
other gates' exits, each exit drawing as many as its own gate sends in, by the gameplay default
`macro-trip-distribution`. No trip leaves where it came in." MacroDefaults gains distribution,
loaded through binding. route routes trips on meso's movements to user equilibrium "with the
turning shares out of each link it gives", and meso_city now loads the city "with its busiest
hour's trips routed". the_two_tiers_carry_the_starter_city_in_about_the_same_time now runs the
lens with the whole city in view from 08:00 against meso alone, and holds meso to between 1 and
1.2 times micro's time where it held them to 5%: "it shares a cell's demand among its
movements, so a left turn held for its arrow holds back the through vehicles beside it, where on
micro the left-turn lane runs the whole block and blocks nothing. With the trip distribution
about two vehicles in five turn, and meso takes about 14% longer". 16 tests in all.
At 7294455 the_two_tiers_carry_the_starter_city_in_about_the_same_time holds meso to between
1 and 1.1 times micro's time, where it held 1.2: "A left-turn lane is a lane group of its own
on meso, so a left turn held for its arrow holds back nobody until its lane is full, as on
micro. What is left, about 7%, is mostly the amber: meso counts it as red, where on micro a
driver too near the line to stop goes through. How much of the amber drivers use is open, and
none is assumed." 16 tests in all.
At 6492e4f MesoDefaults gains amber, "the stop decision by which meso uses the amber", loaded
through binding::game_meso_amber, and meso_city sets it on the meso tier before routing.
the_two_tiers_carry_the_starter_city_in_about_the_same_time holds meso to between 1 and 1.05
times micro's time: meso "uses the amber as micro's vehicles do, by the same stop decision. Meso
still runs about 4.5% slower, within the 5% the tiers agreed to; why it is slower at all is not
settled." Its run gives micro 95.1 s and meso 99.4 s. 16 tests in all.
Re-read at f650f37 for the city's lane wiring and the tiers' agreement test. In
`StarterCity::build`, lane i of a link feeds lane i of the next on its street, and its innermost
through lane also feeds the next link's left-turn lane; a left-turn lane feeds the innermost
through lane of the street to the left, and a kerb lane the kerb lane of the street to the
right. So a link's left-turn lane is reached only from the link before it on the same street,
and with two through lanes a vehicle on a kerb lane, as after a right turn, reaches no
left-turn lane further on. The test the_two_tiers_carry_the_starter_city_in_about_the_same_time
keeps its bound, 1 to 1.05, and now says meso runs slower "not for a slower model: the lens
draws routes only through turns its vehicles' lanes lead to, and a block's left-turn lane is
reached only from the block before it on the same street, so a vehicle that has just turned onto
a block never turns left at its end, and micro takes fewer of the short left arrows than meso's
shares send. On the shares micro's vehicles took, meso is the faster." At 43cd25a, 9721d23 and
530f240 the crate gains two probes, examples link-probe and turns-probe.
At e27e3f5 `MicroDefaults` gains `for_route`, read through binding::game_route_lane_changes,
and `Game::new` sets route lane changes on the starter city's micro tier. The test
the_two_tiers_carry_the_starter_city_in_about_the_same_time now bounds meso over micro to 0.95
to 1, and says "the tiers carry the same turns, and meso now runs about 2% faster, within the 5%
the tiers agreed to"; it failed on 1 to 1.05 with "micro 101.2 s, meso 99.4 s". At 1712b00
turns-probe counts lane changes and missed turns, and turns taken by direction against meso's
shares and against the turns drawn.
At 7b72157 turns-probe counts each direction once; 1712b00 had committed its direction loop
twice, doubling the counts it printed, though the counts recorded at 1712b00 came from a run
before the copy. At 895065b link-probe prints each movement's hourly flow on micro beside its
share. At b41cc4e turns-probe takes LEFT, a left arrow in seconds for the city, and ACCEL, a
multiple of micro's IDM acceleration a that leaves meso's curve as it is. At 07342af the crate
gains a probe, example green-probe, of one signalized lane on micro and meso.
At 074a520 `MesoDefaults` carries `start_up` and `meso_city` sets it, charging each start "the
time micro's IDM set loses reaching speed". The test
the_two_tiers_carry_the_starter_city_in_about_the_same_time bounds meso over micro to 0.98 to
1.02; over ten minutes it measured micro 101.17 s and meso 101.20 s a vehicle. At 4e28d95
green-probe charges meso's starts by that default, and NOSTART runs it without.
At bcafec5 `Game::with_seed` builds the game as `Game::new` does with another seed for the
lens's route draws; `Game::new` still uses LENS_SEED, 1.
At 6a6342c that test becomes
over_twelve_seeds_meso_carries_the_starter_city_a_little_faster_than_micro: it runs the lens
from seeds 1 to 12, each on its own thread, and bounds meso over micro's mean to 0.94 to 1.0,
"and would need to move if meso were given that overflow delay". Over ten minutes, at game
speed 10, it measured micro 101.2, 105.7, 104.8, 106.6, 106.7, 105.6, 102.5, 106.7, 106.6,
102.2, 106.0 and 107.4 s a vehicle, a mean of 105.2 s, and meso 101.2 s, a ratio of 0.962.
At e1630fd turns-probe takes SEED as the meso example does. Run over 30 minutes with SEED 1 to
12, it gave micro 113.2, 118.8, 117.2, 117.9, 119.3, 120.8, 117.0, 117.9, 118.9, 117.1, 116.3
and 118.5 s a vehicle, a mean of 117.74 s, against meso's 111.6 s; with LEFT 10, 113.4, 116.2,
113.9, 115.8, 116.8, 118.6, 114.3, 116.3, 114.5, 115.6, 114.7 and 114.9 s, a mean of 115.42 s,
against meso's 113.6 s.
At 3fadbf7 the crate adds EnvironmentDefaults, whose pm25 is read from urban-environment-health's
pack through binding::game_non_exhaust_pm25, and Game::link_metres, "Metres driven on each link
so far, summed over vehicles and over both of the lens's tiers, by link id". The twelve-seed
tiers test, renamed over_twelve_seeds_meso_carries_the_starter_city_a_little_faster_than_micro_over_the_same_distance,
also holds the metres meso drives over the 10 minutes to within 1% of micro's mean over the
seeds.
At cea2699 MacroDefaults adds generation, read through binding::game_trip_generation,
with departures and check; Game::load refuses a level whose site has no rated land use or a
size in another intensity. gate_rates gives each gate "the weekday trips leaving the sites
behind it, at the busiest hour's share", and city_trips and meso_city take it in place of the
headway. Tests hold west 1 at 800 × 9.43 / 2 × 0.129 / 3600 vehicles a second, and the
assignment test still finds no movement at v/c 1 or above.

At 7aa631a MacroDefaults::demand holds start-time shares by land use, and departures_in gives
a site's trips "in `hour` of a weekday: its departures at its land use's share of that hour".
gate_rates and city_trips take an hour, busiest_hour gives "the hour of the day in which the
city's gates together send in the most", and meso_city sends and routes "as in `hour`". The
game sets each gate's meso source to its own rate as the hour turns and routes that hour's
trips, rather than scaling one busiest hour; Game::demand is the city's sum against its busiest
hour's, and Game::gate_rates is new. Tests hold west 1 at 800 × 9.43 / 2 × 0.065 / 3600 vehicles a
second at 7:00, find the city busiest at 17:00, and run the twelve-seed test of the tiers there,
where micro's mean is 103.2 s against meso's 101.4.

At bdcd655 Game::pm25 totals non-exhaust PM2.5 over both tiers: "Each micro vehicle's metres
take its own mean speed on micro, to when it left or to now, as the trip mean speed. Meso keeps
no vehicle apart from another, so its metres take the mean speed of all of them". A test finds
the Tier 2 factors at the source term's figures for a medium car, and 83% of five minutes'
metres, with the whole city in view, on trips slower than 40 km/h. The meso example's last line
gives micro 6.51 g and meso 6.76 g at meso's mean speed of 20.5 km/h.

At 4d28028 a permissive left turn gives way after its arrow: the plan makes each left lane
give way to the oncoming lanes of another phase, on micro and on meso, by the pack's
with-left-turn-lane set, and route assigns with assign_meso over ASSIGNMENT_ROUNDS, 10. A test
counts left turns that cross after their arrow's amber, 63 of 156 in five minutes, and the
least post-encroachment time stays at or above the all-red. At 05493be the tiers test's comment
records micro from 82.2 to 90.5 s over seeds 1 to 12, 86.8 on the mean against meso's 84.8,
"what that gap is now made of has not been measured".

At 88cc2db the tiers test's comment says that "below capacity meso's giving-way movement sends
what arrives with no delay, where micro's drivers wait for gaps, and with micro's critical gap
at 0 the gap falls to 1.3%, so giving way is about 1.1 points of it".

At 62c7878 route_from takes each link's turns from `Assignment::all_turns`. At 5eac1b4 Game
keeps `network`, "Meso as an assignment reads it, its network, signals and stop decision,
which nothing in the game changes once it is built: taken then and shared by every
assignment's thread, so that starting one does not copy meso on the frame", and each hour's
trips as an `Arc<[Trips]>`; `start` clones the two handles. The game's tests pass, and the
probe's hashes matched the run before.

At e5bc612 binding's `game_social_force` binds the social force model on the set
`pedestrian-micro-model` names, refusing any but the 1995 simulation set, since "the V⁰, U⁰
and 2φ entries quote the 1995 simulation set", and refusing each of those entries once the
set has the value. The game's `PedestrianDefaults` loads it, and a test reads τ 0.5 s, σ
0.3 m, R 0.2 m, c 0.5, v^max 1.3·v⁰, V⁰ 2.1, U⁰ 10 and 2φ 200°, with v⁰ normal about 1.34 m/s,
sd 0.26. At 649808a the ellipse step is 0.25 s and the binding refuses `pedestrian-walls`
other than "impassable"; conformance outcomes stay at 20 of 37. No game loop runs walkers.

At e1668f6 the game's `ModeChoiceDefaults` loads binding's `game_work_mode_choice` from
travel-demand's pack: "How the game's workers would choose a mode for the trip to work, with the
id of the set the coefficients came from. Nothing in the loop runs it: the game's trips are ITE
vehicle trips, which count vehicles rather than people". A test reads set
table-9-3-model-26w, θ 0.725 and 0.242, the five mode constants, the vehicles-per-worker terms
with one for both shared rides, travel time on the motorized modes at −0.0149 a minute, and the
income terms at −0.004, −0.0097 and −0.0068 a thousand 1990 dollars for transit, bike and walk.

At 79cf5ea the game's `PersonTripDefaults` holds "How the game's ITE vehicle trips would become
person trips and those become vehicles again", loading the baseline from land-use-activity's
pack; "Nothing in the loop runs them." A test reads a baseline of 1.035 persons a vehicle with
no transit and no walking or biking, 3 in a shared ride of three or more, and 1,035 person trips
from 1,000 vehicle trips, and has the binding take 1.02 and 1.05 and refuse 1.1.

At cdbd240 city.rs gives `Site` a `distance`, "Metres along the road from the gate to the site,
where its trips start and end. It lays out the map, as the streets do; nothing in the game loop
reads it." parse refuses a negative one, and a test refuses a site without one.

At 58e49c3 the test `walkers_run_the_1995_set_from_the_pack` reads V⁰, U⁰ and the ellipse
step from the pack, the step now 2 s; conformance is 20 of 39. No game loop runs walkers.

At 194f37a MicroDefaults holds free_start, "The a a queue's head moves off with, from the
same set, if it carries one, and the clear distance ahead within which a vehicle ends it", read
through binding::game_micro_free_start, and the starter city's micro tier calls
set_free_start with both. The game's queue heads therefore move off at 1.9 m/s² where they
moved off at 3.814, and the game's state hashes change from this commit.

At 9658a63 the tiers test's comment says that once micro's heads took the free-start a,
"micro took 88.6 s on the mean" and meso, charging starts at the set's a, "ran 4.2% faster";
reckoned at the free-start a, "meso takes 86.5 s, 2.3% faster". The heads "also cost" micro
about one vehicle a cycle at a line, "which meso's start-up, taken off its cells," does not.
The bound is unchanged, and the crate's 23 tests pass.

At ea97547 the tiers test's comment says holding meso's queues back for their slower heads
"takes meso from 86.51 to 86.54 s" and micro "from 88.57 to 88.60", "so the gap stays 2.3%".
The bound is unchanged, and the crate's 23 tests pass.

At 9a634cc MesoDefaults carries giving_way_delay and meso_city sets it on the meso tier. The
tiers test's comment says the charge takes meso to 86.6 s "and leaves micro at 88.5, so the gap
falls from 2.4% to 2.2%", because most of the city's permissive turns cross with a queue ahead,
held at Drew's capacity, and are not charged. The bound is unchanged, and the crate's 23 tests
pass.

At a011932 the game's assignments charge the wait through meso_city's meso, unchanged in the
game crate, and its 23 tests pass. At 19e920b the tiers test's comment gives meso 78.9 s and
micro 83.3 with the wait in the assignment, a gap of 5.6% within the unchanged bound of 6%.

At f710947 the game's assignments charge the wait at red, and its 23 tests pass. At 47a4a95
the tiers test's comment gives micro 95.4 s and meso 94.2, "so the gap falls to 1.3%. The bound
below holds meso to within 6% faster and no slower."

At c25895a starter-city.toml's grid gains lane_width, 3.6 m, and sidewalk, 3.0 m, "Only
walkers read it". StarterCity::walkway: "A sidewalk runs along either side of every street, edge
to edge", and "Every junction has a crossing over each of its four legs", each a Crossing with
"the phase whose through green it runs beside" and "its length from kerb to kerb". At 1032cc4
Game::load puts walkers on it through set_walkers: "They walk on micro's step while the lens is
on, beside the vehicles but apart from them: nothing a vehicle does sees a walker, nor a walker
a vehicle." A crossing is open from the start of its phase's green for the walk interval.
PedestrianDefaults::check refuses a city unless each crossing's "WALK from the start of the
green it runs beside, and its clearance to the end of that green's amber and all-red" fit.
Walkers draw from WALKER_SEED, apart from the lens's, and leave above LENS_MAX_SPEED.
WALKER_REACH, 1.5 m, is "an engine setting of the walkers' routing". The tests
walkers_change_nothing_vehicles_do, walkers_come_in_step_off_only_on_walk_and_leave,
walkers_leave_above_the_lens_s_speed_and_come_back_below_it, a_green_too_short_to_cross_in_is_refused
and the_starter_city_s_walkway_crosses_every_leg_of_every_junction_and_no_wall pass, and
the_frame_rate_does_not_change_the_city now compares walkers too. The crate's 28 tests pass.

At c8cbfbc each Crossing also carries "the two links of the leg it lies over, the one into the
junction, whose end it is over, and the one out of it, whose start it is over", the junction,
the leg's direction, and median, "how far right of the junction, looking along `leg`, the line
between the lanes into the junction and the lanes out of it runs", half a lane. Crossing::half
gives "Whose lanes `x`, on the crossing or at a corner it joins, is beside: the link out of the
junction's, as traffic keeps right, or the link into it's, its left-turn lane among them." Each
step with walkers on, Game::frame marks a half in use for "anyone on a crossing beside the lanes
they drive on or heading for them", by the walker's position and its goal, and sets the lens's
crossings from it. walkers_change_nothing_vehicles_do gives way to
vehicles_give_way_to_walkers_and_only_walkers_change_what_they_do, in which two games without
walkers agree and log no over_walkers and the game with them differs; and
each_crossing_lies_over_the_end_of_its_leg_s_link_in_and_the_start_of_its_link_out checks each
crossing's links, its place on the leg and that its halves lie over the through lanes out and the
through and left-turn lanes in. At 8836487 set_walkers says a micro vehicle that can still stop
holds "while anyone on a crossing it would drive over is on the half beside its lanes or heading
for it, by the gameplay default `vehicle-yielding-to-walkers`", and PedestrianDefaults::load runs
binding::game_vehicle_yielding. The crate's 29 tests pass.

At 202555f PedestrianDefaults carries `yield_heading`, from binding::game_vehicle_yielding, and
Game::frame marks a walker's goal half of its crossing in use only when it is set, as it is by
the game's value; a walker's own half is marked either way. The crate's 29 tests pass.

At a60e2ed PedestrianDefaults carries `meso_holds`, from binding::game_meso_walker_holds, and
Game::set_walkers sets it on the lens with Lens::set_meso_walker_holds, so with live-crossings the
crossings Game::frame marks reach meso too. The crate's 29 tests pass.

At debb640 Game::link_pm25 gives "Non-exhaust PM2.5 emitted on each link so far, kg, by link
id: each tier's emission, as `pm25` takes it (the rustdoc link dropped), spread over the links by the metres
driven on them on that tier, so the links sum to the city's total. Trip mean speeds are not kept
by link, so a link's share is its metres' and not its own traffic's speed." Game::pm25 now sums
the same two tiers. each_link_s_pm25_follows_its_metres_and_the_links_sum_to_the_city_s runs
300 s with the middle of the city in view and holds that the links sum to Game::pm25 within
1e-9 of it and that a link has PM2.5 exactly when it has metres. The crate's 34 tests pass.

At 81f7de8 FleetDefaults reads the three fleet defaults, and Game::load calls Game::set_fleet,
which "Gives the city heavy vehicles: `fleet`'s share of the trip ends at its industrial parks,
routed with each assignment, entering micro in each link's heavy share and driving by `fleet`'s
heavy set. Their metres are kept apart on micro, and on meso, which keeps no vehicle apart, are its
metres in each link's share." heavy_trips scales each trip by "the larger of the shares of its
gates' trip ends that are heavy". heavy_shares puts the heavy trips "each put whole on its cheapest
route at the costs `a`'s flows give meso's arcs, over all of `a`'s flow through the link, and no
more than all of it", and says "The heavy trips are not assigned to equilibrium with the rest, as
the assignment keeps no route of any trip: this stands in for that, so a link's share is an
approximation." Game::heavy_link_metres sums both tiers. heavy_vehicles_drive_from_the_industrial_parks_on_both_tiers
runs 300 s with the middle of the city in view and holds that some links and not all have a heavy
share, that each link's heavy metres lie within its metres, that heavy metres are above none and
below half of all, and that micro's heavy vehicles drive by the heavy set. In that run heavy
vehicles drove 7,991 of 131,632 m, 1,316 of micro's 48,438, on 46 links with a share, the highest
0.231. The crate's 35 tests pass.

At a5261c6 PavementDefaults loads the pavement and the ESALs a vehicle, and Game::link_esals gives
"The ESALs each link has carried so far, by link id: the times heavy vehicles and cars have driven
its length, on both of the lens's tiers, at their ESALs a time. A link's ESALs all count against
its one pavement, however many lanes share them."
only_heavy_vehicles_wear_the_streets_and_each_link_s_esals_are_its_heavy_passes runs 300 s with
the middle of the city in view and holds that each link's ESALs are its heavy metres over its
length, that some links carry ESALs and some none, and that the most any link carried is under a
ten-thousandth of the pavement's life. The crate's 36 tests pass.

At e51a1bd FleetDefaults takes share_130 from land-use-activity's pack and PavementDefaults its
ESALs from civic-infrastructure's. The pavement test, renamed
heavy_vehicles_wear_the_streets_most_and_each_link_s_esals_are_its_passes_by_class, holds that
the ESALs a vehicle brings are 0.0008 for a car and 1.09 for a heavy vehicle, that each link's
ESALs are its heavy metres at 1.09 and its other metres at 0.0008 over its length, that cars
wear some link no heavy vehicle drove, and that the most worn link is one heavy vehicles drove.
In a run of that test 48 of 48 links carried ESALs, 16 of them with no heavy vehicle, and the
most worn carried 3.33. In heavy_vehicles_drive_from_the_industrial_parks_on_both_tiers heavy
vehicles drove 6,728 of 132,043 m, on 46 links with a share, the highest 0.196. The crate's 36
tests pass.

At f08e97f PavementDefaults holds a design, not a pavement. Game::esals_a_day gives "The ESALs
each link carries in a weekday", each hour's trips assigned to equilibrium on meso's network as
the game routes them and its heavy trips on their cheapest routes for each link's heavy share,
and Game::pavements designs each link's pavement for them. The pavement test now holds that every
link carries ESALs in a day, that each link's pavement carries 20 years of them in its life, that
300 s of traffic is under a ten-thousandth of it, and that the busiest link's SN is above the
quietest's. The crate's 36 tests pass.

At c3c37e8 PavementDefaults carries the HERS rule, its set and period, and Game::improvements
gives each link's improvements over a span of years, the rule checked a period at a time on the
link's weekday ESALs. Its test holds that every street is first resurfaced within a year before
or two after its design period, at least twice in three design periods, and never
reconstructed. The crate's 37 tests pass.

At a344c14 PavementDefaults::improvements gives one street's improvements over a span of years
from its ESALs a day, on the pavement designed for them, and Game::improvements maps it over
the links' weekday ESALs. The crate's 37 tests pass.

At f609ea7 PavementDefaults carries the base class and the arterial class, rule and share.
PavementDefaults::arterials classes the share of links with the most weekday ESALs, rounded
to a whole link, ties to the lower id, and ::improvements takes whether a street is an
arterial. Its test now holds that an arterial is first resurfaced within five years before its
design period and a collector as before, and a new test that the busiest are classed
arterials. The crate's 38 tests pass.

At 6c749e3 WaterDefaults reads the Shamir and Howard set's id, the starting rate, the range
for a and the mains' age at founding, and Game::mains lays "one under each block of street, in
the order of their lower link's id", each Main pairing the block's two links, a kilometre for
each kilometre of block, its a drawn uniformly over the range from a fixed seed, WATER_SEED.
Main::breaks gives the breaks expected between two of the city's years and ::rate_in the
breaks a year in one. A new test holds that every link lies under exactly one main, that each
a lies in the range and not all are equal, and that the same city lays the same mains. The
crate's 39 tests pass.

At f039593 PowerDefaults reads the game's transformers through binding::game_transformers, and
Game::transformers places one serving each block, both its links, in the order the water mains
lie, each at the steady load and drawing its own R uniformly over the pack's range from a fixed
seed, POWER_SEED. Transformer::hot_spot, ::aging_factor, ::life_years and ::life_used give its
hottest-spot temperature, F_AA, the years to one normal life and the share used by a year. The
blocks are found once, by Game::blocks, for both mains and transformers. A new test holds that
the transformers pair the same links as the mains, that each R lies in the range and not all
are equal, that the same city places the same transformers, and that below rated load each runs
under the reference and outlives its normal life. The crate's 40 tests pass.

At 8640f3d game times the city's signals by Webster's rule, outside the loop. SignalDefaults::load
reads the set by binding. critical_approaches routes an hour's trips under the level's plan,
sums each approach's flow by the phase its lanes move in, divides by those lanes' saturation
flow on the meso curve, and takes each phase's largest ratio over every junction, both arrows
the larger left ratio. lost_per_phase gives a phase's lost time from the meso clock, its green,
amber and all-red less the share of the cycle an east–west through movement is open.
webster_plan gives a cycle from four phases' lost time and a green for each from the split,
less amber and all-red, refusing a plan any of whose greens is not positive; it keeps the
level's amber, all-red and permissive left. webster_design_plan plans the hour whose ratios sum
highest. A new test holds that the plan's cycle is the rule's, that each phase's effective green
over its flow ratio is the same, that both arrows are equal and amber and all-red the level's,
and that Y of 1 is refused. The crate's 41 tests pass. Nothing in the loop runs the plan.

At 1d29459 game reckons what a walker would wait to cross each block between its junctions, outside
the loop. PedestrianGapDefaults::load reads the start-up time by binding and the clearance
speed from the walk signals' defaults. midblock_waits routes an hour's trips under the level's
plan, sums the flow on each block's two links, and gives each block a MidblockWait: its links,
the crossing's length, the street's width from kerb to kerb, the two-way flow, the critical gap
and the wait. Game::blocks now calls a free function blocks over a lane graph, which
midblock_waits shares. A new test holds that every link lies in exactly one block, that each
crossing is the street's width at the HCM's critical gap for the clearance speed, and that a
busier block waits no less. The crate's 42 tests pass, and the workspace's. Nothing in the loop
crosses away from the junctions.

At 977a300 game loads walkers under the time-to-collision power law, outside the loop.
TtcDefaults::load reads the law's set, the driving set, a sim-core Ttc and the preferred speeds
by binding. A new test holds the sets data-analysis and 2000-body-force, k 1.5, τ0 3 s, R 0.1 m,
ξ 0.5 s, preferred speeds 1.3 ± 0.3 m/s and a cap of the mean speed over ξ. The crate's 43 tests
pass, and the workspace's. Nothing in the loop walks under the law; the game's walkers keep the
social force model.

At cece9b5 game loads NCHRP 684's internal capture estimator, outside the loop.
CaptureDefaults::load wraps binding's InternalCapture, and ::pm_trips gives a development's PM
peak-hour vehicle trips entering and exiting by use from each use's size, refusing a use with no
picked rate. A new test holds the set nchrp-684-2011, the PM office-to-retail exit share 0.2 and
office-from-residential entry share 0.57, the PM shares into office capped to sum to one, no AM
cinema, a screen of three uses, the office-to-retail factor 0.76 at 1000 ft, the picks 710, 820
and 221 entering 17%, 50% and 61%, 600 flats making 234 trip ends 61% entering, and a hotel
refused. The crate's 44 tests pass, and the workspace's. Nothing in the loop captures trips.

At c4fcc11c game loads Ciccone and Hall's density production function, outside the loop.
DensityDefaults::load wraps binding's Agglomeration, read from packs/urban-land-markets.json. A
new test holds the set nonlinear-iv-1988-1989, γ 1.036, θ 1.052 with sd 0.01, and the elasticity
summed by equal to γ. The crate's 45 tests pass, and the workspace's. Nothing in the loop has
employment to sum the relation over.

At 95a501bc the starter city's demand gains blocks, read from [[demand.block]]: a column and
row counted from 1 between the junctions, a land use by ITE code and one size, as a site has.
Sites and blocks share the Land trait, a land use and a size. The city's trips run between its
ends, the gates and then the blocks in row and column order, each End holding the links its
trips enter and leave by; a block's are the four kerbs of the streets around it, and its trips
are spread equally over them. end_rates gives each end's hourly rate, gate_rates its gates'
share of that, and city_trips and heavy_trips run over the ends, a block sending no trips to
its own kerbs. Meso sinks each block's kerbs, and the routing's Turns now carry the
assignment's sink shares with its turns, set on meso and on the lens together. New tests hold
a block between four junctions with one size and a rated land use, and the north-west block's
08:00 rate as half its uses' daily trip ends from its four kerbs; the tier test's bound on
meso's metres driven against micro's is widened to 0.98, as meso now drives 1.4% fewer. The
crate's 47 tests pass, and the workspace's.

At 20cc0ca7 ArswDefaults loads the quantitative city through binding's
game_quantitative_city, reading urban-land-markets' pack and gameplay-defaults.toml; nothing in
the loop runs it. DensityDefaults' doc now says the starter city's offices have floor space and
no count of workers, where it said the one workplace lay beyond the gates. A new test holds the
model reading ε 7.7143, λ 0.0657 and η 0.1444, ν, δ and ρ per second, and α 0.8, β 0.75 and
µ 0.75. The new arsw-probe example sets the model on the starter city's blocks and on a row.
The crate's 48 tests pass, and the workspace's.

At 64a23f70 the starter city is the level's bigger grid, four junctions a side with nine blocks
between them, and the tests pinned to the layout follow it: the lens's middle block, the gates'
rates over 16 sites, the nine blocks' kerbs and the swaps of a street, a column and a row.

At ec1c8c82 block_values sets the quantitative city on the starter city's blocks: each block's
residential floor its dwellings and its commercial floor its offices' floor area and its shopping
centre's leasable area, land and fundamentals one, times the walk along the streets from block to
block at the speed given. It returns each block's shares of residents and workers and its floor,
commercial and land prices, each against the mean over the blocks that have one. ArswDefaults'
doc says the viewer reads block_values and nothing in the loop runs the model. A new test holds
the shares summing to one, the middle block's land the dearest and the mixed block (2, 3) priced
for both uses. The crate's tests pass.

At 13481686 ProFormaDefaults loads the pro forma through binding::game_pro_forma, and
BlockValue::residuals gives what a unit of new floor for living and for work would leave for a
block's land at its prices, none where it has no such floor. Its doc says nothing in the loop
builds on it. A new test holds the defaults read, a residual exactly where a block has a price,
and each positive just where its price is over break-even. The crate's 50 tests pass.

At 957d95fc DevelopmentDefaults reads the quantitative city, the walkers' mean speed, the pro
forma and the development step, and develop gives a city's demand after one round, with each
block's homes or commercial floor grown where its residual is above zero, and the blocks that
grew. Game::set_demand checks a new demand, works out the hours' trips again and routes the
current hour's at once without restarting traffic. Two new tests hold one round growing only the
mixed block's homes, from 120 to 132, development ending within twenty rounds with no residual
above zero, and a doubled demand sending more in and refused where a land use is unknown. The
crate's 52 tests pass.

At 469de33c ArswDefaults and ProFormaDefaults read from urban-land-markets' pack, and their
docs say a round of development prices and builds on them. The pro forma test adds that fees of
25% are refused as outside the band. Prices, residuals and development are as before, and the
crate's 52 tests pass.

At 497a426d a test, the_red_wait_is_the_hcm_delay_at_no_flow_and_refused_if_the_pack_s_differs,
holds that the assignment binds on traffic-design's pack and is refused when the arrival-type-3
set's f_PA is set to 0.93. The crate's 53 tests pass.

At e63e0128 MicroDefaults gains give_way_at_b_safe, which Game::with_seed sets on the lens's
micro, and Game gains a setter for trials; a test holds it on by the gameplay default.

At ecdce135 MacroDefaults gains control_delay, read with binding::game_control_delay, which
meso_city sets on the meso network the assignment reads. The test renamed
lines_are_charged_the_hcm_control_delay_and_refused_if_the_pack_s_differs holds the set
arrival-type-3 with k 0.5, I 1 and T 900 s, and the refusal at f_PA 0.93. The crate's 54 tests
pass, the_starter_city_fills_and_drains among them.

At f1004db5 MacroDefaults gains pedestrian_turns and walkers, a CrossingWalkers of the
pedestrian arrivals, the walk interval and the clearance speed, and meso_city sets each link's
crosswalk from crosswalks: its walkers by the route rule with every crossing open, its walk
starting with its phase's green and walked for the walk interval and its length over the
clearance speed. A test holds that at 08:00 through movements keep their capacity, right turns
keep between 0.75 and 0.95 of it and lefts that give way between 0.85 and 1. The heavy-vehicle
test runs 600 s, not 300, since the first heavy vehicle on micro now sets out later.

At 7f376cec BlockTimes says how far apart the quantitative city takes the blocks: the walk and
the drive between two weighted by NCHRP 758's baseline shares, refusing a baseline that gives
transit a share, or the walk alone, and a block from itself the own-block time. The drive is
the cheapest route from any of a block's kerbs to any of the other's at the arc costs of the
busiest hour's user equilibrium. block_values takes the times, and DevelopmentDefaults holds a
BlockTimes in place of the walking speed and is no longer Copy, so a round of development routes
the city it prices. A test holds every trip driving, the walk alone as before for a trial, the
farthest blocks' drive dearer than neighbours', and another value refused. The crate's 56 tests
pass.

At 7a26d0ec a level may set a permit, the most dwellings and the most floor and leasable area
together that development may leave on any one block, as a trial the starter city does not
set; the doc calls it level content standing in for land-use regulation, whose limits no corpus
gives a value for. A round grows a block's floor of a kind only as far as the permit lets it,
by a smaller share rounded down where the step would pass it, never takes floor away, and
counts a block as grown only where its floor rose. A test holds the mixed block's flats growing
120, 132, 146 and then 150 under a permit of 150 dwellings and stopping there while new floor
still pays, and a negative permit refused. The crate's 57 tests pass.

At acb956cb block_commutes gives the quantitative city's commutes between the city's blocks,
the share of its workers living on one and working on another, and HeatDefaults reads WHO
HEAT's walking benefit and the gameplay default heat-commutes-a-week. Its commute_walking gives
the share of the week a block's workers walk to work, the mean over where they work of the
share of commutes walked times the walk, times the commutes a week; a block nobody lives on
walks none. A test holds that in play, where NCHRP 758's baseline gives walking and biking 0,
every block walks none and HEAT's risk reduction is 0, and that ten walks of 16.8 min a week,
HEAT's reference volume of 168 min, take 0.11 off the risk on every block where anyone lives.
Nothing in play reads it but the commute health probe. The crate's 58 tests pass.

At 5b7b56d6 Game::block_pm25 gives the non-exhaust PM2.5 emitted beside each block, what
link_pm25 gives its four kerbs, the links with the block on their right, so a street's emission
is split between the blocks either side by the way its traffic runs and the outer side of an
edge street is beside no block. A test holds each block's figure its kerbs' sum and above 0
after five minutes, no link beside two blocks, and the blocks together below the city's. It is
emission beside a block, not a concentration. The crate's 59 tests pass.

At c07c5632 EnvironmentDefaults gains the rolling noise, and Game gains link_noise, each link's
A-weighted rolling sound power a metre so far, every vehicle at the micro set's v0, its passes
the metres driven on it over its length, and its vehicles a metre its passes a second over v0;
and block_noise, a block's four kerbs' sound powers times their lengths added as energy. A
test holds each link's level to its passes, 3 dB more for twice them, and each block's between
its loudest kerb's and 10 lg 4 dB above it. It is emission beside a block, not a level in it.
The crate's 60 tests pass.

At 1526ce63 the crate adds StreetCostDefaults, the HERS-ST resurfacing and reconstruction costs
a lane-metre for the cost classes of the collectors' and the arterials' functional classes,
with their price year and the urban area size they are read at, refusing two price years;
Game::lane_metres, each link's lanes times its length; and Game::improvement_costs, each link's
improvements with its class's price a lane-metre times its lane-metres, in the costs' own
year's dollars. A test holds each improvement to the improvements Game::improvements gives and
its cost to 205 thousand 2002 dollars a lane-mile times the link's lane-metres. The crate's 61
tests pass.

At 49916516 the crate adds MainRenewalDefaults, the replacement level, the cost a metre of main
with its node and key, and its price year; Main::replacements and Main::breaks_replaced; and
Game::main_replacement_costs, each main's replacements priced at its length. A test holds each
main's first replacement to the year its rate reaches 1 a kilometre a year, its cost to 350 2023
dollars a foot times its length, and its breaks over 100 years renewed to fewer than unrenewed.
The crate's 62 tests pass.

At ff25eb0e HeatDefaults carries HEAT's cycling benefit beside its walking one, and
commute_walking becomes commute_activity, the share of the week a block's workers spend on a
mode to work from that mode's share and trip time. The HEAT test holds that nobody walks or
cycles in play and that ten rides of 10 min a week, HEAT's cycling reference volume, take 0.10
off the risk. The crate's 62 tests pass.

At 0587bc6f WaterChargeDefaults loads the water charge through binding::game_water_charge, with
the rates' year, and account_year gives one account's bill a year; Game::water_charges bills
every dwelling of the city's blocks at it, and floor for work not at all. A test holds the
charge to 2025's 13.75 dollar service charge and one account a dwelling, the bill at 10.09 CCF
to 13.75 plus 6 CCF at 2.28 and the rest at 3.19, and the city's charges to its dwellings times
twelve such bills. The crate's 63 tests pass.

At 2d12652a PropertyTaxDefaults loads the property tax through binding::game_property_tax, with
the value's year, and dwelling_year gives one dwelling's tax a year; Game::property_tax levies it
on every dwelling of the city's blocks, and on floor for work not at all. A test holds the rate
to 0.006725 a dollar, the value to 233538 2024 dollars, a dwelling's tax to 1570.543 and the
city's to its dwellings times that. The crate's 64 tests pass.

At 19b6537f BudgetDefaults loads the street improvements and costs, the mains and their renewal,
the water charge and the property tax together, and Game::budget gives a line for each, with its
side, spends or takes, its price year, its dollars a year and its nodes: the streets' and the
mains' costs averaged over a span of years, the charges and the tax a year. by_price_year totals
what is spent and taken in within each price year and never across them. A test holds the lines'
years to 2002, 2023, 2025 and 2024, the charges, the tax and the mains to their own methods, and
two lines moved into one year to sum within it. The crate's 65 tests pass.

At 8ebc9e8c EnvironmentDefaults also carries the asphalt albedo with its set's id, and
Game::street_albedo gives each link's lane surface, its lanes times its length times the level's
lane width, with its albedo aged from its last resurfacing or reconstruction by a given year, or
from new, from improvements computed once over a horizon. mean_albedo weights a set of surfaces'
albedos by area. A test holds the set to epa-2012 at 0.05, 0.20 and 7 years, the surface to the
lane metres times 3.6 m, every street at 0.05 when new and at 0.20 just before the first
resurfacing, and some back at 0.05 in its year. The crate's 66 tests pass.

At bc153b57 the game splits its trips by mode in play. ModeSplitDefaults holds Model 26W, NCHRP
758's baseline and the gameplay defaults' traveller, and Game::load sets it. Each hour's light
vehicles become person trips, split, and the vehicles they would drive, each trip's car time
its quickest route on empty streets plus its sites' distance beyond a gate, weighted by what
each sends, at meso's free speed; heavy vehicles are not split. Game::trips_in gives an hour's
trips in play beside ITE's. Game::set_cordon charges each vehicle whose trip starts outside a
set of blocks and ends inside, in 1990 dollars, refusing an unknown block, a negative charge,
or a game with no split. A test holds the split between a half and all of ITE's vehicles, the
routes in effect at load to the split trips, fewer vehicles into a block at a charge of 4, and
a game made without the split running ITE's trips; the lens test now runs 400 s. The crate's
67 tests pass.

At 2d663293 Game::split_at splits an hour's trips by mode as the game does, cordon and heavy
vehicles included, with each car time on its cheapest route at given flows on meso's arcs
rather than on empty streets, refused if the trips are not split; the loop still splits on
empty streets. The split test now also holds that with no flows it gives the trips in play, and
that at the assignment's flows it drives no more. The crate's 67 tests pass.

At cd4536ac Game::crossing_in gives the vehicles a second, in an hour, whose trips start outside
the cordon and end inside, 0 with no split; Game::cordon_takings charges each one over the 24
hours on the days a year CordonDefaults loads, with its price year from the pack. The budget
gains a fifth line, the cordon charge taken in, in 1990 dollars, with Model 26W's node, and 0 as
the game loads with no charge. A test holds the line's year and its 0, that the totals sort 1990
first, that the takings are the charge times the crossings times 250, and that an unsplit game
takes nothing. The crate's 67 tests pass.

At 59544b4d each split hour records an ActiveTravel, the person trips its light vehicles carry at
NCHRP 758's baseline and the person-seconds a second they walk and cycle, each trip walked or
cycled taking its whole length, beyond the gates as well, at the traveller's walking or cycling
speed; Game::active_travel gives an hour's, none if the trips are not split. The split test now
also holds that a charge of 4 walks more with the same person trips, and that an unsplit game
walks none. The crate's 67 tests pass.

At b8c9e1f3 ActiveTravel is renamed Travel and Game::active_travel Game::travel, and each split
hour's Travel also records driving, the vehicle-metres a second its vehicles drive, heavy
vehicles' among them, each trip its whole length, beyond the gates as well. The split test now
also holds that a charge of 4 drives less. The crate's 67 tests pass.

At 6ff5294b Game::trip_ends gives each link's weekday trip ends a day, the vehicle trips ITE's
rates start and end there over 24 hours before any split by mode, a gate's links none. The game
keeps each link's as the city is founded, and Game::transformers rates each transformer to carry
PowerDefaults::load for its two links' founding trip ends and loads it by theirs now, so a unit
serving none carries nothing. Its transformer test now holds that, as founded, a unit serving trip
ends carries the default load and one serving none carries nothing. The crate's 67 tests pass.
At 918831c9 Game::vehicles_a_day gives each link's weekday cars and heavy vehicles, each hour's
trips assigned to equilibrium and its heavy trips put on their cheapest routes, and esals_a_day
weighs them by the ESALs a pass. The game keeps each link's when the demand is first set, and
Game::design_esals gives those founding ESALs, or the ESALs now if the demand has never been set.
Game::pavements designs for the design ESALs, and Game::improvements and improvement_costs design
each street's pavement for them and class arterials by them, while the street wears by its
ESALs now; PavementDefaults::improvements takes the design ESALs apart from the load. Its test
a_street_is_designed_for_the_city_as_founded_and_wears_by_its_traffic_now holds that a city
never developed is designed for what it carries, that after a round of development the design
ESALs stay the founding ones, some links carrying more and some less, and that a street carrying
more is first resurfaced no later than as founded and one carrying less no sooner. The crate's 68
tests pass.
At 0e42e235 the game follows its heavy trips on the assignment's own routes. game::route_with
routes an hour's trips with its heavy trips marked, and heavy_shares gives each link's heavy share
as the marked flow through it over all the flow through it, at most 1, in place of putting each
heavy trip whole on its cheapest route at the equilibrium's costs. Every assignment the game runs
for the hour in effect marks that hour's heavy trips and warm starts carry the marked flows;
set_fleet routes the hour again at once, as the routes then in effect followed none; and
vehicles_a_day reads its heavy vehicles from the marked flows. The crate's 68 tests pass.
At 552e390b the game can open the quantitative city. game::founding gives a city's expected
utility and its mean prices of floor for living and for work and of land, on the solver's one
worker; game::open_block_values prices a city's blocks with workers moving freely to and from the
wider economy at a founded city's utility, the city drawing as many as Arsw::open gives and its
prices those on one worker times the workers to the λ + α, each against the founded city's mean,
and returns the workers beside them. DevelopmentDefaults gains founded, none as loaded, so
development holds the city's workers as before; DevelopmentDefaults::open founds it on a city,
and DevelopmentDefaults::priced gives the values and the workers, one where the city holds them.
Its test the_open_city_prices_its_founding_as_the_closed_one_and_draws_workers_to_new_floor holds
that the starter city opened on itself prices every block as held and draws one worker, and that
after a round of development it draws more and the mixed block's price of a dwelling's floor
falls. The crate's 69 tests pass.
At aefe17e3 a round of development grows the city's workers from outside. The level's demand
gains workers, the city's workers against those it was founded with, one unless set, and the
parse refuses one that is not positive and finite. DevelopmentDefaults gains growth, read from
the gameplay default regional-growth by binding::game_regional_growth, and founded becomes the
city as founded, the starter city as loaded, with open saying whether workers move freely to and
from the wider economy, false as loaded. game::held_block_values prices a city's blocks against a
founded city's means, every price on one worker times the city's workers to the λ + α. Where the
city is not open, DevelopmentDefaults::develop first grows demand.workers by growth, then builds
where new floor pays at the prices the city has with them, and returns the grown workers among
the demand, a round where nothing grows still growing them. Its test
workers_grown_from_outside_raise_every_price_and_bring_back_the_rounds_new_floor_paid_nowhere
holds that the growth is 0.02, that the starter city as founded is priced as block_values prices
it, that 1.21 times its workers leave every share and raise every price by 1.21 to the λ + α,
that twelve rounds grow the workers by 1.02 a round, with a round where nothing grew followed by
one growing a block other than the mixed one, and that the parse refuses 0 workers. The crate's
70 tests pass.

Re-read at 53bf0d0c. Founding gains dwelling_price, the founded city's price of a dwelling's
floor over its residential floor, against the mean over blocks. Game::property_tax takes the
blocks' values and the founding, and taxes each dwelling the year's tax on the net taxable value
times its block's price of a dwelling's floor over that founded price, so the founded city pays
what it did. BudgetDefaults carries the development defaults and Game::budget prices the blocks
with them to levy it, returning an error when they cannot be priced. Its test
a_dwelling_s_taxable_value_moves_with_its_price holds that the mixed block's price is above the
founded price and above block (1, 1)'s, that 1.21 times the workers raise the tax by 1.21 to the
λ + α, and that a round of development raises the tax by more than the dwellings. The crate's
71 tests pass.

At 64f8f25d Grid::facade_distances puts a building 6.6 m from the middle of its own way's
through lanes and 17.4 m from the other way's, across the sidewalk and the street's lanes.
NoiseExposureDefaults carries the rolling noise set, the Lden periods and the heart disease
effect, and Game::block_lden takes each kerb's hourly flows from the game's 24 hourly
assignments, every vehicle a light one at the micro set's v0, sums each way's line level at the
façade, weights the day into an Lden, and gives a block the level of its loudest side. Its test
a_facade_hears_both_ways_of_its_street_and_a_block_hears_its_loudest_side holds the two
distances, that every block of the nine hears all four sides, that a block's level is its
loudest side's, and that a façade hears more than its own way alone. The crate's 72 tests pass.

At d00a9875 Game::load_under signs the streets with a limit in km/h if one is given: the micro
and meso sets are built under it, and the heavy vehicles' set is derived from the cars' with no
limit and the limit then applied to it. Its test
a_limit_slows_the_cars_and_every_curve_built_from_them_and_quietens_the_facades holds that under
50 km/h the cars' v0 loses 0.4 of its excess, that the network's free speed is the new v0, that
the heavy vehicles' v0, below 50 km/h, is unchanged, that every block's Lden falls, and that a
limit of −5 km/h is refused. At bfd97023 Game::heavy gives the heavy vehicles' IDM set. The
crate's 73 tests pass.

At a741ee32 Game::set_speed_limit signs a running game's streets with a limit, or lifts it,
without restarting the clock: meso takes the curve built under the limit, the vehicles on the
road take the new IDM sets, and the game splits and assigns its trips again. The heavy vehicles
keep their set with no limit, so a new fleet or demand is signed with the limit in force. Its
test a_limit_signed_as_the_game_runs_drives_as_one_loaded_with_it_and_lifts_again holds that
under 40 km/h the game drives by the same sets and curve as Game::load_under's, that every
block's Lden matches it within 1e-6 after two minutes, and that lifting the limit restores the
sets and the levels with none. The crate's 74 tests pass.

At fd25a70b Game::set_street_limit signs a set of links with a limit in place of the city's, or
gives them back to it, as the game runs. The vehicles keep their sets with no limit and each
link carries its street's limit or else the city's, so a share is not taken twice; meso loads a
signed street by the curve of the cars' free set under its limit, and the charges meso makes
for starting and slowing stay the city's. Game::block_lden hears each link at the cars' v0 under
the limit it is signed with. Game::streets_beside_homes gives every link along a kerb of a block
with dwellings, both ways. Its test streets_signed_beside_homes_slow_alone_quieten_the_homes_and_lift_again
holds that only the signed links slow, in micro and in meso, that the dwellings hear less, that
a curve faster than the cells is refused with nothing changed, and that giving the links back
restores the sets, the curve and the levels. The crate's 75 tests pass.

At fb726313 Game::vehicles_a_day_marked gives the vehicles a weekday of the trips a predicate
picks crossing each link: each hour's trips are routed as Game::vehicles_by_hour routes them,
with the picked trips followed along their routes as the assignment marks trips. The links'
flows are the equilibrium's, and how they divide among trips is one division of many the
equilibrium allows. Its test marked_trips_divide_each_link_s_vehicles_between_a_class_and_the_rest
holds that marking every trip gives each link's vehicles a day, marking none gives nothing, and
the trips from the gates and the rest add up to each link's vehicles within 0.1%. The crate's 76
tests pass.

At adfdabf7 Game::set_closed closes the city's links to vehicles or opens them again, as a
modal filter does. The city's ends drop closed links, so a block's trips start and end an equal
share on each kerb left open. The trips, and the heavy trips in step with them, are spread
again between the same ends; as each end's trips are spread by its rate alone, that is what
founding them on the open kerbs gives. The trips are split again and assigned at once. A gate's
link, a block's every kerb, a link the city lacks, and a closure that strands a trip are
refused with nothing changed. Its test
a_closed_street_carries_no_route_and_its_blocks_trips_leave_by_their_other_kerbs holds that a
closed street carries no vehicles a day, that no trip starts or ends on it and each hour's
trips keep their rate, that nothing drives onto it on micro or meso over ten minutes from the
start, and that opening it again restores the founded trips and each link's vehicles a day
within 0.1%. The crate's 77 tests pass.

At d5a28c04 city.rs lays the city on a lattice: the grid's streets and a line through the band
each side of it, halfway to the city's edge, at 100, 200, 320, 440, 560 and 660 m each way.
StarterCity::buildable gives "the segments of the lattice a street may be built along now: none
on a street laid, built or being built, and, as yet, none across a block", the 20 segments of
the band round the grid. A built street that would end at a point where it meets nothing is
refused, as is a demolition that would leave one so. Where a built street meets another the
plan lays a junction, cutting the street it meets there, and a founded link keeps its id. A
built junction is controlled by signals within the grid and by giving way in the band, unless
the player chooses; where streets give way, "the street that was there first keeps its way, the
streets of the junction's other axis give way, and a turn across oncoming traffic gives way to
it", by rank, every lane that gives way by the city's left-turn gap. Works take one through lane
each way from each link of a street they meet. StarterCity::lane_metres gives the lane-metres
of through lane segments lay, both ways. Its tests
streets_can_be_built_round_the_grid_and_nowhere_on_a_street,
a_street_is_demolished_only_where_none_left_would_end_at_nothing,
a_ring_keeps_the_founded_links_and_gates_and_gives_way_to_them, which holds that the ring makes
152 links and 52 junctions, keeps the gates and the founded links' headings, adds no line, and
that each ring lane that gives way gives way to a founded one,
a_built_junction_the_player_signals_has_lines_on_every_approach and
works_take_a_through_lane_each_way_from_the_street_they_meet hold these.

At b4ededbb Game::build starts building streets along segments of the lattice: while the
works last, StreetBuildingDefaults' construction time, read from street-construction-days, the
streets they meet keep one through lane fewer each way, "and then the streets open as the clock
reaches the time". The city is laid again each time, "the clock and the rest of the game's state
carried on and its trips assigned again at once, with the vehicles and walkers on its streets
taken off". A part of a founded link cut where a built street meets it "is signed and loaded as
the link was; a built street is signed with the city's limit, and is designed for what it carries
as it opens". Game::demolish takes built streets down and Game::set_control chooses a built
junction's control. Game::build_cost gives the lane-metres of through lane the segments lay at
"the price a lane-metre of the improvement `b` stands in by, on a street not classed an
arterial", the improvement read from street-build-cost-stand-in. Its test
a_ring_takes_lanes_while_it_is_built_then_opens_on_the_clock_and_carries_traffic builds the ring
with 60 s of works and holds that the clock runs on, the founded links lose 32 lanes during the
works, a second build is refused, the ring opens with 152 links and carries over 1000 vehicles a
day, the cost is the lane-metres at the reconstruction price, and that demolishing it restores
each link's vehicles a day within 0.1%. The crate's 83 tests pass.

At 16bcc79f laying the city again is split in two. Game::laid is the half of lay "that reads
nothing of the clock, and so can run on a thread of its own: the new game, its lens not yet
started, with its trips assigned at once for `basis`'s hour"; Game::adopt is the half "that
reads the clock, on the frame", which starts the new lens at the old one's step and carries the
clock, view, works and metres driven so far. Streets whose works are done open by it, LAY_LEAD
"before the first are due, the city with them open is laid on a thread of its own, and is taken
on as the clock reaches their time, or laid then on the frame if the game was changed
meanwhile". LAY_LEAD is 600 game seconds, "an engine setting, like [`ASSIGNMENT_LEAD`]".
Game::laying gives "The city with `built` open as well, laid on a thread of its own as"
Game::build would lay it, "for a forecast". Game::set_laying_off_frame has build,
demolish and set_control lay the city on a thread "as a player's changes are laid, so that none
holds up the frame"; while one is being laid another is refused. "Off by default, so that a run
repeats." Its tests
streets_open_on_their_time_laid_off_the_frame_or_again_if_the_game_changed_meanwhile,
a_change_laid_off_the_frame_is_taken_on_once_laid_or_laid_again_if_the_game_changed and
a_laying_forecasts_the_city_with_streets_open_and_refuses_what_the_city_refuses hold that works
open on their time with or without a change in the lead, the change carried on; that a change
laid off the frame is taken on with its works timed from then, a street limit set meanwhile
kept; and that a laying of the city as it is carries the game's vehicles a day within 0.1%. The
crate's 86 tests pass.

At 5cc59f9e a street may be built across a block. The lattice is now "across, the middle of the
band at the west edge, each column's street with the middle of each block between two of them,
and the middle of the band at the east edge; up, the same for the south edge, the rows and the
north edge. So a line at an odd place is a founded street's, and one at an even place, but for
the first and last, runs through blocks." StarterCity::ring gives "The segments of the lattice
along the middle of the band round the grid, which built together make a ring round it", now 32
segments. StarterCity::open "Opens `segments`, being built or not: each is built on, and a block
a street now runs across is cut in two, the street taking its strip of every use on the block, a
share of it" StarterCity::strip, "and the rest of each use split evenly between its halves".
The strip is "The share of a block's floor a street built across it takes: its width over the
block's width between the kerbs of the streets round it." StarterCity::take_down makes "a block
no street runs across any longer" whole again, "each use the sum of its halves', the strip the
street took not rebuilt." StarterCity::cut gives "How the block at `column` and `row` is cut by a
street built across it: none, or the halves it is cut into, the first west or south of the
street", as a Part on each Block; StarterCity::kerbs_of gives the kerbs of "`part` of the block",
and StarterCity::kerbs both halves', "the half west or south of it first". Each half is a trip
end of its own. Building is refused for "as yet, a block cut both ways". When the city's ends
change, Game::laid works the trips out again: "A street that cuts a block or a kerb moves where
the block's trips start and end." Its tests
a_street_across_a_block_cuts_it_in_two_and_takes_its_strip and
a_street_across_a_block_opens_its_halves_trips_onto_it_and_demolished_makes_it_whole hold that
a cut through the south-west block adds 6 links and 2 junctions and one trip end, gives each
half 4 kerbs and the block south of the second row's street 5, refuses a block cut both ways,
leaves the block standing until the street opens, carries trips on the new street's two links,
gives the block's level over 8 sides, and that demolishing the street makes the block whole
again without its strip. The crate's 88 tests pass.

At fbd8d577 a block may be cut both ways. StarterCity::cut gives "How the block at `column` and
`row` is cut by the streets built across it: none, the halves one street cuts it into, the
first west or south of the street, or the quarters two cut it into, from the south-west a row
at a time." Part gains the four quarters, and Part::span gives "Where the part lies on its
block, as shares of the block's side from its south-west corner". StarterCity::open cuts a block
"into halves by one street and quarters by two, each street taking its strip of every use on the
block, a share of what is left of it", and StarterCity::take_down leaves "a block fewer streets
run across" cut "into fewer parts, or whole again, each use the sum of its parts' split evenly
between those it now has, the strip a street took not rebuilt." Building is now refused for "one
that would cross a block only part way", and demolishing for "one left crossing a block only part
way", in place of a block cut both ways. DevelopmentDefaults::develop is unchanged: it prices the
block as one and grows each use on it, on every part, by the same step. Its tests
a_second_street_across_a_block_cuts_it_in_quarters_and_taken_down_leaves_halves and
development_grows_each_quarter_of_a_block_cut_both_ways_alike hold that a cross through the
south-west block leaves each quarter a fourth of the square of one street's share, adds three
trip ends, gives each quarter 4 kerbs, cuts the same opened at once or one street at a time,
refuses a street left part way, and taken down one way leaves halves; and that a round of
development on the mixed block cut both ways grows each quarter's dwellings by the step. The
crate's 90 tests pass.

At 98f6bd36 the game keeps a ledger. Ledger is "The city's running accounts, one for each price
year, each opened at nothing. Each line of the budget books its year's dollars to its price
year's account over the game time a budget year stands for, as the game's time passes, and
building streets is charged to their costs' price year as its works start. No account is summed
with another, as the engine holds no price index. Demolishing a street, or stopping its works,
gives nothing back." LedgerDefaults reads "the budget years a game day stands for (gameplay
default `ledger-years-per-game-day`)". Ledger::charge_building charges the lane-metres a build
lays at the price a lane-metre of StreetBuildingDefaults' stand-in costs, the same price
Game::build_cost reads, to the street costs' price year. Game::open_ledger opens one, and "from
now it books the budget as the game's time passes" and is charged for the streets Game::build
starts; Game::frame books the game time each frame advances, and the
charge is made where the works start, on the frame or once laid off it, so a refused build is
charged nothing. Game::set_ledger_lines has it book new lines "as the city they are the budget
of changes", and the ledger is carried when the city is laid again. Its test
the_ledger_books_each_line_as_time_passes_and_charges_a_build_once_as_its_works_start holds that
the default is 1, that the ledger opens accounts for 1990, 2002, 2023, 2024 and 2025, that a
minute of game time books each line a minute's share of a game day of its year, that a build
refused part way across a block charges nothing, and that a cross laid off the frame is charged
once, its build cost to the 2002 account, as its works start. The crate's 91 tests pass.

At c24a7290 DevelopmentDefaults carries "The levy on building floor for living, a share of its
construction cost, none as the game loads. Floor for work is not levied, as no bound pack gives
its value." DevelopmentDefaults::residuals gives a block's residuals "the floor for living
paying the levy as it pays the fees", and a round of development grows homes only where the
levied residual leaves something for land. LevyDefaults reads the value levy-dwelling-value
names, and DevelopmentDefaults::levy_a_dwelling gives the levy times what building a dwelling
of that value costs. Game::develop runs a round under a permit and sets the grown demand,
"entering what `d`'s levy takes on the dwellings it adds in the open ledger, if any, at `l`'s
value's price year", through Ledger::enter, which Ledger::charge_building now enters through
too. Its test a_levy_on_building_homes_slows_them_and_the_ledger_takes_it_on_the_dwellings_added
holds that the value is 305370 dollars of 2024, that no levy enters nothing, that a levy of 0.05
takes 0.05 of 305370 over 1.3 a dwelling, lowers what homes leave for land on every block with
homes and leaves work's alone, and enters a development levy in 2024 equal to the dwellings
added times that, and that a levy of 1 grows no homes and enters nothing. The crate's 92 tests
pass.

Game::noise_health, read at commit c3bfb813, takes each block's day–evening–night level at its
most exposed façade from Game::block_lden for all its dwellings, and gives the dwellings, the
level the average dwelling hears over those on blocks something passes, the loudest home's and
the loudest block's, the dwellings above the effect's threshold and the relative risk of
ischaemic heart disease over the dwellings by NoiseRisk::over, or none for a city with no
dwellings. The test the_dwellings_noise_risk_weights_each_block_s_loudest_side_by_its_dwellings
holds that it matches each block's risk weighted by its dwellings by hand. The crate's 93 tests
pass.

Game::active_health, read at commit a41c98ce, sums the day's person trips and the person-seconds
they walk and cycle from Game::travel, and gives the share of the week a worker walks and
cycles who makes each of the gameplay default's commutes a week at the day's mean per person
trip, with WHO HEAT's risk reduction for each, given apart, or none if the trips are not split
by mode. The test heat_takes_the_day_s_mean_walk_and_ride_per_person_trip_for_each_commute holds
that it matches those sums worked by hand and that the starter city as loaded walks and cycles
enough for both reductions to be above none. The crate's 94 tests pass.

PriceCarry, read at commit fa6ee81a, reads the price index series the gameplay default
ledger-price-index names from civic-infrastructure's pack, through binding::game_ledger_index,
which requires an annual average in unit index. It carries an amount of one year into the
series' last printed year by the ratio of the two values, and gives none for a year the series
does not print. The function carried sums the budget's spends and takes carried that way, and
Ledger::carried sums the ledger's accounts. The test
cpi_u_carries_every_price_year_into_2025_dollars_and_fills_in_no_year holds that the carrier is
BLS's CPI-U to 2025 with its eleven-month note, that 1990 and 2002 are carried by the ratios of
its printed values worked by hand, that a year it does not print, 1989, is carried to none and
leaves the budget uncarried, and that the ledger booked one budget year carries to the budget's
carried takes less its carried spends. The crate's 95 tests pass.

BorrowingDefaults, read at commit cb3d8769, reads the gameplay defaults ledger-borrowing-rate and
ledger-debt-limit-years with the CPI-U carrier PriceCarry. Ledger::borrow has a ledger borrow:
it then owes what its accounts carried into 2025 dollars fall short of nothing, Ledger::accrue
books interest on that by sim_core::debt::interest to the 2025 account as time passes,
Ledger::debt_limit is the limit's budget years of its lines' carried takings, and
Ledger::build_refusal refuses building a length of lane that would leave it owing more, which
Game::build reads before laying the city. A ledger that does not borrow owes nothing and refuses
nothing. The test
the_ledger_borrows_its_carried_shortfall_at_interest_and_refuses_a_build_past_its_limit holds
that the defaults are 0.04 and 3, that the ring built on an empty ledger leaves it owing the
ring's carried cost, that a tenth of a budget year books the interest the formula gives on what
is owed after the lines are booked, that with a limit of one budget year the ring is refused with
nothing charged and no works started, and that a ledger that does not borrow refuses nothing. The
crate's 96 tests pass.
At a4dbc418 split_trips walks each trip by its shortest way on foot between its origin and
destination links, sim-core's LaneGraph::on_foot, plus the distances beyond its ends, and drives and
cycles it by its cheapest route's length as before. The walk feeds the work mode choice's walk leg
and the minutes walked that Game::active_health counts. A link closed to vehicles is still walked,
since the graph keeps it; only meso marks it closed. A debug assertion holds that no walk is longer
than its drive. The crate's 96 tests pass.
At 6efc2cfc Game::set_near takes NearDefaults, ARSW's nu read from urban-land-markets' pack and
the BlockTimes defaults, works the times between the city's blocks out once as BlockTimes::times
gives them with the trips not near, keeps them and nu on the city as city::Near, and works the
trips out again as Game::set_demand does. city_trips then spreads each end's trips to the blocks by
sim-core's distribute_near and those to the gates as before; with no Near it is unchanged. The
times are kept until set_near is called again. Travel and ActiveHealth carry the person trips
walked. The test near_trips_keep_what_each_end_sends_and_its_gates_and_draw_its_blocks_closer holds
that every end sends what it did in the busiest hour, that no trip to a gate moves, that the mean
time of the block-to-block trips falls, and that set_near with none gives back the trips as they
were. The crate's 97 tests pass.
At fdfeaebe an end that sends nothing, a gate with no site beyond it, builds a meso source with
an infinite headway, as a rate of 0 gives, where its empty sum had made it -inf. At cafc1edd
Game::load_map loads any map under the repository's root as Game::load_under loads the starter
city, and DevelopmentDefaults::founded_on founds a round of development on another city, its
prices read against that city's means. The test
the_larger_city_keeps_most_of_its_trips_on_its_blocks_and_its_gates_with_no_site_send_none holds
that larger-city.toml has 49 blocks, that more than half of its busiest hour's trips run from a
block to a block, that 28 of its gates send nothing, and that its meso city builds. The test
development_founded_on_the_starter_city_is_development_as_loaded holds that founding on the starter
city gives the founding DevelopmentDefaults::load does, and founding on the larger city another.
The crate's 99 tests pass.
At 0f8d2fe0 each split hour's Travel also records block_driving, the vehicle-metres a second
driven by trips with an end on a block, and ActiveHealth's day sums it. The test
near_trips_keep_what_each_end_sends_and_its_gates_and_draw_its_blocks_closer holds that on the
starter city the blocks' trips drive more than none of the day's vehicle-metres and less than
all of them. The crate's 99 tests pass.
At 0d6cae4a Game::set_trial sets a Trial, one of ten switches on how the lens's vehicles
drive, from walker holds reckoned to keep clear by rest, and the game keeps those set and sets
them again on the lens it lays when a street is built or closed; before, the new lens took them
from MicroDefaults and a trial set was lost. Game::trial gives whether one is on, as last set or
by Trial::default_on, which is on for let in, fall in and give way at b_safe as MicroDefaults
reads them and off for the rest. The ten setters, Game::set_keep_clear among them, go through
set_trial. The test a_trial_set_holds_when_the_city_is_laid_again sets keep clear on and let in
off, closes a street and holds that the lens keeps both. The crate's 100 tests pass.
At 602c0d42 Game::walk_shown gives whether each of the walkers' crossings shows WALK at the
lens's time, by the rule the walkers' step reads, now the one function shows_walk: for the walk
time from the start of the crossing's phase's green. The test
each_crossing_shows_walk_for_its_walk_time_from_its_phase_s_green_once_a_cycle holds that each
crossing shows WALK for its walk time, within one micro step, once a cycle. The crate's 101
tests pass.
At abd55f06 the test the_lens_keeps_the_last_minute_s_missed_turns_for_a_front_end_to_show runs
the starter city for ten game minutes at speed 10 and holds that the misses the lens keeps lie
within the last 60 s, in order, number no more than micro has logged, and that some turn is
missed. The crate's 102 tests pass.
At 2a301a6e StarterCity::map writes the city's map as it stands, as TOML that
StarterCity::parse reads: its grid, signals and demand, the blocks' floor and the workers as
development has grown them. It refuses while a street is built, being built or closed, a
junction's control is chosen or a block is cut, since the map holds none of them. Game::load_text
loads a map from text, and Game::load_map reads its file and calls it. The test
a_city_saved_after_development_loads_again_with_its_floor_and_its_trips runs three rounds of
development on the starter city with the fleet, saves it, loads the map again and holds that the
blocks, the workers and every hour's trips are the same, and that a city with a street closed is
not saved. The crate's 103 tests pass.
At a8a70bbf a saved map holds more. StarterCity::map writes the segments built, in the order built,
each a [[built]] with its points a and b, the controls chosen, each a [[control]] with its point
at and its control, signals or give-way, and the part of a block a use stands on where a street
cuts it. StarterCity::parse reads them, and refuses streets that build_refusal would refuse on
the city with none built, a part the streets built do not leave, and a control at a founded
junction, off the lattice or chosen twice. A map is refused now only while a street is being
built or is closed. The test
a_city_saved_after_building_and_development_loads_again_with_its_streets_floor_and_trips builds
a street across the block at column 1, row 1 and the ring, chooses signals at [0, 1], runs three
rounds of development, saves the city and loads the map again. It holds that the streets built,
the controls, the links, the blocks with their parts, the workers and every hour's trips are
the same, that a city with a street closed is not saved, and that a map with half the street
across the block is refused for its loose end. The crate's 103 tests pass.
At 5ba0698f Game::map writes the city's map by StarterCity::map and, in a [game] table, the links
closed by id, the city's speed limit and each limit streets are signed with in its place with
their links, each by km/h rounded to a millionth. Game::load_text takes the [game] table out,
lays the city and then closes those links by Game::set_closed and signs those limits by
Game::set_street_limit, each limit's share as SpeedLimitDefaults gives it under the root the
map is loaded under, the city's limit used unless the caller gives one. A link the city does not
have is refused. StarterCity::map still refuses a city with a link closed. The test
a_game_saved_with_streets_closed_and_signed_loads_again_closed_and_signed_alike closes a link,
signs the city 40 km/h and the streets beside homes 30 km/h, saves the game and loads it again.
It holds that the link closed, the city's limit, every link's limit, the cars' set and every
hour's trips are the same, and that a map naming link 9999 is refused. The crate's 104 tests
pass.
At 43ae203b Game::map sets the saved map's starts_at to the time of day the game has reached, mod
24 hours, and writes the cordon charged, its charge and its blocks, as [game.cordon], when a
charge or a block is set. Game::load_text sets it again by Game::set_cordon once the city is
laid, and a charge set_cordon refuses is refused. The test
a_game_saved_with_a_cordon_charged_loads_again_charged_at_the_hour_it_reached charges the
office blocks 2.0, runs the starter city an hour and a half, saves it and loads it again. It
holds that the cordon is the same, that the time of day is the one reached to within a
microsecond, that the vehicles crossing in are the same every hour and some cross in at 8, and
that a charge of -1 is refused. The crate's 105 tests pass.

At 99068aec Game::map also writes a [game.ledger] table when a ledger is open, holding the game
time it has booked, each price year's balance, its one-off entries and the interest it has
paid. Game::load_text checks it, refusing a time, balance or amount not finite, a time or
interest below nothing, a price year given twice and an entry under a label the game does not
enter, and holds it until a ledger is opened. Game::open_ledger has the first ledger opened
after that carry on from it, its balances, entries and time booked taken in, and the interest
paid if it borrows. Its lines and how it borrows are not saved. The test
a_game_saved_with_its_ledger_open_carries_on_from_what_it_booked opens a borrowing ledger on
the starter city, builds the ring, runs an hour, saves and loads again. It holds that a map
opens no ledger, that the first ledger opened then has the same balances, entries, budget
years and interest paid, that a second opened carries on from nothing, and that an entry
labelled as a gift is refused. The crate's 106 tests pass.

At e9d58db7 Game::map no longer refuses a game with streets being built. It writes the city
without its works and puts each in a [[game.work]] table, its segment's ends and the game
seconds until it opens. Game::load_text refuses a time below nothing or not finite and ends
that are no segment of the lattice, then starts the works again, those opening together as one
build, before closing links and signing limits, so that link ids are the saved game's. No
ledger is open then, so nothing is charged for them again. Game::map is refused while a change
is being laid off the frame. The test
a_game_saved_while_streets_are_built_loads_again_with_them_opening_when_they_would builds two
segments of the ring to open in 600 s, runs 60 s, builds the rest to open in 1200 s and saves.
It holds that the map has a [[game.work]] table, that the loaded game has the same works with
the same time left to within a microsecond and the same links, that running it until the
works are done builds the whole ring, and that a time below nothing is refused. The crate's
107 tests pass.

At 389c6371 Game::map writes a [game.trials] table when any trial is switched away from how the game
loads it, with the names of those switched on and of those switched off; Game::load_text sets
each again by Game::set_trial and refuses a name the game has no trial by. The test
a_game_saved_with_trials_switched_loads_again_with_them_switched switches off a trial on by
default and on one off by default, saves and loads again. It holds that every trial is as it
was, that a game with none switched writes no such table, and that a trial named fly is
refused. The crate's 108 tests pass.

At ff106581 Founding derives serde. Game holds a founding, set by Game::set_founding and read by
Game::founding, and Game::map writes it in a [game.founding] table. Game::load_text reads it
back and refuses one with a value not finite or a mean or dwelling price at or below nothing.
DevelopmentDefaults::founded_for founds the defaults on the founding a game holds, and on its
city as it stands only if it holds none. The test
a_game_saved_after_development_grows_again_as_the_game_it_was_saved_from founds development on
the starter city, runs a round, saves and loads again. It holds that the founding read back is
the one saved, that founding on the grown city instead gives another, that the blocks' values
are the same, that a second round grows the same floor on both, and that a dwelling price below
nothing is refused. The crate's 109 tests pass.

At 296cc5bc Game holds the levy on building homes a player sets, by Game::set_levy, which refuses
one not finite or below nothing, and read by Game::levy, none unless set. A round of
development is still levied by the defaults it is given. Game::map writes it as levy in the
[game] table when one is set, and Game::load_text sets it again. The test
a_game_saved_with_a_levy_set_loads_again_with_it_set holds that a game with none saves none,
that a levy of -0.5 is refused with the levy unchanged, that a levy of 0.1 is saved and read
back, and that one of -0.1 in a map is refused. The crate's 110 tests pass.

At e4d15403 Ledger::accrue keeps each price year's balance as each whole budget year booked
closes, the balances as the booking that reached the year's end left them, since a frame's
booking is not split there; Ledger::closes gives them, earliest first. A saved map holds them
under the ledger as close tables, each with its account tables, and a ledger carrying on from
the map has them again; a closing balance not finite is refused. The test
cpi_u_carries_every_price_year_into_2025_dollars_and_fills_in_no_year now also holds that a
budget year booked closes once with the balances it booked, that a half year more closes none
and a second half closes another, and that the closes serialise and are carried on from. The
crate's 110 tests pass.

At 90be4878 Game::develop keeps the map's own permit as the city's, in place of the permit the
round grew under, so a saved map holds the level's permit as the level set it. The game holds
the permit a player chose, the map's own until Game::set_permit sets one, which refuses a floor
below nothing or not finite and changes nothing; Game::permit gives it. A saved map holds it as
a permit table under the game table when it is not the map's own, a permit with neither floor
set standing for none. Permit now derives PartialEq. The test
a_game_saved_with_a_permit_chosen_loads_again_with_it_chosen_and_the_map_s_own_kept holds that
the starter city saves no permit, that a permit of -1 dwellings is refused, that a round under a
chosen permit of 40 dwellings leaves the city's own at none and saves the chosen one, which
loads again, and that choosing none on a map with a permit of its own saves and loads as none.
The crate's 111 tests pass.

At 2e48c355 the doc of Game::map names the balances each budget year closed
with and the permit chosen among what a saved map holds, and says the traffic on the streets is
not saved, the city loaded sending its trips afresh from the hour it reached with its streets
empty; the doc of Game::load_text names the permit among what it holds. No code changes.

At 92ad336c Game's closing of a street goes through Lens::set_closed, closing its micro lanes to
entry as well as its meso link.

At 33d6ecd2 MesoDefaults::load_under requires traffic-design's cell transmission model and reads
meso-merge-shares and meso-lane-group-diverge before building the meso tier's curve and charges.

At 5d50eabf PersonTripDefaults::load and ModeSplitDefaults::load load the travel-demand pack and
pass it to the binding. The warm-start test now allows the assignment one step, with each flow
within 2% of the largest: it prices the routes at their own flows, not the settled mean they were
found at, so a gap just under the tolerance may take one more. The crate's 111 tests pass.

At bcdfe582 DensityDefaults::load reads only urban-land-markets' pack, and ProFormaDefaults reads the
value over cost from it. The pro forma test holds 1.34, 0.0809 a year and 21.7 months. Round one
of development now grows offices on (3,2) and (2,3) and homes on (2,3). The permit test drops a
repeated 150, as rounds go on while offices pay. The open-city test holds the mixed block's floor
price above the closed city's on the same floor, not below its founding. A 5% levy is
0.05 × 305,370 / 1.34 a dwelling. The crate's 111 tests pass.

At f9b44eba PedestrianGapDefaults::load takes its speed from the critical gap set, not from the
clearance speed. midblock_waits is unchanged; its test holds the gap at the street's width over the
set's speed plus the start-up time. The crate's 111 tests pass.

At 42dbc87c the game adds HeavyEnds, the industrial park's ITE truck share and the heavy trip ends a
dwelling makes a day, and FleetDefaults carries it in place of share_130. MacroDefaults::rate gives
a land use's trip rate. heavy_trips takes HeavyEnds and adds, at each land whose rate counts
dwellings, the heavy trip ends a dwelling over its rate's trip ends a dwelling, held at one: 0.0291
at 210, 0.0381 at 215, 0.0407 at 220 and 0.0604 at 221, each in every hour. The heavy vehicles
test, now heavy_vehicles_drive_from_the_industrial_parks_and_the_homes_on_both_tiers, finds link
heavy shares from 0.075 to 0.186 and holds the most above twice the least, where it held four
times. a_home_sends_the_qrfm_trucks_at_its_own_land_uses_rate holds the 0.274 and the order of the
four shares below the park's. The crate's 112 tests pass.

At 52587c9b NoiseExposureDefaults::load passes urban-environment-health's pack to game_lden, and
EnvironmentDefaults::load's albedo is roesler-sen-2016's course. A test builds the pack as it would
be with the Lden exposure and the IHD threshold in the schema's new places, and holds that the
bindings refuse it while the four defaults stand and, with them removed, read the same periods,
penalties and threshold the defaults give. The crate's 113 tests pass.

At ffeec9a4 StreetBuildingDefaults holds the construction time, a price year and a cost a
lane-metre, read through binding::game_street_build_cost from civic-infrastructure's pack and
shared over BUILT_STREET_LANES, 2, in place of a treatment priced by the street costs.
Game::build_cost takes only the building defaults, lane-metres times that cost, and Ledger::new
takes the building defaults in place of the street costs, so a build is booked to its price
year's account, 2021, a sixth account beside 1990, 2002, 2023, 2024 and 2025. At FDOT U01's
4285161.73 2021 dollars a mile, a lane-metre costs about 1331.3 and the ring's 8960 lane-metres
about 11928.8 thousand, 14172.7 thousand carried into 2025 dollars. The ledger and borrowing
tests now read the build in 2021 and a debt limit of 5 budget years. The crate's 113 tests pass.

At c7decf31 DevelopmentDefaults holds a round, a year in seconds, and an elasticity a round,
0.042, read through binding::game_development_pace, in place of a step, and its growth is the
round's share of the regional growth, about 0.0097. DevelopmentDefaults::growths gives a block's
share for living, from the levied pro forma at its floor price, and for work, from the pro forma at
its commercial price; develop grows each use by its block's share, rounded up, and down where a
permit would be passed. LevyDefaults holds a cost, its year and its node, 166349 2025 dollars from
the Fort Worth permit valuation for buildings of five or more units. BlockTimes reads the own
block's time from urban-land-markets' pack, 0.916 minutes, so a block's commute to itself now
takes 54.96 s on the diagonal of the times. The tests now hold that round 1 grows only the mixed
block's homes, 120 to 121; that floor for work, which pays nowhere as founded, comes to pay as the
workers grow; that at a decade's elasticity a round and no regional growth the rounds stop, and a
permit of 150 dwellings holds the mixed block there; and that the open city's mixed block prices
its dwellings' floor above the closed city's holding its founding's workers. The crate's 113
tests pass.

At 8317988e the city's Near becomes a Deterrence, a Falloff, either Exponential with ARSW's nu or
Gamma with b and c, with the cells and the times between them. city_trips spreads the trips from
each end to the blocks by the falloff of the drive between them through distribute_near, and by
what each end sends alone when the city carries none. settled_in spreads the busiest hour's trips
on the free-flow drive between the blocks, kerb to kerb on the open streets at the city-wide
limit, assigns them to user equilibrium and averages the congested drive into the times by the
method of successive averages, until a pass moves less than trip-distribution-feedback's share of
the hour's block-to-block trips or SETTLING_PASSES, 50, are run; settled returns the city. The
game settles its city when built, when set_demand or laid change it and when the city-wide limit
is signed, unless near trips are set; set_near(None) settles it again. At 4dc3c978 driving_times,
meso_city, critical_approaches, midblock_waits and webster_design_plan settle a city carrying no
deterrence before reading it, and set_speed_limit computes its trips on the open city and spreads
them to the ends of the city with closures, as a loaded game does. The tests now hold that the
game founds its city settled under a gamma deterrence over 9 cells, that the gravity and the near
trips both draw a city's blocks closer than spreading by what each end sends, and that
set_near(None) restores the settled deterrence and trips. The crate's 113 tests pass.

At 9f141f89 settled_in settles only the cells holding a block's end, sorted and with none twice,
as settled_cells gives them, rather than every cell of the open streets.

At 307f70f9 settled_in starts the times from the city's own gamma deterrence where it holds a
finite drive between two cells and from free flow elsewhere, and when a pass would move less than
trip-distribution-feedback's share it returns the city with the times that pass started from, so
settling a city nothing has changed keeps its drive in one pass. While near trips are set the game
keeps the gravity model's deterrence aside in Game's gravity, and set_near(None) settles again from
it. A saved map's game table holds the settled drive as game.settled, its b, c, blocks and times,
from the city's deterrence or the one kept aside; load_text puts it back when b and c are the
defaults', the blocks are the settled cells and the times fit, and computes the trips from it as
set_demand does, so a loaded game has the trips it was saved with, and a map without it settles
from free flow. The tests now hold that a settled city settled again keeps its drive in a pass and
that one settled from free flow reaches it, that a map whose streets are closed saves only its
settled drive in the game's table, and that a speed limit's levels agree, once lifted, to within a
hundredth of a dB, as each settle starts from where its city stood. The crate's 114 tests pass.

At 0340dddb the game splits its trips by mode inside the gravity model's settle. settled_in keeps
its signature and settles unsplit; settled_with takes the split and the heavy vehicles' ends, and
each pass splits the busiest hour's trips at the car times of the flows averaged over the passes so
far, assigns the split trips, and averages their flows in by the same step as the times, the first
pass's taken whole when it starts with none. A split settle stops only once it holds flows, and only
when a pass would also move less than the feedback's share of all the hour's split trips.
Deterrence carries the flows, by the link each movement is from and the one it turns into, and
resplit splits every hour at them, mapped onto the game's movements, in place of empty streets. Every
settle the game makes passes its split: set_demand, set_near, set_speed_limit and laying, and
set_mode_split and set_cordon now settle again split. A saved map's game.settled holds the flows as
well, and at 5d2664a1 one without them settles again split from its saved times. DevelopmentDefaults::load
founds on the starter city as Game::load leaves it, and load_text takes the founding's trip ends
after the split settle. The tests hold that every hour's split reads the settled flows and drives
fewer than on empty streets, that a city settled again split keeps its drive and flows in a pass,
that a map saved with its flows splits on them exactly and one saved without settles them again to
within twice the feedback's share, and that a ring taken down again carries what the city was
founded to within half a percent, its settle starting from the ring's drive. At 5d2664a1 the crate's
116 tests pass.

At fa40c0cb load_text lays the city on its saved drive before Game::new, through
Settled::deterrence, which takes the drive when b and c are the defaults', the blocks are the
settled cells and the times fit, so the game's first settle, the split's, starts from it rather
than from free flow, and resettle finds the drive already laid. retrip_open leaves each hour's trips
as city_trips gives them while no link is closed, rather than sharing them out again over the same
kerbs, so they stand alike to the last bit whichever way a game came to the same drive. Timed on
maps saved from a development run's 650th and 750th rounds, a load takes 5.8 s and 4.2 s against
some 25 s before, its split settle running 12 and 6 passes from the saved drive. The crate's 116
tests pass.

At 1d062a6d, with sim-core routing by conjugate Frank–Wolfe, the tier test's bound on meso's
metres driven against micro's is widened to 0.975. Over its twelve seeds micro drove 465,820 m
in a mean of 113.65 s and meso 456,310 m in 107.93 s, against 459,924 m in 111.72 s and
456,354 m in 107.88 s at 4ee17453, so meso now drives 2.0% fewer against 0.8% before. The crate's 116 tests
pass, in 24 s against 548 s at 4ee17453.

At fb89db7b, 659817c5 and 4a93a12a, read with crates/plan/src/lib.rs: city.rs compiles the grid
and the lattice's built streets into a plan::Layout, lays the lane graph on the Network it
resolves to, keeps the plan last laid with the state it was laid from, and from 4a93a12a reads a
block's cut, kerbs and footprint from the network's faces, with "Column, row and part stay as the
block's label: the eight grid maps' digests and every test are unchanged." The reading is in
[the plan crate's entry](ce-plan.md). The crate's 118 tests pass, in 19 s in release.

At d14227bf and 7a5bf239 a street is built by its points: city.rs holds `streets`, `street_works`
and `junctions` beside the lattice's `built`, `works` and `controls`, with "A street built by
points: a run across or up the plan whose ends land on streets", compiles both into one
plan::Layout, refuses a street through street_refusal — "the street would end at {:?} with
nothing to meet", "runs neither across nor up", "would make junctions {} m apart, nearer than
the least {} m between them" — and shares a cut block's uses by each part's inset area, a part the
nine names do not fit as Part::At(its centre in mm). lib.rs adds Game::build_street,
demolish_street, set_control_at, street_works, street_cost and laying_street, loads
`least-junction-spacing` into StreetBuildingDefaults, and saves streets as `[[street]]`,
junctions off the lattice as `[[junction]]` and works by points under `[[game.work]]` with
`points`. The test a_street_built_by_points_across_a_block_s_middle_cuts_it_as_the_lattice_s_does_and_is_saved
holds the middle cut equal to the lattice's in parts, dwellings, links and vehicles a day, and
the map round-tripping. The crate's 119 tests pass, in 20 s in release, and the eight grid maps'
digests are unchanged.

At dca6c918 city.rs lays junctions at any angle. A junction's legs come sorted by bearing from the
plan, and a turn is classed by the angle between the leg in and the leg out — Turn::Through where
it is "less than 45° from straight through", else Left or Right — and on_axis says of a leg that
"A leg at 45° exactly is off it, as a turn of 45° is a turn, so a street that meets another at
the least angle between streets is never on its axis". Signals group a junction's legs on two
axes, the first street's and the one across it, "with two legs to an axis at most and those two
opposite each other", and two_axes_refusal gives the clause after "a junction at …" otherwise:
"with 5 legs cannot be signalled on two axes", or "whose legs at 45°, 90° do not pair up across
it cannot be signalled on two axes". Where streets give way "The street that was there first
keeps its way, with every leg on its axis", "Two lanes conflict where the paths out of them cross
or merge, unless they come from the same approach; each lane gives way to every lane it conflicts
with whose movements outrank its own, by rank: the major street's through and right turns, then
its left turns and the minor street's right turns, then the minor street's through, then its
left turns". Conflict points and yields come from the classes, and the plan half of what
the_grid_maps_lay_out_as_they_did writes — junctions, links, lanes, signal lines, gates, conflicts
and yields — is byte for byte what main 52620e39 wrote for all eight grid maps, read from the
dumps the test leaves in `target/` on failure; the commit's own message, "the eight recorded
digests stand", is wrong by half, as five of the eight digests were re-recorded there for their
walkway half: the built street between two founded junctions gains six crossings, three at each
of its two signalled T's at (260, 200) and (260, 320), and the ring gains the kerbs of a street
that gives way, 96 walkway nodes becoming 168 with no crossing added. StreetLimits carries "the least distance, m,
between a junction it makes and the next along any street it meets, and the least angle,
degrees, at which it may meet another street or bend. Both are gameplay defaults; 0 holds it to
neither", and street_refusal adds "the street would meet another at {:?} at {:.0}°, shallower
than the least {:.0}° between streets" and "the street would make a junction at {:?} {e}" with
the signals clause where signals would control it; "runs neither across nor up" is gone.

The walkway is laid from the plan: "at each corner of a junction, the point half a sidewalk out
from both kerbs that meet there, shared by the two sidewalks that meet there; where a street
passes a junction with no turn, its corner is beside it. Every leg of a junction where three or
more meet is crossed square to it, kerb to kerb, from the further of its two corners along it,
so a street meeting another askew is crossed where its kerbs have drawn apart from the other's;
the corner nearer in reaches the crossing by a walk along the kerb. A sidewalk crosses every leg
it passes between the leg it arrives by and the one it leaves by, and a T's through legs are
crossed too. At a signalled junction a crossing opens with the signals; where streets give way
the sidewalk runs on over the mouth of the leg, as the engine has no model yet of a walker
waiting for a gap." A straight corner at a T is no longer a node of its own, and a block's kerb
walls run from proper corner to proper corner, open where a crossing meets them. lib.rs loads
`least-meeting-angle` into StreetBuildingDefaults::least_angle, "between 0 and 90", gives
StreetLimits from both, adds Game::legs_at, Game::yields_at and Game::signals_refusal_at, and
fixes two defects of 7a5bf239: adopt now carries the works by points when the plan is laid again,
so a street queued behind another is not lost, and a lattice point's control sees a junction a
street by points made there. The test
streets_by_points_queued_behind_one_another_all_open_and_a_lattice_point_s_control_lays_the_junction_one_makes
builds three spokes onto a founded street at one point, finds the second refused under signals
and built when the junction gives way, both works open, the five legs at 0°, 45°, 90°, 135° and
180°, signals refused for the five legs and the yields non-empty. The crate's 120 tests pass, in
27 s in release.

At bedb80ff city.rs takes a `[map]` beside `[grid]`: "its size and its streets' lanes, lane
width and sidewalk, with a `[[map.street]]` for each founded street by name and points". The plan
crate lays and resolves them, and the city's blocks are "the faces it closes off, each named in
`[[demand.block]]` by a point `at` inside it, numbered in the plan's order of faces"; a founded
street's gate "is where it ends on the map's edge, and a site names its street by name and, where
the street meets the edge at both ends, the side its gate is on"; the ground between the
outermost streets and the edge "is walked and built on as a grid's band is". A map is refused
when a street's end is at a corner, a stretch lies along the edge, streets meet on the edge, a
street's end lies "on no other street and not at the edge", fewer than two gates are left, a
street is "not joined to the rest", the streets "close off no block", a block or band "leaves no
room for buildings between its streets' sidewalks", or a founded junction's legs do not pair up
on two axes and no `[[junction]]` chooses give-way for it, "since a founded junction runs signals
unless one does". Such a city "has no lattice, so no street is built on one and controls are
chosen by point"; `chosen_junctions` gives the junctions whose control may be switched, which on
a map include the founded ones. The eight digests of the_grid_maps_lay_out_as_they_did hold, and
the_free_map_lays_out_as_it_did records the free map's at 0x2abdea206f019d53. Five tests join,
among them the_free_map_founds_a_city_of_four_blocks_between_seven_streets, which loads
free-city.toml to 21 junctions, 48 links, 11 gates and 4 blocks, and
a_free_map_refuses_streets_that_found_no_city, which reads each refusal above. The crate's
125 tests pass in release.

At c868c17c a Street and a Founded street carry `bends`, "the radius, m, of the bend at each
point between the ends", and the plan's junction of exactly two legs that turn at such a point is
a Bend, with its deflection and the radius or none; `StarterCity::bends` lists one per junction.
`bends_refusal` refuses "a street through {n} points has {n-2} bends, not {k}", "a bend's radius
is more than 0 m, not {r}" and "the bends either side of the stretch from {a} to {b} need {n} m
of it, and it runs {l} m", in street_refusal and in the map's parse. MicroDefaults gains
BendDefaults, the set, the CurveSpeed and the default radius, from binding; `Game::sign_streets`
computes `bend_caps`, "the speed each link's desired speed is capped at, m/s, if it ends at a
bend: the pack's relation at the bend's radius, or at the gameplay default's where the street
gives none, and the lesser where both its ends are bends", builds one flow–density curve per
(limit, cap) pair from the capped set, and hands the cap to the lens with the limit;
`Game::link_cap` reads it back. Works carry their street's bends and saves write them. The
test a_bend_in_a_street_by_points_caps_the_pieces_either_side_at_the_pack_s_relation builds a
street from [260, 200] through [290, 260] to [260, 320], finds one bend turning 53.13° with no
radius, exactly four links capped at the relation's speed at 30 m and meso's free speed equal to
the cap on them, every micro vehicle on them with v0 the cap after 300 s, a radius of 15 m taken
and saved and loaded again to the same caps, a straight street through [260, 260] with no bend,
and the three refusals; a_free_map_refuses_streets_that_found_no_city reads a map street's
"has 1 bends, not 2" and "more than 0 m" and finds a bend of 20° at 40 m. The eight grid digests
hold. The crate's 126 tests pass in release. At 324f27a4 the bend-probe example joins the probe
run list.

At 7783d100 StarterCity::design_measures measures land-use-activity's design dimension and
applies it to nothing: DesignDensity holds the city's intersections, area and density and a
BlockDesignDensity for each block, its centre, the intersections within the buffer of it and
the disc's area clipped to the city by disc_in_rectangle, a midpoint sum over 4096 slices of the
chord. A junction counts where its legs are three or more, so a bend, a gate and a dead end do
not. DesignMeasureDefaults::load reads the buffer, the legs and the corpus's two elasticities
through binding::game_design_measures from the land-use-activity pack and the gameplay
defaults, and measure applies the first two to a city. Three tests: the starter city has 16
intersections over 760 m square and its nine blocks all read the city's figure, a 150 m buffer
about [260, 260] sees 4 over a whole disc, and a street across block (2, 1) makes 18 at three
legs and 16 at four; a bend in the free city's Cross Lane adds no intersection and every free
block is read over the ground the city has, differing within 300 m; and the loaded defaults are
804.672 m, 3, −0.12, 0.39 and model-i's −0.117. The crate's 129 tests pass in release. At
07e5023d the design-measures-probe example joins the probe run list after density-vkt-probe.

At e9ee8a9b DesignMeasureDefaults carries the pack's two VMT effects and one walking effect in
place of the two retired comparators; the test reads 804.672 m, 3, −0.12 and −0.14 on
vehicle-miles, 0.39 on walking and model-i's −0.117, and the game still adjusts nothing by
them. The crate's 129 tests pass in release.

At 8837c9d4 DesignDensity and BlockDesignDensity carry four_way, the intersections where four
or more legs meet, and four_way_share, their share of the intersections, None where there are
none; design_measures counts them with the same buffer. DesignMeasureDefaults carries
four_way_vmt and four_way_walking, the corpus's elasticities to the share read around the pack
through the binding as UnexportedDesignEffect, and applies them to nothing. The tests read the
starter city's 16 crossings as a share of 1, the cut block's 18 at three legs as 16 four-way,
16/18, a 150 m buffer about [260, 260] after the cut as 6 with 4 four-way and about [380, 380]
as 5 with 4, 0.8, a 10 m buffer as none; and the loaded defaults as −0.12 from the design node,
−0.06 from the VMT pathway and −0.06 from the walking pathway, each verified. The crate's 134
tests pass in release.

At d688dc08 End carries share, each kerb's share of the end's trips aligned with on and off,
and StarterCity::kerb_shares gives a gate one and a block's kerbs equal shares or their
lengths over their sum as StarterCity::kerb_split, copied from MacroDefaults.kerb_split in
load_text, says; a closed kerb is dropped and the shares left renormalised. The trips' spread,
respread, set_sources and build_meso's headways read the share in place of a quarter, and
Game::set_kerb_split lays the city again under the other split, a no-op when it is the same
and refused while the city is still being laid. The founded test asserts a quarter each, and
a new test reads the gates' one, the whole block's quarters, the cut halves' thirds and
sixths, block (1, 2)'s eighths and quarters under frontage against a fifth each under equal,
and the three shares left when the longest kerb of (1, 1) West is closed. The crate's 130
tests pass in release. At 80176a1d the kerb-split-probe example joins the probe run list
after cut-block-probe.

At 1751068f a street by points may end within a block: street_refusal refuses a street that
"would end at {:?} outside the blocks", a one-leg junction not on the edge whose leg out is on
no face's kerbs (stranded_at), and one that "would end at {:?}, too near the streets round its
block for its turning head", whose head does not lie within the face's outline drawn in by the
street's width and two sidewalks (head_room); Map::refusal refuses the same on a founded map;
bands() starts and breaks only at one-leg junctions on the edge; block_ground, parts and the
touched-face check read the face's outline; and left_refusal, which demolish_refusal and
demolish_street_refusal share, refuses leaving a street "joined to no founded street" before
one "ending outside the blocks", since a street left with heads at both ends closes no face.
A test builds a spur up from the first row's street 60 m into block (1, 1): the block keeps
one part with seven kerbs at a seventh each and its ground the outline with the slit closed,
the graph gains four links and two junctions, a branch off the spur cuts it both ways to
eleven kerbs, and the spur cannot be taken down while the branch stands. At db3d9c6b Bend
carries `head`, bend_at reads a one-leg junction off the edge as a bend of π with no radius,
lay() runs each lane into the head on into its lane out, BendDefaults carries head_radius
from game_cul_de_sac_radius, and bend_caps caps the head's two links at the relation's speed
at it; a test finds the head the one bend, the cap of 16.6 km/h on exactly the two links, the
lanes in running into the lanes out, and the intersections one more, the mouth's T. At
69a55cc2 walkway() tells an open end from a gate, lays the head's sidewalks beside the leg as
a gate's and runs them on to two corner nodes beyond the head, joined, with no end;
inset_with_caps draws a polygon in with two points at a vertex where its sides run back along
one another, and face_walls reads such a vertex as a corner, measures the room on the outline,
and lays the building line and the kerb walls from the capped inset. A test finds the spur
adds ten walls within the block, the kerb and building line caps at 269 and 272 m among them,
the two sidewalks meeting at [249.5, 270.5] and [270.5, 270.5], no new sidewalk crossing a
wall and no end added; Cross Lane stopped at [640, 400] founds the free city with three
blocks, its head in one, and the same 22 walkway ends. The crate's 133 tests pass in release.
At 3570e579 the cul-de-sac-probe example joins the probe run list after kerb-split-probe, and
at 1b6f49f3 free-street-probe's short street stops 20 m short of the next, refused for its
head where the junction spacing refused the old one first.

At 9257b845 the gameplay default kerb-split is frontage, so Game::load and load_text divide a
block's trips by its kerbs' lengths and set_kerb_split lays the city under equal for the
comparison; the doc comments on MacroDefaults.kerb_split, StarterCity::kerb_split and
set_kerb_split say which is the game's. No test moves: the founded city's kerbs are a block
long each, and the shares test sets the split itself. The crate's 133 tests pass in release.
The kerb-split-probe's header says the default and that it lays each city under both splits
and applies neither.

At a13a163d PropertyTaxDefaults carries `work`, a WorkFloorValues with an office's and a shop's
value a square metre, their year and their nodes, read by load through
binding::game_work_floor_values; WorkFloorValues::a_square_metre maps a land use to the office
line for the 700s, the retail line for the 800s and nothing otherwise. Founding carries
work_price, the floor-weighted price of a square metre of floor for work over the mean, as
dwelling_price does for a dwelling's. Game::work_floor_tax levies the rate on each block's
floor area and leasable area at its use's value times its commercial price over work_price, and
budget appends a sixth BudgetLine, "tax on floor for work", Takes, in the work values' year with
the rate's node and the values' deduplicated. Tests find the values 115.88 and 117.20 a square
foot in 2025, the mapping, the founded levy within a thousandth of the roll's over 42,500 m² and
not equal to it, 356.7 thousand, its rise with 1.21 times the workers by 1.21 to the lambda plus
alpha, and the budget's years [2002, 2023, 2025, 2024, 1990, 2025] with 2025 summing the water
charges and the new line. The crate's 134 tests pass in release.

At 6594e2ce DesignDensity and BlockDesignDensity carry block_size, an Option<BlockSize> of
faces, mean_area (m²) and mean_perimeter (m): over every face of the plan for the city, and over
the faces whose centres lie within the buffer for a block, None where none does. A face's area
is the plan's, between the streets' middle lines, and its perimeter runs round its outline with a
cul-de-sac's slit left out. The tests read the starter city's faces as 9 of 14,400 m² and 480 m,
the same from every block's half mile and from a 10 m buffer about [500, 500] as its own face
alone; after the cut up the south-west block, 10 faces of 12,960 m² and 456 m, 4 of 10,800 m²
and 420 m within 140 m of that block's centre and 5 of 14,400 m² within 140 m of the middle
block's; and the loaded defaults' measure of the starter city as 9, 14,400 and 480, beside which
the defaults carry nothing, the corpus holding no elasticity to block size. The crate's 134
tests pass in release.

At cb44e0e6 the traveller ModeSplitDefaults holds carries a cost a trip, 0 from the gameplay
default macro-car-cost-per-trip, which the binding reads beside the per-km cost; the game's
code is unchanged and its 134 tests pass in release, no figure moving.

At c84b3330 SampleTravellerDefaults loads the game's traveller as ModeSplitDefaults does and the
sample's four values through binding::game_sample_traveller, for the traveller probe
(crates/game/examples/traveller-probe.rs, in the probe list); nothing in play reads it. A test
holds the sample's traveller at 55,000 1990 dollars, 1.00 vehicles a worker, 0.0919/1609.344
dollars a metre and 0.062 a trip, equal to the game's in every other field, the game's at 40,000,
1e-4 a metre and 0 a trip, and the spans' nodes and text. The crate's 135 tests pass in release.

At 8a40ba37 NoiseExposureDefaults carries the binding's RoadNoiseAnnoyance, and Game::noise_annoyance
gives NoiseAnnoyance: the dwellings, those whose residents the curve leaves highly annoyed at
each block's level at its most exposed façade, the same level Game::noise_health reads, that as a
share of all the dwellings, and the curve's share at the quietest and the loudest block with
dwellings something passes; a dwelling nothing passes has none, and both readouts share
dwellings_exposed. The test
the_dwellings_annoyance_reads_guski_s_curve_at_each_block_s_loudest_side_and_falls_with_the_speeds
holds the curve's coefficients, range, odds ratio, node and verified tier, the share equal to the
weighting over the blocks, between 20 and 26%, the quietest home's share at or below it and the
loudest at or above, and every street signed 30 km/h lowering the share and the number with the
dwellings unchanged. The noise annoyance probe (crates/game/examples/noise-annoyance-probe.rs,
in the probe list) runs the noise health probe's cases. The crate's 136 tests pass in release.

At 856023b9 the transformers run a day. Game::trip_ends_by_hour sums each block's weekday
vehicle trip ends by hour from the units' hourly profiles, and Basis and Game keep
founding_ends. PowerDefaults mirrors binding::Transformers: the sets, the thermal and aging
constants, the R and tau_oil ranges, tau_winding, the load, the cycle (LoadCycle::Steady or
TripEndsByHour), the peak draw (PeakDraw::Median or DoeTriangle), the triangle per unit, the
per-unit load range, the measured peak mode, the node and the tier; LoadCycle and PeakDraw are
re-exported from binding beside KerbSplit. Each Transformer carries its R, its tau_oil drawn
uniformly over the range from POWER_OIL_SEED (2), tau_winding, its load and an optional 24-hour
shape; Transformer::day runs sim-core at TRANSFORMER_STEP 60 s, hot_spot is the day's maximum or
the closed form, aging_factor F_EQA or F_AA, and life_years the normal life over it.
Game::transformers under Steady loads each unit by its peak times its trip ends now over those
as founded, as before; under TripEndsByHour each hour is the peak times that hour's trip ends
over the busiest founding hour, the load the maximum and the shape the hours over it. The peak
is the load-per-unit default under Median, or triangle(u, [lo, apex, hi]) by the inverse
distribution function on POWER_PEAK_SEED (3) under DoeTriangle, so the R draws from POWER_SEED
(1) never move. The test
a_transformer_s_day_follows_its_block_s_trip_ends_by_hour_and_its_peak_may_be_drawn_from_doe_s_triangle
holds that a served unit's hours peak at its block's busiest hour and shape to it, that its
F_EQA is below the same peak held steady, that an unserved unit has no shape, and that drawn
peaks lie inside the triangle and differ across units; the existing transformer test adds the
steady cycle's unchanged load. The transformer cycle probe
(crates/game/examples/transformer-cycle-probe.rs, in the probe list) runs the starter city under
both cycles, both peak draws, the measured mode, the time constant's ends and a sweep of peaks.
The crate's 26 tests pass in release.

At 60d4cc01 Ledger gains principal and paid: accrue reads owed() before booking and adds what it
fell by, at least zero, to principal, and pushes (interest_paid, principal) at each close;
principal_paid and debt_service (the latest close's pair as differences, None without borrowing
or a close) read them; Booked gains principal and Closed interest and principal, all with
serde(default), carry_on restores them and checked requires them finite and non-negative.
TAX_LABELS is ["property tax", "tax on floor for work"], used by Game::budget. DebtServiceDefaults
{ rates: binding::DebtServiceRates, carry: PriceCarry } loads through traffic_design's choices
and the civic pack; read(&Ledger) -> Option<DebtServiceYear> { year, interest, principal, levy,
spends } with service, share_of_levy, as_rate(levy_rate) and covering_rate(levy_rate). The
borrowing test adds the principal, a closed year's pair, a second year and a carried map; a new
test holds the split 0.00525 and 0.001475, the cap 0.019, tier Verified, the nodes, the refusal
of a pack with two ad-valorem rates and the ring's first year's read. The debt service probe
(crates/game/examples/debt-service-probe.rs, in the probe list) runs the ring at 0, 4 and 8%.
The crate's 27 tests pass in release.

Re-read at 387c9d91. STREET_LINE names the "street improvements" line and Game::budget uses it.
StreetRevenueDefaults { rates: binding::StreetRevenueRates, carry: PriceCarry } loads through
traffic_design and the civic-infrastructure pack; read(lines, lane_metres) -> Option<StreetRevenue
{ streets, levy, lane_metres }> carries the street line and the TAX_LABELS takes, None without a
street line or an uncarried year, with share_of_levy, as_rate(levy_rate), portion_raises(share)
and per_lane_metre. The test
fort_worth_s_paygo_portion_and_its_ceiling_a_lane_mile_are_read_around_the_pack_and_the_street_line_is_read_beside_them
holds 0.000725 and 10,000 at Inference on PROPERTY_TAX_RATE_NODE, the refusal naming
street-paygo-rate, the founded read against its lines, None without the street line, 0 levy
without tax lines, the works' state with fewer lane-metres and less spending, and the ring open
with more lane-metres, a levy within 0.1% and less spending a lane-metre. The street revenue probe
(crates/game/examples/street-revenue-probe.rs, in the probe list) reads the three states. The new
test passes in release with the crate's others filtered; the rest run in CI.

Re-read at 9c308378. Game::run_works(&mut self) saves the speed, sets it to 1.0, frames by 0.01 real
seconds while works() or street_works() is non-empty, and restores the speed; its doc says why:
build with no construction time leaves the works' state until a frame runs, and a ledger open
meanwhile accrues the few game seconds it takes. The street revenue test and the borrowing, debt
service and street revenue probes call it in place of their own loops; the other probes' loops
are untouched. The 5 budget tests pass in release; clippy is clean on the crate's targets.

Re-read at 090aae9e. index_year_rule(root) -> Result<binding::QuarterlyYear, String> loads the
gameplay defaults and reads quarterly-index-year through binding::game_quarterly_index_year.
index_year(series, year, rule) -> Option<(f64, usize)> matches the series' period: AnnualAverage
or January give series.get(year) with a count of 1; Quarterly collects the values whose key starts
"{year}-Q" and gives their mean by QuarterlyYear::Mean with their count, or None when there are
none; Monthly gives None. carry_by(series, rule, amount, from, to) -> Option<(f64, usize, usize)>
is amount times the to-year's value over the from-year's, with both counts. PriceCarry, carried
and Ledger::carried are unchanged. The test
a_quarterly_series_s_year_is_the_mean_of_the_quarters_it_prints_and_an_annual_one_s_its_value
holds the rule is Mean; CPI-U's 2025 is (321.943, 1) and ENR's 2022 (13006.84, 1) with ENR's 2023
None; the NHCCI's 2003 is the mean of 1, 1.009624, 1.02399 and 1.021636 over 4, its 2025 rests on
2 and its 2002 is None; carry_by from 2003 to 2025 by the NHCCI is the two 2025 quarters' mean over
2003's by hand with counts (4, 2); ENR's 2021 to 2025 is None; and CPI-U's 2002 to 2025 equals
PriceCarry::carry. The price index probe (crates/game/examples/price-index-probe.rs, in the probe
list) reads the three series beside each other. The crate's tests pass in release; clippy is
clean on the crate's targets.

Re-read at a0ef8b93. WaterChargeDefaults gains account_year_at(used) -> f64, twelve monthly bills
at used; year_of(&[f64; 12]) -> f64, the sum of the twelve months' bills, which equals
account_year_at the mean only while every month lies in one block; fixed_share_at(used) -> f64,
tariff.fixed over the month's bill; and pooled_year(dwellings, used, fixed) -> f64, twelve bills
of dwellings × used through the same blocks under a service charge of fixed.
WaterUseShapeDefaults { shape: binding::WaterUseShape } loads through
binding::game_water_use_shape from gameplay-defaults.toml and packs/civic-infrastructure.json.
Game::water_charges is unchanged. The test
the_water_bill_s_shape_is_read_around_the_pack_and_a_year_within_one_block_bills_as_its_mean
holds the indoor volume is 6.00 CCF, the share 0.30, the tier Verified, ten meters from 5/8" x
3/4" at 13.75 to 10" at 2142.8; the indoor bill is 12 × (13.75 + 6 × 2.28); a year of three months
at the indoor volume and nine at the rest that keeps the 10.09 mean, the rest below 18 CCF, bills
account_year to 1e-9; a year with one month at 20 CCF and the mean kept bills more than a dollar
above it; and 240 dwellings pooled on a 10" meter bill 12 × (2142.8 + 6 × 2.28 + 12 × 3.19 + 12 ×
4.29 + (2421.6 − 30) × 5.37). The water bill probe (crates/game/examples/water-bill-probe.rs, in
the probe list) reads the shape beside the game's bill. The crate's tests pass in release;
clippy is clean on the crate's targets.

Re-read at 8ba96f4c. PavementDefaults::improvements_raising(design, a_day, arterial, years,
sn_floor) runs the class's rule by Improvement::over_raising with the floor, and improvements
is that at 0.0. ThicknessDefaults { set, rule: binding::HersThickness } loads through
binding::game_hers_thickness from gameplay-defaults.toml and packs/civic-infrastructure.json.
Game::hers_floors(p, t) -> Vec<f64> maps esals_a_day through p.design.1.esals and t.sn_floor;
Game::improvements_raising(p, t, years) -> Vec<Vec<(f64, Treatment)>> runs each link's design
ESALs, ESALs a day and class through improvements_raising at its floor. The test
hers_s_floor_would_thicken_every_starter_street_at_its_first_improvement_and_end_its_resurfacing
holds the thicknesses at 50,000 and 100 million ESALs, the floors at 150,000 and 150,001, that
every floor exceeds its link's designed structural number, that each raised schedule shares its
first improvement with the game's, has one improvement in 60 years where the game's has more,
and that pushing a df_flexible_150000_esal parameter onto the pack's HERS set makes the binding
refuse with the name and the entries to delete. The street redesign probe
(crates/game/examples/street-redesign-probe.rs, in the probe list after street-design-probe)
reads them. The crate's tests pass in release; clippy is clean on the crate's targets.

Re-read at c06c2a4a. The HERS floor test gains a local helper that finds the HERS model's first
parameter set, and four scenarios: one df_flexible_150000_esal parameter beside the defaults
refuses naming the entries to delete; with the pavement-hers-thickness-* entries retained out of
the defaults, one band alone refuses naming the five not carried and "read whole"; the whole
table pushed in pack::units::Unit::Inch at the defaults' inch values reads a HersThickness equal
to the defaults' rule; and the last band set to Unit::PerInch refuses with
"df_flexible_over_7000000_esal is in 1/in". ThicknessDefaults::load is unchanged. The crate's
tests pass in release.

Re-read at 3a74251f. A new test,
the_subgrade_modulus_is_read_in_psi_and_picked_from_the_pack_the_day_it_carries_one, loads the
pack and the defaults, holds mr_psi 7500 as they stand, sets the entry's unit to PerInch and to
none and holds the two refusals ("is in 1/in" with "takes M_R in psi"; "with no unit"), pushes
m_r_silty_clay 7500 and m_r_soft_clay 3800 in Unit::Psi into the set carrying mr_coefficient
(clones of that parameter renamed), holds the figure refused naming both and "must name one of
them", the entry as the string m_r_silty_clay reading 7500, m_r_soft_clay reading 3800 with a
larger structural number at 500 ESALs a day, m_r_granite refused naming the two carried, and
the soft clay turned to PerInch refused "/m_r_soft_clay is in 1/in". The crate's tests pass in
release.

Re-read at 67ef622e. A test,
the_clearance_speed_is_read_from_the_pack_in_ft_s_the_day_the_timing_carries_it, reads the walk
and speed as the defaults stand, 7 s and 1.07 m/s; turns the default's unit to None and reads
"with no unit", to Foot and reads "is in ft;"; pushes a clone of walk_minimum renamed
clearance_walking_speed, 3.5 in FootPerSecond, into the timing's set and reads "now carries
clearance_walking_speed" and "delete gameplay default"; removes the default and reads 1.0668 m/s
within 1e-12, the 18 m crossing taking 0.0505 s longer than at 1.07; and turns the parameter to
Foot and reads "clearance_walking_speed is in ft;". The crate's 144 tests pass in release.

Re-read at 2ebf428e and a182fbff. MainBreakFitDefaults wraps binding::MainBreakFits and loads it
from gameplay-defaults.toml and civic-infrastructure's pack; nothing in play reads it. Its test
reads (0.073, 0.046), (0.064, 0.037), 0.1 at Verified; checks every held N0 above the game's
initial and every held a below the range's low end; turns the cast iron's a to PerKilometreYear
and reads "must be in 1/yr"; pushes a clone of Kleiner and Rajani's n_t0 re-sourced to the N(t0)
node at 0.073 and reads "now carries n_t0" and "delete gameplay default
water-main-n0-cast-iron-1961-71"; and reads no refusal at 0.116 or at 0.073 in PerYear. The
crate's 145 tests pass in release. The water-break-set-probe example is listed in the probes'
run-list after water-break-probe; see [the probe](ce-water-break-set-probe.md).

Re-read at 392d5e9a. The crate is unchanged; the main-cost-probe example is listed in the
probes' run-list after water-break-set-probe, and reads Game::mains, Game::main_replacement_costs,
carry_by and index_year_rule; see [the probe](ce-main-cost-probe.md).

Re-read at fe7a9850. The crate's code is unchanged; one test,
a_cost_line_named_by_node_is_refused_the_day_it_carries_another_part_of_the_life_cycle, asserts
the pinned pack carries no component, sets Renewal on the replacement line and Capital on U01 and
reads the same renewal and build cost as before, then sets each the other way and reads the
refusals naming water-main-replacement-cost and street-build-cost.

Re-read at 666b32f0 and c07d2129. HeavyComparatorDefaults loads the binding's comparators from the
repository root, and the test
the_held_truck_figures_are_read_around_the_pack_and_refused_the_day_a_set_carries_one reads the
thirteen and sets a carried parameter to read the refusal. The heavy-driver-probe example, in the
probes' run list after heavy-green-probe, builds six heavy drivers from the car set and the
comparators, places each fourth in a standing queue of ten with the observer's first_position at 2
and min_cars at the queue, and runs the starter city twenty minutes from hour 17 under each,
sampling micro's vehicles each second for speeds, standing shares, the heavy share of metres, the
minimum gap, braking and same-lane overlaps.

Re-read at 76b83c7a. heavy-driver-probe samples, beside the same-lane overlaps, the pairs across a
junction: for each vehicle whose from() is Some and whose rear is short of its lane's start, the
rear's place along the lane left, lane_length(from) + rear, and every vehicle on that lane whose
front lies past it (columns x-ovl and hv x). Its discharge comment reads the one counted queue as
the head's, every vehicle standing behind it being its queue's.

Re-read at 23b9022e. With the flat base every tax line is in 2025 dollars, so the ledger opens
accounts for 1990, 2002, 2021, 2023 and 2025, and the 2024 account and price year are gone; the
tests read a flat's tax as 1076.108 a year on 160016 USD2025, the 2025 account as the water
charges, the property tax and the tax on floor for work together, and a debt limit of 6 budget
years. The crate's 147 tests pass in release.

Re-read at b5cfdb6f. NarrowingComparatorDefaults::load reads the four narrowing falls through the
binding, and the test
the_narrowing_falls_are_read_around_the_pack_and_refused_the_day_a_set_carries_one reads their
values and tier, a fall in metres, a chokers' low above their high and a carried parameter at the
rumble strips' 4.5 mph, each refused, and a carried 7.0 mph that refuses nothing. The
narrowing-speed-probe example, in the probes' run list after braking-peak-probe, takes each fall
off the cars' desired speed on the streets beside homes as a limit with a share of one, runs the
day beside the corpus's 20-in-30 mph signing, and reads what works that close a lane do to
desired speed and whether any desired speed reads the grid's lane width. The game narrows no
street. The crate's 148 tests pass in release.

At afddd516 SampleTravellerDefaults and its test are deleted with the traveller probe
(crates/game/examples/traveller-probe.rs, out of the probe list), and ModeSplitDefaults'
traveller is the estimation sample's: 55,000 1990 dollars, 1.0 vehicles a worker, 9.19 cents a
mile and 6.2 a trip, read from the travel-demand pack. The clearance-speed test reads 1.0668 m/s
from the MUTCD set and refuses a default beside it, and the Lden and heart disease tests read
the urban-environment-health pack's exposures in place of a pack built in the test.

At fcc32b02 DevelopmentDefaults carries stages, sim_core::proforma::Stages, none as load gives
it; residuals and growths price floor for living with them and floor for work with approval
alone, as the pack's lease-up is apartments'. new_floor_pays_for_its_land_only_on_the_blocks_priced_over_break_even
also reads the pack's stages, 3.7 and 8.4 months of approval and 3 and 12 of lease-up, three
sources. At a39d5481 the approval-lease-up-probe example, in the probes' run list after
levy-probe, prices them beside play. The crate's 147 tests pass in release.

At 851a02b3 city_trips balances the gravity model's table with sim_core::trips::balance when
the distribution is doubly constrained and the city's deterrence is its gamma friction factor,
within BALANCING_PASSES, 100, to trip-distribution-feedback's share; play's form is singly
constrained, so nothing in play moves. At 6bd194d6 the doubly-constrained-probe example, in the
probes' run list after approval-lease-up-probe, settles both forms. The crate's 147 tests pass
in release.

At 6aa8af8f ModeSplitDefaults carries the binding's WorkFloor, and work_densities gives each of
the city's ends the employment density Model 26W is handed for a trip ending there: a gate the
traveller's, 24 employees per commercial/industrial acre; a block the workers its offices' floor
and retail's leasable floor hold, over the grid's block squared, at most the cap; a block with no
work floor 0. split_trips hands each trip its destination's. The lens test runs twenty minutes,
its first missed turn now at 1,029 s. At ccf905a3 work-density-probe prints play's densities. The
crate's 148 tests pass in release.

At 2691ed98 the subgrade test reads the pack's moduli: soft clay's 3,800 psi gives a thicker
pavement than silty clay's 7,500, m_r_granite is refused, and a numeric 7,500 psi default beside
the moduli is refused; with the moduli removed the figure is read in psi and a per-inch or
unitless default refused. The crate's 148 tests pass in release.
