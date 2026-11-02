---
name: city-engine gaps-let-go probe
description: An example that puts each step micro names a left-turner waiting to give way in the permissive part of its green, on links from a gate and between signals, by what holds it — the turn headway, an oncoming vehicle within the critical gap, the spell's end, or a gap let go by hindsight — over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/gaps-let-go-probe.rs
---

# city-engine gaps-let-go probe

`crates/game/examples/gaps-let-go-probe.rs`, in its own words: "What holds micro's left-turners named as waiting to give way in the permissive part of their green, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. A left turn is permissive as the permissive-gap probe has it, and its oncoming vehicles are those of the movements it gives way to, by meso's, counted as they cross on to the link they go to. Micro's log names a vehicle waiting to give way as the step begins; each step a left-turner is named in the permissive part is put, in turn: within a turn headway of the last left-turner to cross from its link, by the step's start; or else, from when it would have reached the line at the soonest from where it stood as the step began, as micro's drivers reckon their own arrival with the run's IDM set: with an oncoming vehicle crossing within the critical gap of that, the stream too close; with none crossing before the permissive spell ends, the spell ending within the critical gap or after it; or with the next oncoming vehicle crossing at or beyond the critical gap, a gap it let go by hindsight. Micro's drivers judge by when the first vehicle bound across would reach the point at the soonest it could, which the next to cross need not be. Steps a left-turner is named outside the permissive part while its line is green are counted too, and how many of its steps named in the permissive part find it below 2 m/s. It prints, for each seed and on the mean over them, by the kind of link, each green's permissive seconds and left-turners sent on in them, its seconds with one named waiting by what holds it, its mean soonest reach of the line where not within a turn headway, the mean lag of the gaps let go beyond it, the share of those seconds below 2 m/s, and its seconds named waiting outside the permissive part. A probe; output is evidence about the engine, never about cities."

At a6fb7f5 (bf8ee8b, its output the same), over 60 minutes and route seeds 1 to 8, means over the seeds, in each green of a left turn's line; every green's permissive part lasts 29.63 s, and micro sends on 0.748 left-turners in it from a gate and 0.482 between signals. Seconds a green with a left-turner named waiting in the permissive part, by what holds it:

| | named waiting | within a turn headway | stream too close | spell ending within the critical gap | spell ending after it | a gap let go |
|---|---|---|---|---|---|---|
| from a gate | 9.86 | 0.31 | 7.34 | 0.12 | 0.69 | 1.40 |
| between signals | 8.46 | 0.22 | 5.59 | 0.06 | 0.75 | 1.84 |

| | soonest reach of the line, s | gaps let go, lag beyond it, s | share of named seconds below 2 m/s | named waiting outside the permissive part, s |
|---|---|---|---|---|
| from a gate | 2.48 | 8.16 | 0.524 | 2.62 |
| between signals | 2.58 | 8.76 | 0.458 | 0.61 |

Seed ranges between signals: named waiting 8.08–9.20, stream too close 5.25–6.06, spell ending after the critical gap 0.52–0.92, a gap let go 1.69–2.02, share below 2 m/s 0.438–0.496. From a gate, a gap let go 1.18–1.65.

Its output is evidence about the engine, never about cities.
