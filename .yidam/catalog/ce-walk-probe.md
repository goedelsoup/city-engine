---
name: city-engine walk probe
description: An example that runs the starter city's walkers for a stretch of game time and prints how many came and went, how long crossings took, and how many started or ended against their signal.
type: report
location:
  - kind: file
    value: crates/game/examples/walk-probe.rs
---

Run with `cargo run --release -p game --example walk-probe`, read at commit e0e5656. It runs
"the starter city's walkers over its first `minutes` of game time (default 60), on the game's
pedestrian defaults, at the lens's top speed", and calls a crossing late "when it ends after its
green's amber and all-red, when the conflicting traffic is released; walkers and vehicles do not
see each other, so a late walker meets no one." Over 60 minutes it printed: "1452 walkers came
in, 1216 left, 236 on the walkway at the end, 261 at most"; "3786 crossings finished, 95991
walker-seconds waiting at a kerb"; "a crossing takes 16.0 s at the median, 21.5 at the 90th
percentile, 29.3 at the 99th"; "crossings over a minute: 4"; and "stepped off outside WALK: 0;
finished after the conflicting traffic's release: 27; longest crossing 348.9 s".

Before 915a287, when a walker pushed off its way still headed straight for its waypoint, the
same run printed 1430 in, 1109 left and 321 on the walkway, 3704 crossings, a 99th percentile of
40.3 s, 94 late and a longest crossing of 258.5 s. The longest at e0e5656 was walked on
crossing 33, from 778.99 s to 1127.90 s: the walker crossing it stood beside its start kerb, at
about (449.5, 189.1), for minutes, 0.3 to 0.5 m from a walker on the sidewalk heading east at
right angles to it, both moving under 1 m/s and turning back and forth. Before 915a287 the
longest crossing ended the same way, in the middle of the road: at 800 s its walker, heading
north, stood 0.38 m from one heading east, at about (449.8, 200.2). Replayed with those two
alone in an empty crowd on the pack's 1995 set, at the game's step, they crept about 1 m in
10 s. "A probe; output is evidence about the engine, never about cities or crowds."

At c8cbfbc the probe also runs the city without walkers alongside, "how many crossed the end of
a lane, how many of them drove over a crossing in use as they could no longer stop, and their
legs' mean speed, metres over seconds summed", and the share of the time a crossing has anyone on
it. Over 60 minutes the walkers' lines are unchanged, and it printed "share of the time a
crossing is in use: 0.175 at the median, 0.295 at the most, 0.188 over all"; "micro with walkers:
8902 lane ends crossed, 47 over a crossing in use, 2838 legs at 3.33 m/s", "at the end, 162
vehicles on micro, 106 of them standing"; and "micro with none: 9072 lane ends crossed, 0 over a
crossing in use, 2918 legs at 6.17 m/s", "at the end, 82 vehicles on micro, 61 of them standing".
Over 15, 30 and 120 minutes the legs ran at 5.17, 3.68 and 2.88 m/s with walkers, against 6.27,
6.18 and 6.10 without; at 120 minutes 278 vehicles were on micro, 200 standing, against 107 and
81.

Before c8cbfbc's rule, the same probe ran three others on working trees not committed. With the
whole crossing in use while anyone was on it, corner to corner: 26 over a crossing in use and
2691 legs at 2.50 m/s over 60 minutes, falling from 6.82 at 5 minutes, 4.95 at 15 and 3.30 at
30. With only the half someone was on in the road, kerb to the line between the links' lanes:
435 over and 2900 legs at 5.52 m/s. With that half from the corner: 259 over and 2888 legs at
4.46 m/s.

On sim-core at dfcefb5, over 60 minutes: "micro with walkers: 8944 lane ends crossed, 44 over a
crossing in use, 2865 legs at 4.15 m/s", "at the end, 135 vehicles on micro, 91 of them
standing"; "micro with none: 9069 lane ends crossed, 0 over a crossing in use, 2918 legs at 6.19
m/s", "at the end, 82 vehicles on micro, 61 of them standing".

On sim-core at e750323, over 60 minutes: "micro with walkers: 9004 lane ends crossed, 47 over a
crossing in use, 2871 legs at 4.12 m/s", "at the end, 129 vehicles on micro, 86 of them
standing"; "micro with none: 9071 lane ends crossed, 0 over a crossing in use, 2918 legs at 6.15
m/s".

With the two trials of the course rule described in [the turns probe](ce-turns-probe.md),
over 60 minutes: A "micro with walkers: 8832 lane ends crossed, 87 over a crossing in use, 2880
legs at 4.83 m/s", "micro with none: 8957 lane ends crossed, 0 over a crossing in use, 2919 legs
at 6.30 m/s"; B "8833 lane ends crossed, 52 over a crossing in use, 2880 legs at 4.70 m/s",
"9042 lane ends crossed, 0 over a crossing in use, 2911 legs at 6.19 m/s".
On sim-core at 73b90df, with the trial of a lane change asking s0 of room described in
[the close probe](ce-close-probe.md), over 60 minutes: "micro with walkers: 9018 lane ends
crossed, 51 over a crossing in use, 2869 legs at 4.30 m/s", against "9004 lane ends crossed, 47
over a crossing in use, 2871 legs at 4.12 m/s" as committed; "micro with none: 9071 lane ends
crossed, 0 over a crossing in use, 2918 legs at 6.15 m/s" in both.

At 3c136dd the probe takes SEED; seed 1 prints the game's own run, byte for byte. Over 60 minutes
with SEED 1 to 8, "micro with walkers" drove "over a crossing in use" 47, 50, 59, 61, 55, 50, 55
and 65 times, a mean of 55.3, its legs at 4.12, 4.01, 3.96, 3.79, 4.01, 3.85, 4.15 and 3.85 m/s,
and with none at 6.15, 6.08, 6.05, 6.06, 6.07, 6.09, 6.04 and 6.04. With trial A of the course
re-applied uncommitted (see [the turns probe](ce-turns-probe.md)), 87, 80, 88, 89, 82, 86, 83 and
91 over a crossing in use, a mean of 85.8, legs 4.51 to 4.87 m/s; with trial B, 52, 55, 70, 75,
65, 67, 64 and 59, a mean of 63.4, legs 4.45 to 4.79.

At 202555f, by a trial with vehicle-yielding-to-walkers set to own-half, uncommitted, so that a
vehicle holds only for anyone on the half beside its lanes and not for anyone heading for it:
over 60 minutes with SEED 1 to 8, "micro with walkers" drove "over a crossing in use" 266, 261,
259, 264, 292, 267, 273 and 280 times, a mean of 270.3, its legs at 4.91, 4.86, 4.95, 4.94, 4.94,
5.00, 5.03 and 4.83 m/s; on seed 1, 9,023 lane ends crossed against 9,004 by the default, which
gives 47 over a crossing in use and legs at 4.12 m/s on that seed, as at 3c136dd. A crossing in
use under own-half is one with a walker on the half, which the default's count includes. Its
output is evidence about the engine, never about cities or crowds.
