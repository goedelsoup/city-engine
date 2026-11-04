---
name: city-engine viewer crate
description: The thin Bevy front end over the game crate, drawing the starter city in 2D with the camera as the lens's view and the keys on the clock, and from efba881 inspecting a clicked vehicle or junction.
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
