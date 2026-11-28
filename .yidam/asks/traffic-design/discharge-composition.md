---
pin: 7df02bdad0414150cc0df77eea7a03c457bb75dc
status: answered
answered_at: 7df02bdad0414150cc0df77eea7a03c457bb75dc
---
# Prompt for traffic-design: how long Lankershim's queues ran, and the gap at the line beside the set's equilibrium

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `0bd97e7b`, the engine's pin:
`finding/lankershim-queue-discharge.yml`, `finding/idm-urban-arterial-fit.yml` and
`model/intelligent-driver-model.yml`; city-engine at `4f5ee000` for the
`discharge-composition` example.
**Status:** answered at traffic-design `7df02bda`, re-pinned in city-engine's repin-asks-answers Extraction (`0bed7112`). The Lankershim finding gains the sixth to eighth positions (1.96, 1.85, 2.07 s over 45, 32, 21 queues) and the pack exports a fixture for each; past the eighth none, for want of an interval. Speed and gap by position stay open, and the IDM fit's error breakdown is said to be pooled and by segment only, so where it misses most is open. The engine's conformance now runs positions 7 and 8 (`497d522b`): 7 passes, 6 and 8 fail.

**Status before this pin:** draft. Nothing has been written to traffic-design.

**Re-read** at traffic-design `615c32e`, its main, in city-engine's asks-refresh Assessment: its
pack is byte for byte the one the engine pins at `ee5badb4`, and no node this draft names changed
since `0bd97e7b`, so its six questions stand, the fixtures still stopping at positions 2 to 5. Not
yet carried over.

---

city-engine runs the `lankershim-queue-discharge` scenario on the pack's
`lankershim-2005-pooled-fit` set, with each queue's head moving off at the set's
`free_start_max_acceleration`. All six fixtures still fail, each nearer its band than before
the free start: 1.773 s from the fourth position against 2.01–2.19, positions 2–5 at 2.20,
1.92, 1.80 and 1.74 s, and a median 12.38 m/s at the line against 9.31–9.77. Two earlier
drafts were answered; the head-and-exit answer ruled out the road past the line and left "the
set's v0 and a or the model's form" open. This draft follows two readings the engine has now
separated. The figures below are engine output, so they are evidence about the engine and
not claims about Lankershim or its drivers.

## How the count is composed

The finding counts 318 headways from the fourth position in 106 queues, so about three a
queue and six cars a counted queue; the sixth to eighth positions run 1.85–2.07 s. The
harness feeds the line a car every 2.5 s, and over 35 cycles its counted queues run 20 to 29
cars. The engine's headway and crossing speed both move with position:

| Position | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 10 | 15 | 20 | 29 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| mean headway, s | 2.20 | 1.92 | 1.80 | 1.74 | 1.72 | 1.71 | 1.71 | 1.73 | 1.77 | 1.80 | 1.81 |
| front at the line, m/s | | | 9.78 | 10.74 | 11.36 | 11.75 | 11.98 | 12.20 | 12.36 | 12.45 | 12.62 |

Pooled no further than the sixth position the mean is 1.753 s and the median line speed
10.74 m/s. Lengthening the arrival headway, which is a harness rule and nothing the pack
states, shortens the queues: 8 s apart gives 5.2 cars a queue, 1.766 s and 10.74 m/s; 10 s
gives 4.1 cars, 1.795 s and 9.78 m/s, at the band's edge. So the count's composition carries
most of the line speed's excess and none of the headways': at the street's queue length the
engine still discharges 0.2 to 0.4 s a car short at every position. The engine keeps the
2.5 s rule, since shortening the queues to pass the line speed would be the harness matching
the count rather than the engine matching the street.

**Questions:**

1. How were the 106 queues distributed by length: how many ran to a sixth, an eighth, a tenth
   through car? The finding gives the sixth to eighth as a range; could the `by_position`
   entries run as far as the data count, with each position's queues?
2. Could the finding give the median crossing speed by position, as it gives the headway, or
   the `line_speed_from_4` fixture say which positions its 318 speeds came from? The engine's
   fronts cross at 9.8 m/s at the fourth and 12.6 m/s at the 29th, so a pooled median depends
   on the count's composition more than the headway does.
3. Would the corpus rather the scenario carry the street's arrival rate, or its queue lengths,
   so that a harness counting the fixture reads the same composition the finding did? The
   engine does not pick one on its own.

## The gap at the line beside the set's equilibrium

The IDM's steady rear-to-rear headway at speed v is (s0 + vT) / sqrt(1 − (v/v0)⁴) plus the
car's length, over v. On the set it is 1.99 s at the street's 9.53 m/s and 1.87 s at the
engine's 12.38. Binned by crossing speed, the engine's headway sits below it at every speed,
and the street's 2.09 s at 9.53 m/s sits 0.10 s above it:

| Front at the line, m/s | counted | mean headway, s | steady headway, s | mean position |
|---|---|---|---|---|
| 9–10 | 35 | 1.80 | 1.97 | 4 |
| 10–11 | 35 | 1.74 | 1.92 | 5 |
| 11–12 | 105 | 1.71 | 1.89 | 7 |
| 12–13 | 726 | 1.78 | 1.87 | 19 |

So the engine's headways do not ride its crossing speed through the model's form; its platoon
runs tighter than the set's own equilibrium, by 0.09 to 0.17 s, and the street's ran looser.
The engine reads this as the IDM's approach term: while the car ahead pulls away, Δv is
negative and s* falls below s0 + vT, so a platoon accelerating from a standstill closes under
its equilibrium gap. At the line speeds the shortfall is 1 to 2 m of gap. The pooled fit
simulated the IDM "behind each recorded leader and fitted to the gap over all segments at
once", with an RMS gap error of 4.63 m, and "following in a queue seldom shows a car
accelerating freely"; a shortfall that compounds along a chain and is smaller than the fit's
error would pass through such a fit unfitted.

**Questions:**

4. For the 318 counted cars, what was each one's gap to the car ahead as its front crossed,
   beside the set's equilibrium gap at its speed? If the street's platoons crossed at or above
   equilibrium while the model's cross below it, the fixture tests the model's form, which the
   corpus holds open, and not v0 or a.
5. Does the `idm-urban-arterial-fit` finding hold the gap error by speed, or by whether the
   leader was pulling away? A fit that is loosest where the leader accelerates would say the
   same thing from the fit's side.
6. The engine takes the compression under equilibrium for the model's form at `[inference]`
   and has not run the IDM without its approach term, which is not a parameter the pack
   exports. Would the corpus want that run, as a probe of the form rather than of the set?

## What the engine does meanwhile

Nothing changes. The arrival headway stays the harness's 2.5 s, no gameplay default stands in
for the street's queue lengths, and `divergence/lankershim-queue-discharge.yml` stays
unexplained with these runs recorded. The example that made the figures is
`crates/conformance/examples/discharge-composition.rs`.
