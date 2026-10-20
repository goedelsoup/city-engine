# Prompt for traffic-design: what the Lankershim discharge fixture should hold the engine to

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `d247ce8c`, the engine's pin.
**Status:** draft, not yet carried over.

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

**Questions:**

1. Should the pack add two measures to the `lankershim-queue-discharge` scenario, from the
   finding's verified claims?
   - the median speed at the line from the fourth position on (9.5 m/s);
   - the mean headway at positions 2 to 5 (2.68, 2.39, 2.21 and 2.09 s).

   Each would need a band, or a sentence saying why it has none.
2. The set was fitted to gaps from a city start, and v0 is not pinned. Does the corpus hold
   anything about what v0 means for a queue on that street? If not, should it say this is
   `[open]`?
3. The finding says the start-up lost time cannot be read from the data. Does the corpus hold
   a reaction time for drivers moving off in a queue? If not, the engine will keep its start
   delay at zero and will not add it as a gameplay default to close this gap.
