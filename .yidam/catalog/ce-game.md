---
name: city-engine game crate
description: The headless game loop — a clock over sim-core's fixed micro steps, and the starter city it runs.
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
