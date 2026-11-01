---
name: city-engine held probe
description: An example that runs the starter city with its walkers beside the same city without them, and splits the time micro's vehicles are held for walkers, and stand, by movement, by what they stand for and by lane.
type: report
location:
  - kind: file
    value: crates/game/examples/held-probe.rs
---

Run with `cargo run --release -p game --example held-probe`, read at commit 7ab8fb0. It runs
"Which of the starter city's micro vehicles its walkers hold, over its first `minutes` of game
time (default 60)". A vehicle is held "while micro finds it stopping at its lane's end for a
crossing in use, with no leader before it and its line, if any, green; it is queued behind a
held vehicle while it stands on the same lane further back." Movement is "right, left or
through by the turn from its lane's link to the next lane's on its route, or leaving where its
route ends there. A vehicle stands below 0.1 m/s." Standing is split "by what it stands for:
walkers, held or queued behind a held vehicle; a line that is not green, at it or queued on its
lane; or neither, which is a queue moving off, a turn giving way, or a queue backed up from the
next link." "A probe; output is evidence about the engine, never about cities."

Over 60 minutes it printed, in vehicle-seconds as right / through / left / leaving = total:

- "held for walkers: 14688 / 425 / 1189 / 0 = 16302", micro's log 16302; "of it standing:
  12830 / 224 / 413 / 0 = 13468"; "of it in the link's first lane: 14688 / 158 / 0 / 0 = 14847".
- "standing behind a held vehicle, by its own movement: 27756 / 16929 / 387 / 0 = 45072"; "by
  the held vehicle's movement: 43622 / 1063 / 387 / 0 = 45072".
- With walkers, standing "for walkers: 40586 / 17153 / 800 / 0 = 58539", 57485 of it in the
  link's first lane; "for a line not green: 128675 / 107448 / 45747 / 0 = 281869", "of it in the
  link's first lane: 126706 / 74482 / 0 / 0 = 201188"; "for neither: 9097 / 7455 / 6146 / 0 =
  22698", 16188 in the first lane.
- With none, standing "for a line not green: 50963 / 60274 / 25566 / 0 = 136803", "of it in the
  link's first lane: 50639 / 27069 / 27 / 0 = 77735"; "for neither: 1070 / 1067 / 824 / 0 =
  2961", 1801 in the first lane.

At 9418a58 the probe also gives, for both games, "the vehicles that crossed the end of a
left-turn lane, by when in the cycle: on the arrow, on the permissive green after it, or on
amber or red", and the vehicle-seconds vehicles "waited at their lane's end to give way, by
movement, split by whether a crossing in use would hold them there too, which a vehicle giving
way does not ask. Only left-turn lanes give way, and a vehicle bound for an empty one waits at
its end from the lane before, so is counted by its movement there, through." Over 60 minutes,
its other lines unchanged, it printed "vehicles crossing the end of a left-turn lane, on the
arrow / on the permissive green / on amber or red: with walkers 1979 / 651 / 75, with none 1697
/ 1004 / 57". Giving way with walkers: "with no walker to hold it: 0 / 437 / 4717 / 0 = 5154",
"with a crossing in use that would hold it too: 0 / 822 / 6536 / 0 = 7358"; with none: "with
no walker to hold it: 0 / 1236 / 6401 / 0 = 7637", and 0 with a crossing in use.

At 0422764 the probe counts a vehicle standing behind a held one again "if a lane beside it
leads to its route's next lane, as micro moves no vehicle farther off course". Over 60 minutes,
its other lines unchanged, it printed "of it with a lane beside that leads where its route goes
next: 75 / 0 / 0 / 0 = 75".

At 9aca85f, on sim-core at dfcefb5, the probe asks instead whether "a lane beside the vehicle's
on its link leads on to the link its route takes next". Over 60 minutes it printed: "vehicles
crossing the end of a left-turn lane, on the arrow / on the permissive green / on amber or red:
with walkers 1912 / 717 / 91, with none 1692 / 1004 / 54"; "held for walkers: 14922 / 482 /
1486 / 0 = 16890"; "standing behind a held vehicle, by its own movement: 23210 / 6790 / 478 / 0
= 30478", "of it with a lane beside that leads to the link its route takes next: 25 / 6790 / 0
/ 0 = 6815". Standing with walkers "for walkers: 36453 / 7090 / 1042 / 0 = 44585"; "for a line
not green: 101247 / 69792 / 41523 / 0 = 212562", "of it in the link's first lane: 100001 /
33733 / 11 / 0 = 133746"; "for neither: 4006 / 1814 / 5203 / 0 = 11023". With none, "for a line
not green: 50882 / 60170 / 25584 / 0 = 136637", "of it in the link's first lane: 50562 / 23085
/ 105 / 0 = 73752"; "for neither: 983 / 704 / 767 / 0 = 2454". Giving way with walkers: "with
no walker to hold it: 0 / 385 / 4534 / 0 = 4918", "with a crossing in use that would hold it
too: 0 / 843 / 6325 / 0 = 7168"; with none, "0 / 1100 / 6134 / 0 = 7234".

At 9aca85f, on sim-core at e750323, over 60 minutes: "held for walkers: 14958 / 489 / 1491 / 0 =
16938"; "standing behind a held vehicle, by its own movement: 23856 / 6538 / 424 / 0 = 30818";
standing with walkers "for walkers: 37174 / 6861 / 934 / 0 = 44969", "for a line not green:
101830 / 69390 / 41859 / 0 = 213079", "of it in the link's first lane: 100689 / 33171 / 0 / 0 =
133860", "for neither: 4039 / 1735 / 5438 / 0 = 11212"; with none "for a line not green: 50928 /
60157 / 25528 / 0 = 136613", "for neither: 985 / 707 / 784 / 0 = 2476".

At 3370a17, on sim-core at 5233803, the probe splits "of it with a lane beside that leads to the
link its route takes next: 25 / 6538 / 0 / 0 = 6563" by micro's kept_lanes, over 60 minutes:
"kept by nothing: not weighed, or just moved there: 0 / 6074 / 0 / 0 = 6074", "kept by no room:
25 / 413 / 0 / 0 = 438", "kept by the new follower's braking: 0 / 24 / 0 / 0 = 24", "kept by
incentive not above 0: 0 / 28 / 0 / 0 = 28", and none by a neighbour having moved, its own
braking or braking across the junction; "of it not weighed, that lane leading onto none that
goes on to the link after, by the movement at the junction after: 6042 / 0 / 32 / 0 = 6074".

At 3370a17, with the two trials of the course rule described in
[the turns probe](ce-turns-probe.md), over 60 minutes: "standing behind a held vehicle, by its
own movement: 19080 / 782 / 464 / 0 = 20326" for A and "21683 / 413 / 440 / 0 = 22536" for B,
against "23856 / 6538 / 424 / 0 = 30818"; not weighed "0 / 1 / 0 / 0 = 1" and "0 / 91 / 0 / 0 = 91";
kept by no room "11 / 662 / 0 / 0 = 673" and "0 / 262 / 0 / 0 = 262".
On sim-core at 73b90df, with the trial of a lane change asking s0 of room described in
[the close probe](ce-close-probe.md), over 60 minutes: "standing behind a held vehicle, by its
own movement: 21906 / 5416 / 429 / 0 = 27752", against "23856 / 6538 / 424 / 0 = 30818".

At 3c136dd the probe takes SEED; seed 1 prints the game's own run, byte for byte. Over 60 minutes
with SEED 1 to 8, "held for walkers" totalled 16938, 17012, 17041, 17012, 17077, 16997, 16829 and
17284, and "standing behind a held vehicle, by its own movement" through 6538, 6293, 6390, 8098,
6527, 7953, 5559 and 7286, a mean of 6831. With trial A of the course re-applied uncommitted
(see [the turns probe](ce-turns-probe.md)), that through was 782, 540, 480, 1310, 646, 549, 655
and 922, a mean of 735; with trial B, 413, 634, 811, 810, 763, 485, 611 and 1002, a mean of 691.

At a0b73b3, over 60 minutes on the game's defaults, as at 3c136dd on the game's seed: held for
walkers 16938 vehicle-seconds; standing behind a held vehicle, by its own movement, right 23856,
through 6538, left 424. Standing on micro with walkers, right / through / left: for walkers
37174 / 6861 / 934, for a line not green 101830 / 69390 / 41859, of it in the link's first lane
100689 / 33171 / 0, for neither 4039 / 1735 / 5438; with none, for a line not green 50928 /
60157 / 25528, of it in the first lane 50607 / 22919 / 0, for neither 985 / 707 / 784. Its
output is evidence about the engine, never about cities.
