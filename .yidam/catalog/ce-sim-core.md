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
