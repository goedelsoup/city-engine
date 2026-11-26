---
pin: b3f596a79646162240b39dd4e53bba835047015e
status: answered
answered_at: b3f596a79646162240b39dd4e53bba835047015e
---
# Prompt for traffic-design: the queue head's start, and the road past Lankershim's lines

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `b06775a9`, the engine's pin:
`finding/lankershim-queue-discharge.yml`, `finding/idm-red-light-start-stop.yml`,
`finding/idm-urban-arterial-fit.yml`, `finding/lankershim-signal-cycle.yml` and
`model/intelligent-driver-model.yml`; city-engine at `c052127` for the `discharge-causes`
example.
**Status:** answered at traffic-design `b3f596a7`, the engine's re-pin. The pooled set now
carries `free_start_max_acceleration`, the 1.90 m/s² fitted to free starts, "for a car with
no one ahead" (1). traffic-design's calculator, its head at 1.90 and the rest at 3.814, gives
second to sixth headways of 2.37, 1.97, 1.81, 1.73 and 1.69 s and 1.71 s from the fourth, as
the engine's released queue did (2). The next line lies 208 m past northbound 2, the busiest,
and its green onset falls 56.4 s of the cycle later; 57 of that line's 58 heads reached the next
line without standing (3). As its front crossed, 47 of the 106 heads had no vehicle within 60 m
ahead, so "the 9.5 m/s crossing speed is the queue's own, not a hold-up beyond it", at
`[inference]` (4). The scenario carries the 100.5 s cycle, which the harness reads from
`5b73837` (5). What sets the discharge, the set's v0 and a or the model's form, stays `[open]`.
From city-engine `d547824` each queue's head moves off with the free-start a until a vehicle
comes within 60 m ahead; position 2 rises from 1.95 to 2.20 s and the mean from the fourth from
1.754 to 1.773 s, and all six fixtures still fail. Nothing has been written to traffic-design.

---

city-engine runs the `lankershim-queue-discharge` scenario on the pack's
`lankershim-2005-pooled-fit` set. All six of its fixtures fail, and all in one direction: the
engine's queues discharge too fast. An earlier draft, `traffic-design-discharge-shape.md`, was
answered at `c5d4d6b3`. Every Lankershim fixture now says "A failure may be the set's v0 or a,
not the model". This draft follows that answer up with three more things the engine has run.
The figures below are engine output, so they are evidence about the engine. They are not
claims about Lankershim or its drivers.

| | Mean from 4th | Positions 2–5 | Speed at line |
|---|---|---|---|
| the street (the fixtures' bands) | 2.01–2.19 s | 2.37–3.12, 2.08–2.93, 2.05–2.40, 1.94–2.26 s | 9.31–9.77 m/s |
| the engine, the set as exported | 1.718 s | 1.95, 1.77, 1.68, 1.65 s | 13.0 m/s |

## The head's start

`finding/idm-red-light-start-stop.yml` times each start from a standstill to 8 m/s. It calls a
start free when no vehicle is within 60 m ahead throughout it, "as for the first car at a red
light or on the green". Free starts have a median mean acceleration of 1.78 m/s² (1.33–2.67 from
the 10th to the 90th percentile). Fitted alone, the IDM's free-road start takes a median a of
1.90 m/s². The model node reads a street at "about 2 for the first car away and 2.5–4 behind
it".

The pooled set's a, 3.814 m/s², was fitted to following. The engine gives it to every car,
the head of each queue included. Timed the same way on the signal run, the heads start much
harder than the street's free starts:

| Engine run | Free starts (the heads) | Led starts |
|---|---|---|
| the set as exported | 3.72 m/s² | 1.02 (0.69–1.82), 1,624 starts |
| a 2.5 m/s² | 2.46 | 0.88 (0.70–1.25) |
| a 2.0 m/s² | 1.98 | 0.89 (0.86–1.13) |
| the street | 1.78 (1.33–2.67), 240 starts | 1.60 (0.94–2.29), 1,341 starts |

Every head starts alike, because the run's arrivals are regular. Lowering a for every car
puts positions 2–5 in their bands at 2.0 m/s² (2.67, 2.36, 2.19, 2.08 s), but that is below the
node's 2.5–4 for the cars behind the head. At 2.5, the low end of that range, only positions 2
and 3 pass.

The engine's signal run cannot give the head a different a from the cars behind it, so the
engine tried the split on the released queue its probe shares with traffic-design's calculator:
fifteen 4.42 m cars, δ 4, 0.01 s steps. The head takes the free-start fit's 1.90 and the rest
take the set's 3.814:

| Released queue | Wave | Move-off | Mean from 4th | Positions 2–6 |
|---|---|---|---|---|
| every car at 3.814 | 30.4 km/h | 0.89 s | 1.663 s | 2.04, 1.78, 1.67, 1.63, 1.61 s |
| head at 1.90, the rest at 3.814 | 29.2 km/h | 0.92 s | 1.710 s | 2.36, 1.97, 1.81, 1.73, 1.69 s |

A gentler head lengthens the second car's headway to about the bottom of its band, and the
later positions by less. It leaves the mean near 1.71 s. On these runs, then, the head's start
accounts for part of position 2 and little of the rest.

The engine's led starts reach 8 m/s more slowly than the street's (a median 1.02 m/s² against
1.60), even though its queues discharge faster. Its led starts include every stop and go in
the queue behind the line, as the street's do. But its arrivals are regular and its exit is
clear, so the two sets of starts need not be alike.

**Questions:**

1. Could the pack export the free-start fit, a median a of 1.90 m/s² over 240 free starts,
   beside the pooled set? Or could the set say that its a was fitted to following and is not
   for a car with no one ahead? Either would let an engine give the head of a queue its own a
   from the corpus, not from a guess.
2. Does traffic-design's calculator get the same result when its released queue's head takes
   1.90 and the rest 3.814: position 2 near 2.36 s, and the mean from the fourth near 1.71 s?

## The road past the line

The finding says "The traffic is "primarily congested", per the dataset's metadata, though cars
held up past the line are dropped", and the fixtures' notes say a scenario with a clear exit
may give a higher speed for that reason alone. The engine's harness gives the run a clear
300 m exit and a 60 s cycle, because the scenario states neither. The engine tried three
changes:

| Engine run | Mean from 4th | Positions 2–6 | Speed at line |
|---|---|---|---|
| a signal 50 m past the line, 10 s offset | 2.127 s | 2.08, 2.11, 2.41, 2.93, 3.26 s | 9.9 m/s |
| a signal 100 m past the line, 10 s offset | 1.851 s | 1.98, 1.81, 1.78, 1.83, 1.92 s | 11.0 m/s |
| a signal 100 m past the line, 20 s offset | 2.667 s | 1.98, 1.81, 1.78, 1.83, 1.92 s | 7.6 m/s |
| a 100 s cycle, 50 s green | 1.754 s | 1.95, 1.77, 1.68, 1.65, 1.65 s | 12.9 m/s |

The 100 s cycle is the one `finding/lankershim-signal-cycle.yml` reads from the heads'
move-offs, and it changes almost nothing. A signal past the line moves the crossing speed into
or below the street's, depending on where it stands and when it turns green. But it lengthens
the later headways, and the street's shorten with position. So traffic past the line could
account for the crossing speed and not for the start-up. Choosing the signal's place and
offset to match the street would be a fit, so the engine has not done it.

**Questions:**

3. Does the corpus hold, or could the NGSIM data give, the distance from each counted line to
   the next intersection's line downstream, and the offset between their greens? Northbound
   into intersection 2 is the line with 58 of the 106 queues.
4. Could the queue_discharge block say what lay past the line as each counted car crossed it?
   For example, the share of crossings with a vehicle within some distance ahead, or the
   speed of the car ahead. A scenario could then state its exit from the data, and the harness
   would not have to choose one.
5. Could the scenario carry the street's cycle, about 100 s, as a parameter? On the engine's
   runs it matters little, but the harness now picks 60 s with no source.

Until these are answered, the engine keeps the harness's clear 300 m exit and 60 s cycle, gives
every car the set's a, and adds no gameplay default to close the gap.
