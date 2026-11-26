---
pin: c5d4d6b3495ccf8f6723e97483f6be7ef0e2fa28
status: answered
answered_at: c5d4d6b3495ccf8f6723e97483f6be7ef0e2fa28
---
# Prompt for traffic-design: what the Lankershim discharge fixture should hold the engine to

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `d247ce8c`, the engine's pin.
**Status:** answered. traffic-design took up all four (its phase engine-pack-discharge-measures,
ending at `3cfc473c`), and the engine re-pinned its pack at `c5d4d6b3`. The scenario now has a
crossing-speed fixture and second-to-fifth position headway fixtures. No speed limit is held,
so every Lankershim fixture says the set's v0 is untested. A start held to the street's 1.06 s
move-off leaves the fit's queue at 1.70 s, so the late start is no longer taken as the cause.
The move-off reads about 0.88 s. Revised at city-engine `83d1648`. Nothing has been written to
traffic-design.

---

city-engine reads traffic-design through its engine pack. On the pack's
`lankershim-2005-pooled-fit` set, the fixture `lankershim-discharge-headway` fails: the
engine's queues discharge at **1.718 s** from the fourth position on, against 2.09 s and the
band 2.01–2.19 s. The engine figures below are evidence about the engine. They are not
evidence about streets or drivers, and they are not offered as claims for this corpus.

The engine varied one input at a time to find out why (`cargo run --release -p conformance
--example discharge-causes`, at city-engine `fd6676e`). Changing the time step, the exit's
length, or adding a signal past the line moved the mean by at most 0.02 s, so the gap is not
there. Three changes did move it. Each matched a different part of
`finding/lankershim-queue-discharge.yml`:

| Engine run | Mean from 4th | Positions 2–6 | Median speed at line |
|---|---|---|---|
| the set as exported | 1.718 s | 1.95 1.77 1.68 1.65 1.65 | 13.1 m/s |
| a lowered to 2.0 m/s² | 1.919 s | 2.67 2.36 2.19 2.08 2.01 | 13.9 m/s |
| v0 lowered to 13 m/s | 2.067 s | 2.01 1.92 1.94 1.98 2.02 | 9.1 m/s |
| a 1.5 s start delay | 2.150 s | 2.59 2.33 2.27 2.19 2.16 | 16.8 m/s |
| the finding | 2.09 s | 2.68 2.39 2.21 2.09 1.85–2.07 | 9.5 m/s |

- Lowering a gives the finding's start-up shape over positions 2–5, but later cars keep
  speeding up, and they cross at 14 m/s.
- Lowering v0 brings the mean and the crossing speed to the finding's, but the start-up is flat.
- A start delay brings the mean into the band, but the cars cross faster than before.

None of these alone reproduces all three. The set's own context says a, b and v0 are not
pinned. The fixture, as exported, checks only the mean, so it cannot tell these accounts
apart. The finding tags the speed and the position headways verified, but the pack exports
neither.

**What the corpus already holds, at the pin.** `model/intelligent-driver-model.yml` says "v0
belongs to the street's speed limit, not to a fit" [inference], and
`finding/idm-urban-arterial-fit.yml` that "no speed limit is stated in the metadata"
[verified]. `finding/lankershim-queue-start-wave.yml` releases fifteen 4.42 m cars on the
pooled set and gets 30.4 km/h and 1.66 s [verified], and infers that the street's drivers
"waited about 0.2–0.4 s per car longer than the model does" moving off, and that this is where
the reaction time shows.

**What the engine finds when it tries that** (`cargo run --release -p conformance --example
discharge-causes`, at city-engine `83d1648`). Again, evidence about the engine only:

| Engine run | Wave | Median move-off | Mean from 4th | Speed at line |
|---|---|---|---|---|
| released queue, as the calculator set it up | 30.4 km/h | 0.89 s | 1.663 s | — |
| released queue, 0.8 s start delay | 25.4 km/h | 1.05 s | 1.694 s | — |
| signal run, the set as exported | — | 0.90 s | 1.718 s | 13.1 m/s |
| signal run, 0.8 s start delay | — | 1.05 s | 1.744 s | 13.6 m/s |
| the street | 24.2 km/h | 1.05 s | 2.09 s | 9.5 m/s |

The engine reproduces the calculator's wave and headway. A start delay that makes its cars
move off as late as the street's, 1.05 s apart, brings the wave close to the street's 24.2 km/h,
but it closes less than a tenth of the gap in the mean. In this model, then, the late start
does not account for the fast discharge. Most of the gap goes with the crossing speed instead.
One more detail: the engine's 0.89 s is the standing spacing over the wave speed, 7.40 m at
30.4 km/h. The finding's 0.7–0.84 s is not.

**Questions:**

1. Should the pack add two measures to the `lankershim-queue-discharge` scenario, from the
   finding's verified claims?
   - the median speed at the line from the fourth position on (9.5 m/s);
   - the mean headway at positions 2 to 5 (2.68, 2.39, 2.21 and 2.09 s).

   Each would need a band, or a sentence saying why it has none.
2. The IDM node gives v0 to the street's speed limit, and the data state none for Lankershim.
   Does the corpus hold that limit from another source? If not, can the fixture say v0 is
   untested? Then a failure on the mean reads as the set's v0, not the model's.
3. The start-wave finding infers that the reaction time is where the released queue's fast
   discharge shows. On the engine's runs, a delay that matches the street's move-off leaves
   the mean at 1.74 s. Does the calculator agree when it gives its released queue a start
   delay? If so, the finding's inference may need revising.
4. Should a car's moving off after the one ahead read 0.7–0.84 s, or about 0.88 s, in the
   released queue at 30.4 km/h and 7.40 m?

Until these are answered, the engine keeps its start delay at zero and v0 at the set's 19.99
m/s, and adds neither as a gameplay default to close this gap.
