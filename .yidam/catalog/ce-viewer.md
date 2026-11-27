---
name: city-engine viewer crate
description: The thin Bevy front end over the game crate, drawing the starter city in 2D with the camera as the lens's view and the keys on the clock, inspecting a clicked vehicle or junction from efba881, shading links by non-exhaust PM2.5 from debb640, drawing heavy vehicles wider from bbe88ee, and shading links by projected pavement life from 8f52d78.
type: document
location:
  - kind: file
    value: crates/viewer/src/main.rs
---

Read at commit 3bffea3, with crates/viewer/Cargo.toml. The crate depends on pack, sim-core,
game and bevy pinned to 0.17.3 with default features off, and its doc comment says it is "a
thin Bevy front end over [`game::Game`], drawing what the game holds and handing it the
frame's real time, the camera's view and the speed the keys set. It models nothing; every
colour and size below is a drawing choice, never a value of the engine." Each frame it calls
Game::frame with the frame's real time, and hands Game::set_view the box the camera sees
whenever it changes. It draws each lane, the stop line of each lane that has one in green,
amber or red by StopLine::is_green and is_amber at micro's time, micro's vehicles coloured
by their speed against the IDM set's v0, links outside the lens shaded by
MesoSim::link_vehicles against the lane length over 7.5 m, a constant the code calls "only
to shade a meso link by how full it is", and the walkers from Walkers::crowd. Space pauses
by setting speed 0; `]` and `[` step through speeds from 0.25 to 1200. Its one test,
a_kerb_lane_runs_right_of_its_street_and_short_of_the_junctions, holds the drawn geometry.
Run on an Apple M4 Pro, `cargo run --release -p viewer` opened its window on Metal and ran
12 s with no error logged.

Read again at efba881, with crates/viewer/src/inspect.rs, whose doc comment says it is for
"Clicking a vehicle or a junction to read what the game holds about it". A left-button press
that moves the mouse no more than 5 px before release picks the nearest vehicle on micro
within 12 px of the cursor, else the nearest junction, else nothing; Escape lets go. The
vehicle panel reads Vehicle's speed, its driver's v0, its lane and the turns that lane's
successors lead to, StopLine::until_green, the vehicle ahead on its lane, its path's next lane
and whether its lane leads there, Vehicle::stopping_for, MicroSim::letting_in and falling_in,
and Vehicle::leg_at. The junction panel lists each link into the junction: on micro, each
lane's turns, signal, vehicles, those below 0.1 m/s and how far back the rearmost of those
reaches; on meso, MesoSim::link_vehicles. Two tests join,
a_vehicle_on_micro_is_described_and_one_gone_is_not and
a_junction_inside_the_grid_lists_its_four_approaches. Run on the same machine,
`cargo run --release -p viewer` ran 10 s with no error logged.

Read again at debb640, with crates/viewer/src/pm25.rs, whose doc comment says "`E` shades each
link by what the game says its vehicles emitted on it over the last few game minutes, per
kilometre of link and per hour. The figures are the game's, from [`Game::link_pm25`]; the
window, the sampling and the colours are drawing choices. It shows emission along links, not a
concentration: the engine disperses nothing." It samples Game::link_pm25 every 30 game seconds,
keeps up to 300 s of samples, and divides each link's grams between the oldest and newest by the
link's length between its junctions and the hours between them; the HUD gives the highest link
and Game::pm25 in grams. Its test, rates_come_after_two_samples_and_count_only_the_window, joins
the crate's four. Run on the same machine, `cargo run --release -p viewer` ran 12 s with no
error logged.

At bbe88ee draw gives a heavy vehicle 0.85 of the lane's width where others take 0.6, and its
length is its own, 12 m; the inspector's text starts "heavy vehicle" for one and gives every
vehicle's length. The crate's four tests pass.

At 8f52d78 `W` shades each link "by how many years its pavement would last if the ESALs it carried
over the last few game minutes kept coming at that rate, day and night. That is a projection from
a moment of the day, not a forecast". The colours run by the logarithm of the years from 10 or
fewer, red, to 1,000 or more, dark; `W` and `E` turn each other off. Its test,
years_come_after_two_samples_and_follow_the_window_s_esals, joins the crate's four. In that test's
run of ten game minutes from the starter city's start, 45 of 48 links carried ESALs over the window and the
soonest would last about 54 years.

At e51a1bd the HUD's wear line reads "the last N min's loading", not "truck loading", since cars
now bring ESALs too, and the wear test no longer holds that some link carries none. In that
test's run all 48 links carried ESALs over the window and the soonest would last about 40
years.

At f08e97f the wear overlay reads each link's own pavement, Game::pavements, and its colours
centre on the design period: red at a tenth of it or sooner, dark at ten times it or later, a
link wearing out on time halfway. The HUD says each street is "built for 20 years of its
weekday's" loading. In the wear test's run, sampled about 07:00, 39 of 48 links would wear out
sooner than 20 years at that rate, the soonest in about 1.5 years, the median in about 12.

At a344c14 a click away from any vehicle or junction selects the link with the nearest lane,
traced in the ring colour. The panel gives its structural number, the weekday ESALs it was
designed for over 20 years, the ESALs carried so far and its serviceability, the improvement
rule's levels and period, and the years over the next 60 at which the rule resurfaces or
reconstructs it. The Wear resource keeps each link's weekday ESALs, pavement and improvements,
computed once at load; the 60-year span is a drawing choice. Its test reads link 0, 200 m east
with 3 lanes, SN 2.96 for 195 ESALs a weekday, resurfaced in years 20 and 41 and never
reconstructed. The crate's 6 tests pass.

At f609ea7 the link panel names the street's class, minor arterial or collector, with its
levels, and its format strings use escapes rather than literal newlines.

At 6c749e3 the Wear resource also keeps the city's water mains (Game::mains), and the link
panel adds the main under the street's block: its length, its a, its breaks a year now, the
year it reaches one a year and the breaks expected over 60 years. Its test reads link 0's main,
0.20 km with a 0.1067, 0.004 breaks a year now, one a year at year 52 and 22.5 expected over 60
years. The crate's 6 tests pass.

At f039593 the Wear resource also keeps the city's transformers (Game::transformers), and the
link panel adds the one serving the street's block: its load, its R, its hottest-spot
temperature, its aging against normal, the years to one normal life and the share used over 60
years. Link 0's is R 3.18, 95.1 °C, 0.204 times normal, one normal life in 101 years and 60%
used over 60. Its test checks the line is there. The crate's 6 tests pass.

At 2fce6f36 the viewer loads game::block_values with the quantitative city's defaults and the
walkers' mean desired speed, and L shades each block, inside its sidewalks, by its land rent
against the city's mean, dark at a third of it or less and reddest at three times it or more on a
logarithmic scale. The HUD says the prices are only shown. A link that runs past a block adds the
block's prices and its shares of residents and workers to the inspect panel. The overlay shades
blocks, not links, so it shows with the PM2.5 and wear overlays. A new test holds every block
priced and found from its four kerbs. The crate's 7 tests pass.

At a598df30 the viewer loads the pro forma with the prices, and the inspect panel, for a link
past a block, adds what new floor for living and for work would leave for its land as a percent
of its building cost, or none. The L overlay rings in white each block where new floor of either
kind would pay, and the HUD's legend says so. The test holds some blocks paying and not all, and
the middle block's homes described as none. The crate's 7 tests pass.

At dff6ef89 the B key runs a round of development on the game's city through
DevelopmentDefaults::develop and Game::set_demand, prices the blocks again and says in the HUD
what grew, or that nothing did. A new test holds the first round growing homes and rounds
ending with nothing grown. The crate's 8 tests pass.

At 7f376cec the price overlay's docs say the blocks are priced at the times BlockTimes gives,
the busiest hour's drive as every trip drives, and that a round of development reads them.

At 19b6537f the viewer's M key adds the city's budget to its readout, each line in its own price
year's dollars and the totals within each price year, with spending averaged over 100 years, a
drawing choice; it is worked out again when the city's dwellings change. A test holds every
price year named and the property tax rising after a round of development. The crate's 9 tests
pass.

At cd4536ac the readout lists the game's five budget lines, the cordon charge among them, and
its test names 1990 among the price years. The viewer sets no cordon, so that line reads 0.0.

At 022c8866 the C key steps a charge on the vehicles driving into the office blocks (ITE 710)
through 0, 0.5, 1, 2 and 4 1990 dollars, back to none after the last, by Game::set_cordon; the
steps, the blocks and an amber outline of them are drawing choices. While a charge is set the HUD
gives it and the vehicles an hour crossing in now, and the budget readout is worked out again
when the charge changes as well as the dwellings. A test holds each step charging the office
blocks and the last wrapping to none, and the budget test that its cordon line rises above 0.0
after a step. The crate's 10 tests pass.

At 466a9622 the P key steps the permit each round of development grows under through the
level's own, none in the starter city, the most any block holds as the city loads, 240 dwellings
and 22500 m² for work, and the least any block holds, under which no block grows, back to the
level's after the last; the steps are control choices. The readout gives the permit once it is
stepped or the level sets one. A test holds the steps and that a round under the least grows
nothing. The crate's 11 tests pass.
At aefe17e3 the land price overlay and the inspect panel show each price against the founded
city's mean, rising with the workers development has grown it, and B's round first grows the
city's workers by the regional growth. The readout names the city's workers against its founding
after each round, whether it grew or not. The test
rounds_of_development_grow_the_city_s_workers_and_the_blocks_that_pay_with_them holds that the
first round grows homes with the workers at 1.02 times the founding, and that a round where
nothing grew is followed by one that grows. The crate's 11 tests pass.

Re-read at 53bf0d0c. crates/viewer/src/budget.rs recomputes the budget lines when the city's
dwellings, its workers or the cordon charge change, the property tax moving with the prices the
workers set, and keeps the lines it had when the budget cannot be computed. The crate's 11 tests
pass.

At c09bc45c the S key steps the limit the streets are signed with through none, 50, 40 and 30
km/h, back to none after the last, by Game::set_speed_limit; the steps are drawing choices. While
a limit is set the readout gives it, the speed the cars and heavy vehicles then want, and the
level the average dwelling hears at its façade. The test
each_step_signs_a_lower_limit_quietens_the_dwellings_and_the_last_wraps_to_none holds that each
step lowers the cars' desired speed and the average dwelling's level and that the last wraps to
none with the level as unsigned. The crate's 12 tests pass.

At b6e109cd the H key signs the streets beside homes, Game::streets_beside_homes, with the last
of the S key's limits, 30 km/h, in place of the city's, by Game::set_street_limit, and a second
press gives them back to the city's limit. The readout gives the links signed, the speed the
cars want on them, and the loudest block's level beside the average dwelling's, under both keys.
Each vehicle is now shaded by its speed against the cars' desired speed on its own link rather
than the city's. The test h_signs_the_streets_beside_homes_alone_and_gives_them_back holds that
the key signs those links alone, the city's limit staying none, that the average dwelling hears
less, and that a second press restores the average and loudest levels. The crate's 13 tests
pass.

At 8e26446a the speed readout gives the level of the loudest block with dwellings beside the
average dwelling's and the loudest block's, which once the homes' streets are signed is a block
with none. The test h_signs_the_streets_beside_homes_alone_and_gives_them_back now holds that
the H key lowers the loudest home's level as well as the average's, and that a second press
restores all three. The crate's 13 tests pass.

At f87a6c93 the R key turns build mode on, in crates/viewer/src/streets.rs. In it "the segment
of the lattice nearest the cursor that a street may be built along" is drawn dashed and a click
picks it or lets it go; Enter builds the picked segments by Game::build and Escape lets them go.
Before building, the readout gives their cost by Game::build_cost "and a forecast made off the
frame: the city laid again with them open ([`Game::laying`]) against the city as it is, the
vehicles a day on the new streets, the change in vehicle-km a day beside homes and in the level
the average dwelling hears, and every link shaded by the vehicles a day it gains or loses". A
click on a street built or being built asks to demolish it, Enter confirming, and a click on a
built street's junction switches it between signals and giving way. Streets being built are
drawn hatched with the time left before they open, the game lays the city again off the frame,
and a click does not inspect while build mode is on. The tests
a_click_picks_an_open_segment_and_enter_builds_the_ring and
the_ring_s_forecast_carries_traffic_and_quietens_the_homes hold that a lone segment is refused
as not yet buildable, that the whole ring builds with 20 segments of works opening in 24 hours,
that a corner's control switches, and that the ring's forecast carries over 1000 vehicles a day
on the ring with fewer vehicle-km beside homes and a quieter average dwelling. The crate's 15
tests pass.

At 5cc59f9e the viewer follows the lattice through blocks. The price overlay shades "Each block
shaded by nested outlines inside its sidewalks, each half apart where a street is built across
it". In build mode, the joints drawn are "The lattice points of a street built or being built
that are, or will be, junctions, but not the founded streets' junctions, in order: a street goes
on through a point where it meets nothing and bends not." The test
a_click_picks_an_open_segment_and_enter_builds_the_ring now holds that the whole ring builds
with 32 segments of works opening in 24 hours. The crate's 15 tests pass.

At 397bbc40 the price overlay shades "Each block shaded by nested outlines inside its sidewalks,
each part apart where streets are built across it", each part placed by Part::span, so a block
cut both ways is shaded in quarters. The crate's 15 tests pass.

At 8a3ebc0a Budget::load opens the game's ledger on the budget's lines, and the readout's lines
are worked out again when the city's dwellings, workers, links or cordon charge change: "The
ledger books the lines as they are now, kept so on every frame whether the readout is on or
not." The module gives "each price year's balance since the game began, each line booked as the game's time
passes and the streets built charged as their works start, never summed across price years
either." M shows each balance and the last one-off entry. The crate's 15 tests pass.

At a1cbfff0 V "steps the levy the city charges on building homes through" 0, 0.05, 0.1 and 0.2
of construction cost, "a control choice: new floor for living pays it as it pays the fees, so the
rings and the inspect panel show the residual with it", and B's round of development runs
through Game::develop, so the ledger takes the levy on the dwellings added. The readout shows
the levy and what it takes a dwelling while one is set. The test
the_levy_steps_through_its_shares_and_lowers_what_homes_leave_for_land holds that the first step
reads "levy on building homes: 5% of the cost, 11.7 thousand 2024 dollars a dwelling", lowers
what homes leave for land and leaves work's, and that stepping on returns to none. The crate's
16 tests pass.

The viewer's health module, read at commit f7e9d3ae, turns a readout on and off on N. It gives
the level the average dwelling hears, the loudest home's, the dwellings above the threshold and
the risk of ischaemic heart disease over the dwellings as a percentage above a quiet street's,
naming the effect, from Game::noise_health, and works it out again only when the city's
dwellings, workers, links or the cars' desired speeds on them change. The speed limit's readout
and the street forecast now take their levels from Game::noise_health too. The test
n_gives_the_dwellings_heart_disease_risk_from_road_noise_and_follows_the_speeds holds that the
readout names the effect and that signing every street 30 km/h lowers the risk it gives. The
crate's 17 tests pass.

The viewer's health module, read at commit f059c85a, adds to N's readout the minutes a week a
worker making the commutes at the day's mean trip walks and cycles and WHO HEAT's reduction in
all-cause mortality risk for each, given apart, from Game::active_health, and works the noise out
again when the cordon's charge changes too. The test
n_gives_the_dwellings_heart_disease_risk_from_road_noise_and_follows_the_speeds holds that the
readout gives HEAT's reduction and that a cordon charge of 4 makes the noise be worked out again.
The crate's 17 tests pass.

The viewer's budget module, read at commit 00c022e6, adds to M's readout the budget's spends and
takes and the ledger's balance carried into 2025 dollars by CPI-U, beside the per-price-year
figures, labelled as the game's choice and not the corpus's and carrying CPI-U's note on its
2025. The test the_readout_follows_the_city_s_dwellings_and_cordon_and_names_each_price_year holds that the readout gives the carried lines and the note.
The crate's 17 tests pass.

The viewer's budget module, read at commit d68f1d4c, has the ledger it opens borrow by
BorrowingDefaults, and M gives what is owed, the rate, the interest paid and the most a build may
leave owing, labelled as the game's limit; the street tool shows a build the limit refuses as it
shows any refusal. The test
the_readout_follows_the_city_s_dwellings_and_cordon_and_names_each_price_year holds that the
readout gives the city owing nothing at 4% a year with a limit of 3 budget years of its takings.
The crate's 17 tests pass.
At 6efc2cfc the health readout's walking and cycling line begins with the day's person trips
walked of all its person trips and walking's share of them, and the test
n_gives_the_dwellings_heart_disease_risk_from_road_noise_and_follows_the_speeds holds that it says
person trips walked. The crate's 17 tests pass.
At d1495cf9 the viewer takes a map under the repository as its argument,
`cargo run --release -p viewer -- larger-city.toml`, and loads the starter city if none is
named. Its prices and rounds of development are founded on the city it shows, by
DevelopmentDefaults::founded_on, rather than on the starter city. The test
the_larger_city_loads_every_part_of_the_viewer_and_develops_and_charges loads the prices, the
wear, the budget and the limit on larger-city.toml, holds that every block has a price, that a
round of development grows the dwellings and that the cordon's first charge is set and not
refused. The crate's 18 tests pass.
At d40abded crates/viewer/src/trials.rs adds the trial toggles: `T` picks the next of
game::Trial::ALL and `Y` flips the one picked by Game::set_trial. The readout gives the trial
picked and every trial away from how the game loads it. The test
t_picks_each_trial_in_turn_and_y_flips_it_and_the_readout_names_those_away holds that `Y` with
nothing picked changes nothing, that the readout then says nothing, and that picking wraps
after the last. The crate's 19 tests pass.
At cbf33be7 the viewer draws each of the walkers' crossings end to end, from the walkway's ways
that are crossings, white while Game::walk_shown says it shows WALK and red while it shows
DON'T WALK. The test each_crossing_is_drawn_once_and_shows_walk_as_the_game_says holds that
there is a line for each crossing and that over a minute of frames each shows both. The crate's
20 tests pass.
At f928b22c the viewer rings the start of the lane a vehicle went into when it missed its
turn, from Lens::misses, in magenta, fading over MISS_SHOWN, ten game seconds, a drawing choice.
The test a_missed_turn_is_marked_at_the_lane_it_went_into_for_ten_game_seconds runs ten game
minutes and holds that the marks are the lens's misses of the last ten seconds and that some
are drawn. The crate's 21 tests pass.

At c8f75151 G follows the vehicle clicked. Each frame the camera centres on its drawn middle
and widens its zoom only as far as the window must to take in both ends of its link, by
FOLLOW_MARGIN, 1.15, a drawing choice, so the link stays wholly in view and inside the lens.
Following stops on G again or once the vehicle leaves micro. The test
following_a_vehicle_keeps_it_centred_and_its_link_inside_the_lens follows a vehicle from a
zoom of 0.02 for ten game seconds and holds that its link is in view and inside the lens each
frame. The crate's 22 tests pass.
At 2a301a6e K saves the map of the city as it stands to target/saved-city.toml under the
repository root, which git ignores, by StarterCity::map, and the readout says it was saved or
why not. The viewer loads it again given that file. The session's clock, ledger and choices are
not in the map. The test a_saved_map_loads_again_as_the_city_it_was_saved_from develops the
larger city a round, saves it, loads it again and holds that the blocks' floor is the same, and
that the starter city with a street closed is not saved. The crate's 23 tests pass.
At 5ba0698f K saves by Game::map, so the map holds the streets closed and the limits signed, and
SpeedControl::load starts at the step of LIMITS the city is signed with, and with the homes
signed if every street beside them is. The test a_saved_map_loads_again_as_the_city_it_was_saved_from
now also steps the limit to 50 km/h, signs the homes, closes a link, saves and loads again, and
holds that the link is closed and the control is at the same step with the homes signed. The
crate's 23 tests pass.
At 43ae203b CordonControl::new starts at the step of CHARGES a loaded game's office blocks are
charged at. The test a_saved_map_loads_again_as_the_city_it_was_saved_from now also steps the
cordon to its second step, saves and loads again, and holds that the control is at that step.
The crate's 23 tests pass.

At 99068aec the budget's ledger, opened on a game loaded from a saved map, carries on from what
the saved ledger had booked. The test a_saved_map_loads_again_as_the_city_it_was_saved_from now
also opens the budget before saving and again after loading, and holds that the ledger's budget
years and balances are the same. The crate's 23 tests pass.

At ff106581 Prices::load takes the game mutably, founds development by
DevelopmentDefaults::founded_for and has the game hold that founding, so that a saved map holds
it. Before, it founded development on the city loaded, which for a saved city that had grown was
the grown city. The test a_saved_map_loads_again_as_the_city_it_was_saved_from now also opens
prices on the loaded larger city and holds that the founding is the one saved and that a second
round of development grows the same floor on both. The crate's 23 tests pass.

At 296cc5bc Prices::step_levy has the game hold each levy it steps to, and Prices::load opens the
development defaults at the levy the game holds, at its step of LEVIES. The test
the_levy_steps_through_its_shares_and_lowers_what_homes_leave_for_land now also saves the game
at the first step, loads it again and holds that the prices open at the same step with the same
readout. The crate's 23 tests pass.

At a94dc3a9 the viewer builds a city in one place, a Session holding the game and every readout
and control over it, by session(root, map), which startup uses and so does the new key O. O
opens target/saved-city.toml in place of the city shown, putting a new resource for each readout
and control, clearing the selection and the vehicle followed and keeping the speed and pause the
viewer had, and the corner says whether it opened. K's message now names O. The test
a_session_opened_on_a_saved_map_holds_the_city_as_it_was_saved steps the levy, develops, charges
the cordon and runs half a second on the starter city, saves it and opens a session on the file,
and holds that the ledger, founding, levy, levy step and cordon step are those saved, and that a
session on a missing file is refused. The crate's 24 tests pass.

At e4d15403 the budget readout gives a line for the ledger's latest eight budget-year closes,
CLOSES_SHOWN a drawing choice, each carried into 2025 dollars and summed, earliest first, with
the years they close, and none before a year has closed. The test
the_readout_gives_the_ledger_s_latest_closes_carried books ten budget years a day at a time and
holds that the line gives years 3 to 10 with each carried balance as it stood. The crate's 25
tests pass.

At 90be4878 Prices::step_permit has the game hold each permit it steps to, and Prices::load opens
the steps of the city as it loads at the permit the game holds, or, when that is none of them,
adds it as a fourth step, the one saved. The test
the_permit_steps_from_the_level_s_through_the_most_and_least_held_and_the_least_stops_growth now
also saves the game at the most any block holds and holds that the prices open again at that
step with three steps, and that saved at a permit of 100 dwellings they open at a fourth step
named the one saved, from which the next step is the level's own, none. The crate's 25 tests
pass.

At bcdfe582 the levy test reads 11.4 thousand 2024 dollars a dwelling at 5%, the value over cost being
the pack's 1.34. The crate's 25 tests pass.

At ffeec9a4 the streets panel prices a build with the building defaults alone and names their
price year, and no longer loads the street costs. The budget test reads a debt limit of 5 budget
years of takings. The crate's 25 tests pass.

At fdbf2d89 the levy test reads 8.3 thousand 2025 dollars a dwelling at 5%, and the development
test reads workers 1.01 times the founding after round 1, which grows only (2, 3) homes, and floor
for work growing within eleven rounds. The crate's 25 tests pass.

At 6f3951ae streets.rs builds by points: "In build mode `X` switches between the lattice and
points: by points a click places a point where the cursor is, snapped across or up from the last
and onto a street within reach, a click on a point placed lets it go, and Enter builds the street
through them by [`Game::build_street`]". Target gains Point, Street and JunctionAt, the forecast
is keyed by a Pick of lattice segments or a street, `snapped` lands a point on a founded line, a
lattice segment built or being built or a stretch of a street by points within reach, and the
readout counts works by points. The test
by_points_a_click_places_a_point_snapped_onto_a_street_and_enter_builds_through_them places two
points snapped onto the founded streets, builds, asks to demolish, and switches the junction off
the lattice. The crate's 26 tests pass.

At 5548ea40 streets.rs snaps a point at any angle: "by points a click places a point where the
cursor is, snapped across or up from the last where within reach of that line, free at any other
angle, and onto a street or junction within reach". `snapped` crosses the nearest founded line,
built segment or stretch of a street by points from the last point where that line lies within
reach of the cursor, projects the cursor onto the nearest otherwise, and lands on a junction
within reach after either, rounding to the millimetre; a street's refusal is read with the game's
StreetLimits. The test holds a point beside the founded street at x = 262 to [262, 230] and
[262, 240] from a last point at [380, 230], a free point at [300, 290] in place, and a point 5 m
from the founded junction at [320, 320] onto it. The crate's 26 tests pass.

At e49c33a7 the cordon outlines each block "from the ground the city reports rather than from
grid coordinates, so a map's blocks at odd angles are drawn as they lie"; a point snaps onto the
city's founded stretches whatever their angle; and the junctions a click may switch are the
city's chosen junctions, "which on a map include the founded ones". The crate's 26 tests pass.

At 8a40ba37 the `N` readout keeps the annoyance beside the heart disease risk, worked out together
when the city's stand changes, and prints a line after the heart disease one: the share of the
dwellings' residents highly annoyed, the number of dwellings it comes to, the share at the
quietest and the loudest home, and the node the curve is read from, "which attributes nothing
below about 50 dB". The test adds that the line names highly annoyed and the Guski node, that
the annoyance kept equals Game::noise_annoyance, and that every street signed 30 km/h lowers
the share. The crate's 26 tests pass.

At 856023b9 the link panel's transformer line reads "transformer: <n> of rating <day>, R …,
hottest spot … °C, aging <rate> …x normal", where <day> is "steady" or "at its peak hour" by the
cycle and <rate> F_AA or F_EQA. The test still holds the degree sign before the aging. The
crate's 26 tests pass.

At 60d4cc01 Budget holds a DebtServiceDefaults, loaded with the rest, and the `M` readout adds a
line after the owed one: "debt service in budget year <n>: <service>, interest <i> and <p> paid
down, <share>% of a levy of <levy>; <rate> per $100 of the taxable base beside Fort Worth's
0.1475 of 0.6725, read around the pack; spending and service together would take <cover> per
$100, the Charter's cap 1.90" once a year has closed, else "debt service: none read until a
budget year closes; Fort Worth's rate is 0.1475 of 0.6725 per $100, read around the pack, the
Charter's cap 1.90". The readout test holds the second form at no budget years. The crate's 26
tests pass.

Re-read at 387c9d91. Budget holds streets: StreetRevenueDefaults, loaded in Budget::load; text
prints, after the carried totals and before the ledger, "streets: {a year carried}, {share}% of a
levy of {levy}, {rate} per $100 of the taxable base beside Fort Worth's PAYGo portion 0.0725 of
0.6725, read around the pack, which would raise {portion} on the city's base; {a lane-mile} a
lane-mile over {lane-miles} lane-miles, beside at most 10.0 a lane-mile if all of the portion went
to streets", from StreetRevenueDefaults::read over game.lane_metres() summed. The readout test
holds the comparators' text. Its 3 readout tests pass in release.

Re-read at 23b9022e. The budget readout's test names the price years 1990, 2002, 2023 and 2025,
2024 being gone with the flat base, and a debt limit of 6 budget years of its takings.
