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
