---
pin: b3f596a79646162240b39dd4e53bba835047015e
status: answered
answered_at: b3f596a79646162240b39dd4e53bba835047015e
---
# Prompt for traffic-design: three units the engine schema now lists

**For:** a session working in traffic-design. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** traffic-design at `b06775a9`, the engine's pin, and its main at `125e94bd`;
city-engine at `404a39b` for the `onramp` kind, `94f67fe` for the keep-right probe and
`6ecf6d5` for the merge and arrivals probes, `5b66867` for the diagnostic of who changes
lane, `552bd7f` for the probes of the IDM's unstated details, `596dd41` for the probes
of the update, `4b7027c` for the run's independent build, and `8556620` for its detector
readings of density.
`.yidam/capabilities/engine-pack.py`'s MOBIL omission reads the same at both.
**Status:** answered at traffic-design `b3f596a7`, the engine's re-pin. The pack maps `m⁻¹`
to `1/m` and exports the pooled Zgonnikov b_d and the optimal-velocity C; the typical driver's
b_d stays out, failing the span reach as its b_T does (1). The two MOBIL fixtures are exported
in `1/(h*km)` on two scenarios of kind `onramp`, the inflows per main lane and the ramp's in all
(2, 3), and both run from the re-pin. The finding says no least time between one vehicle's
changes and no delay before a change takes effect is stated, and that ∆a_th is the only inertia
named (4). δ is 4, written into the IDM's equation; s* has no s1 term, so s1 is 0 at
`[inference]`; whether the authors' code floored the gap is not stated, and whether a source the
corpus holds states the floor is `[open]` (5). The scenarios carry δ and s1, which the harness
reads from `5b73837`. Nothing has been written to traffic-design.

---

city-engine reads traffic-design through its engine pack. At the pin, the pack leaves out three
things for want of a unit in the engine schema:

- the Zgonnikov go probability's distance terms, +0.05705 and +0.0465 per metre, "unit 'm⁻¹'
  has no engine unit";
- `parameter/optimal-velocity-model-tanh-slope.yml`, for the same reason;
- fixtures `mobil-onramp-peak-rate-p0` and `-p1`, bands 1,050–1,150 and 550–650 lane changes
  per hour and kilometre of both lanes, because "the schema has neither unit", `1/(h km)` for
  the rates and `veh/h` for the scenario's inflows.

From city-engine `85d59ec` the schema lists all three:

| Unit | Meaning | Loader's conversion |
|---|---|---|
| `1/m` | a count or a coefficient per metre | none; already SI |
| `veh/h` | a flow of vehicles | to veh/s, ÷3,600 |
| `1/(h*km)` | a rate per hour and kilometre, as lane changes per hour over a kilometre of road | to per second and metre, ÷3,600,000 |

The loader test checks that 0.057 per metre times 30 m gives 1.71 in either system. It also
checks that 1,800 veh/h is 0.5 veh/s, and that 1,100 per hour and kilometre, over 1,000 m and
3,600 s, is 1,100 changes.

**Questions:**

1. Should the pack map `m⁻¹` to `1/m`, and export the Zgonnikov distance terms and the
   optimal-velocity tanh slope? The engine reads them as per metre of the distance their
   formulation names.
2. Should the pack export the two MOBIL fixtures, in `1/(h*km)`, and the scenario's inflows in
   `veh/h`? The inflows are per lane on the main road and in all on the ramp. If they are
   exported per lane, the scenario should say so, since `veh/h` alone does not.
3. If so, would the scenario take the engine's kind `onramp`, with the names below? Any
   name can change; the engine would follow the pack's.
4. Does the source say anything that keeps a vehicle from changing lane again soon after a
   change, beyond MOBIL's threshold Δa_th: a least time between one vehicle's changes, say,
   or a delay before a change takes effect? The finding says changes are instantaneous and
   checked every 0.25 s step, and says nothing either way about such a rule. On the engine,
   quick changes back are a large share of the changes at p 0 and a small one at p 1 (below),
   so an answer could not close the p 1 gap alone.
5. Does the source, or the authors' code it describes, give the IDM's δ and s1 for the run, and
   say whether the dynamic part of the desired gap s* is floored at zero? The decision says δ
   and s1 are not stated. The IDM node's formulation writes s* without a floor; the engine
   floors it, and its code notes that traffic-design's idm-ring calculator does too. On the engine the p 1 peak depends on all three,
   and the p 0 peak on none (below).

The engine has no model that reads the go probability, so the first question changes no
conformance outcome when it lands.

## The `onramp` kind

From city-engine `c3bcbda` the harness has an `onramp` kind on
`model/mobil-lane-changing.yml`. It is written for the run your decision
`engine-pack-mobil-fixture` describes. It reads MOBIL's `b_safe` and `delta_a_th` from the
fixture's set and everything else from the scenario. The full contract is in city-engine's
`docs/scenario-kinds.md`. The scenario parameters it reads, with the decision's values:

| Parameter | Unit | Value in the decision |
|---|---|---|
| `road_length` | m | 10 km |
| `ramp_position` | m | 7.5 km |
| `merge_length` | m | 300 m |
| `inflow_min`, `inflow_max` | `veh/h`, per main lane | 100, 1,800 |
| `ramp_inflow` | `veh/h`, the ramp in all | 500 |
| `politeness` | `1` | 0 or 1, one per fixture |
| `time_step` | s | 0.25 |
| `section_start`, `section_end` | m | 5 km, 6 km |
| `cell_length`, `cell_duration` | m, s | 1 km, 1 min |
| `time_headway` | s | 1.2 |
| `max_acceleration`, `comfortable_deceleration` | m/s² | 1.5, 2 |
| `jam_distance` | m | 2 |
| `car_v0`, `truck_v0` | km/h | 120, 80 |
| `v0_spread` | `1` | 0.2, for "±20%" |
| `car_length`, `truck_length` | m | 4, 12 |
| `truck_share` | `1` | 0.2 |

The measure would be `peak_lane_change_rate`: the highest mean rate over density intervals,
per metre of road and second, both lanes together. The loader converts a target in
`1/(h*km)` to it. The engine fills what the decision says is unstated with labelled harness
rules, not corpus values. These cover δ (4) and s1 (0), the density interval (2 vehicles per
km and lane, the width your notes suggest), the inflow step (100 vehicles an hour), the
warm-up and duration, the ramp's length before the merge lane, and regular arrivals. From city-engine
`6ecf6d5` it reads "merging vehicles use p = 0" as a ramp vehicle that follows the merge lane
toward its standing vehicle and leaves it by MOBIL's incentive at p = 0. Before that it read it
as a ramp vehicle changing out whenever it is safe, whatever the incentive. Through vehicles
never change into the merge lane.

**What the engine does with it** (`cargo run --release -p conformance --example onramp`).
These are evidence about the engine. They are not evidence about drivers or roads, and they
are not offered as claims for this corpus. On four seeds:

| p | Merge whenever safe, `404a39b` | Merge by incentive, `6ecf6d5` | Band |
|---|---|---|---|
| 0 | 1,625–1,799 | 1,631–1,794 | 1,050–1,150 |
| 1 | 800–824 | 794–825 | 550–650 |

All the peaks fall at 10–16 vehicles per km and lane. So the two fixtures would land as two
failing outcomes, not as outcomes the engine cannot run. The engine has not been tuned
towards the bands and will not be: a failing fixture is the finding.

The finding at the pin already says which rules the source's run used. Its peaks are
"Under symmetric rules", and its label says the same. The
engine runs the same rules, so they are not a difference between the two runs. An earlier draft
of this prompt asked which rules the run used; the finding answers it, and the question is
withdrawn.

As a probe, the engine also ran the sweep under MOBIL's asymmetric, keep-right rules
(`--example onramp -- --keep-right`, city-engine `94f67fe`), with the set's Δa_bias of
0.3 m/s² and the formulation's example v_crit of 60 km/h. On the same four seeds it peaks at
1,882–2,077 at p 0 and 574–592 at p 1, at 8–14 vehicles per km and lane. Your catalog entry
for the source quotes its asymmetric maxima as "1400/h/km" at p = 0 and "450" at p = 1. So the
engine runs high under both sets of rules, by about 30–60% in each of the four cases.

**Where the excess lies, on the engine.** At 1,000 vehicles an hour and lane, whose cells sit
near the peak density, the 5–6 km section's mean density and lane-change rate are the same
under either merge reading, at both p and on all four seeds. The merge
does not reach that section at that inflow. Random arrivals, a Poisson stream at each entry,
give peaks of 1,757–1,861 at p 0 and 808–824 at p 1. Above about 1,100 vehicles an hour and
lane, the engine's entry cannot take a Poisson stream: vehicles enter at the road's start at
their own desired speed, so bunched arrivals queue. So the engine's excess sits in free-flowing
traffic, among vehicles of mixed speeds, upstream of the merge. Neither the merge nor the
spacing of arrivals explains it. The cause is open on the engine's side, and asks nothing of
this corpus.

**Who changes lane, on the engine** (`--example onramp -- --changes`, city-engine `5b66867`).
At 1,000 vehicles an hour and lane, over the main road before the ramp, on the same four
seeds:

| Rules, p | Changes | Within 3 s of the vehicle's last | 3–10 s | 10–30 s | v/v0 median | Busiest tenth's share |
|---|---|---|---|---|---|---|
| Symmetric, 0 | 12,674–14,194 by about 2,050 vehicles | 8–9% | 20–21% | 28–29% | 0.85 | 21–22% |
| Symmetric, 1 | 6,508–6,730 by about 1,970 | 3% | 4–5% | 17–18% | 0.88 | 21–22% |
| Keep-right, 0 | 14,020–15,406 | 10–11% | 22–24% | 25–27% | 0.87 | 20–22% |
| Keep-right, 1 | 4,957–5,150 | 4% | 5–6% | 17% | 0.91–0.92 | 22–23% |

The changes are spread over most vehicles, not made by a few. Twelve quick changes back at
p 0 were checked by hand against the vehicle's leaders in each lane: each cleared MOBIL's
threshold of 0.1 m/s², five by less than 0.03 m/s², and one car changed lane four times in some
12 s. So they are the engine's MOBIL doing what its incentive criterion asks, not a fault in
how it applies it. At p 1, where changes back within 10 s are under a tenth of the total, the
engine still runs about a third above the band, so they are not the excess on their own.

**The IDM's unstated details, on the engine** (`--example onramp -- --no-gap-floor`,
`--delta=`, `--s1=`, city-engine `552bd7f`). The harness runs δ 4 and s1 0, the pack's IDM
sets', and the engine's IDM floors the dynamic part of s*, so a leader pulling away never
makes the desired gap smaller than s0. The source states none of the three. Each was replaced
in turn, as a probe; the values 2, 8 and 5 m are brackets for sensitivity and come from no
source. Peaks on the same four seeds:

| Run | p 0 | p 1 |
|---|---|---|
| Harness: floored, δ 4, s1 0 | 1,631–1,794 | 794–825 |
| s* unfloored | 1,703–1,876 | 629–677 |
| δ 2 | 1,629–1,721 | 583–616 |
| δ 8 | 1,627–1,785 | 954–1,028 |
| s1 5 m | 1,497–1,693 | 621–644 |
| Band | 1,050–1,150 | 550–650 |

At p 1 each of the three moves the peak by more than the band's width, and three of the
variants land in or near it. At p 0 none moves it out of about 1,500–1,900. So the p 1 fixture
cannot tell the engine's MOBIL from these readings of the IDM until the run's IDM is known,
while the p 0 excess holds under every reading tried. Under δ 2 and s1 5 m, vehicles entering at
their own desired speed need longer gaps, and at 1,800 vehicles an hour and lane some 1,700 to
2,000 were left waiting, so those sweeps reach densities of about 14 per km and lane, not 26.
Their peaks lie at 10–14, inside that range. The engine has not been tuned to any of these
values, and the harness keeps its own.

**The update, on the engine** (`--example onramp -- --euler`, `--dt=`, city-engine
`596dd41`). The catalog entry says the run's update is "Explicit, ∆t = 0.25 s", and that 0.25,
0.1 and 0.01 s gave "only a marginal quantitative difference". The engine's update is
ballistic: a vehicle moves at the mean of the step's two speeds. As probes, it ran forward
Euler at 0.25 s, and its own update at 0.1 s. Peaks on the same four seeds:

| Run | p 0 | p 1 |
|---|---|---|
| Harness: ballistic, 0.25 s | 1,631–1,794 | 794–825 |
| Forward Euler, 0.25 s | 1,648–1,775 | 798–820 |
| Ballistic, 0.1 s | 1,741–1,876 | 786–853 |
| Band | 1,050–1,150 | 550–650 |

Neither moves either peak by as much as the seeds spread it, and neither run held back more
vehicles at the entry than the harness's. So on the engine, as in the source, the update and
its step make only a marginal difference, and they do not explain the excess. This asks
nothing new of this corpus.

**A second build of the run** (`cargo run --release -p conformance --example
onramp-reference`, city-engine `4b7027c`). To tell the engine's micro simulation from the run
as the harness reads it, the run was built again with nothing from the engine's simulation
code: a straight road of two lanes and a merge lane, with its own IDM, MOBIL criteria, update,
entry and counting, on the same values. Peaks on the same four seeds:

| Run | p 0 | p 1 |
|---|---|---|
| Engine, the harness's values | 1,631–1,794 | 794–825 |
| Second build, deciding as the engine does | 1,667–1,728 | 819–838 |
| Second build, deciding front to back | 1,760–1,909 | 797–838 |
| Second build, no change within 4 s of the last | 1,696–1,761 | 791–869 |
| Band | 1,050–1,150 | 550–650 |

The second build agrees with the engine. So the excess is not in how the engine simulates
or applies MOBIL. It lies in what the two builds share: the readings of what the source leaves
unstated, the measure as the harness reads it, or the figures themselves. The 4 s wait is a
probe from no source; it barely moves either peak, so an answer to question 4 of that order
would not close the gap. This asks nothing new of this corpus.

**The measure's density, on the second build** (`--detector`, `--detector-harmonic`,
city-engine `8556620`). The source gives each cell's "average density" without saying how it
is taken, and the source takes its Figure 4 speeds from a virtual detector at 5 km with
density from Q = ρV. As probes, the second build read each cell's density that way, from the
vehicles crossing 5 km in the cell's minute, with V their arithmetic or their harmonic mean
speed. On the same four seeds the peaks were 1,611–1,735 at p 0 and 785–831 at p 1 with the
arithmetic mean, and 1,630–1,764 and 759–846 with the harmonic. So how the density is read
moves the peaks by less than the seeds spread them. This asks nothing new of this corpus.

