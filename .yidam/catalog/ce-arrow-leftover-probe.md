---
name: city-engine arrow-leftover probe
description: An example that follows each left turn's cycle on links from a gate and between signals from its arrow's start to its red's, counting micro's left-bound vehicles on the link as the arrow begins, those sent on in it, and those left as it ends by distance and what they were doing, with what then becomes of them, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/arrow-leftover-probe.rs
---

# city-engine arrow-leftover probe

`crates/game/examples/arrow-leftover-probe.rs`, in its own words: "Where micro's left-turners are that its arrow leaves unsent, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn's parts are as the left-when probe has them: the arrow while its own line is green and no line of the movements it gives way to, by meso's, is green or amber; permissive while its own line is green and one of them is; amber while its own line is amber; and red while it is red. Micro's vehicles on the link bound for the link the left turn goes to, as its route has it, are read on the lens's step a part begins, and each left turn's cycle is followed from its arrow's start to its red's, only cycles followed through counted. Of those on the link as the arrow begins, the ones sent on in it, missing the turn in it, left on the link bound for it as it ends, and gone from the lens are counted, one crossing on the step the arrow ends counted as going in it. As the arrow ends, those left are each named, as the left-behind probe names them, by their distance from their lane's end, within 20 m, 20 to 60 m, 60 to 100 m, or farther; and by what they were doing: on a lane that does not lead on to it; moving, at or above 0.1 m/s; or standing behind a vehicle bound elsewhere, behind one bound for the left turn, or with none ahead on its lane. Each of them is then followed: sent on in the permissive part or on amber, missing the turn, or still on the link bound for it as the red begins. Micro's vehicles bound for it that came on to the link in the arrow are counted as it ends, as are meso's vehicles of the left movement on the link and in its last cell as meso steps out of the arrow; and the arrow's seconds with either of the left turn's crossings in use on micro, the one over its link's end or over the start of the link it goes to. It prints, for each seed and on the mean over them, by the kind of link, each cycle's vehicles on the link as the arrow began and what became of them in it, the arrow's leftovers by distance and what they were doing, what became of them, those come on in it, meso's, and the arrow's seconds with a crossing in use. A probe; output is evidence about the engine, never about cities."

At ab0541c, over 60 minutes and route seeds 1 to 8, means over the seeds, each cycle followed (474 from a gate, 948 between signals): micro's left-bound vehicles on the link as the arrow began, of them sent on in it, missing the turn in it, left as it ended and gone from the lens; micro's come on in the arrow and left as it ended; meso's left-movement vehicles on the link and in its last cell as it ended; and the arrow's seconds with a crossing of the left turn in use on micro:

| link kind | on as it began | sent in it | missing | left | gone | come on and left | meso left | meso last cell | crossing in use, s of 13.95 |
|---|---|---|---|---|---|---|---|---|---|
| from a gate | 2.244 | 2.018 | 0.000 | 0.226 | 0.000 | 0.408 | 0.356 | 0.067 | 0.41 |
| between signals | 2.332 | 1.923 | 0.000 | 0.409 | 0.000 | 0.000 | 0.090 | 0.023 | 0.12 |

Those left as the arrow ended, by distance from their lane's end and what they were doing, each cycle; no cell standing behind a vehicle bound elsewhere is above zero:

| link kind | distance | on a lane not leading on | moving | standing behind one bound for it | standing, none ahead |
|---|---|---|---|---|---|
| from a gate | within 20 m | 0.000 | 0.097 | 0.019 | 0.022 |
| from a gate | 20–60 m | 0.000 | 0.049 | 0.012 | 0.000 |
| from a gate | 60–100 m | 0.000 | 0.018 | 0.002 | 0.000 |
| from a gate | farther | 0.000 | 0.006 | 0.002 | 0.000 |
| between signals | within 20 m | 0.066 | 0.168 | 0.017 | 0.016 |
| between signals | 20–60 m | 0.010 | 0.080 | 0.018 | 0.000 |
| between signals | 60–100 m | 0.000 | 0.021 | 0.009 | 0.000 |
| between signals | farther | 0.000 | 0.004 | 0.001 | 0.000 |

What became of those left, each cycle: from a gate 0.107 sent on in the permissive part, 0.008 on amber, none missing the turn, 0.111 still on the link bound for it as the red began; between signals 0.100, 0.009, 0.071 missing the turn, and 0.228.

Seed ranges: left as the arrow ended 0.150–0.327 from a gate and 0.310–0.464 between signals; of them moving 0.106–0.256 and 0.201–0.315; on a lane not leading on, between signals, 0.051–0.095; still bound as the red began 0.055–0.194 and 0.166–0.268; missing the turn, between signals, 0.045–0.088. Micro's sent on in the arrow ranged 1.926–2.108 from a gate and 1.879–1.996 between signals. The crossing figures and meso's are the same on every seed.

Its output is evidence about the engine, never about cities.
