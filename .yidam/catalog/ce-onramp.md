---
name: city-engine onramp example
description: An example that sweeps the on-ramp run behind traffic-design's held-out MOBIL fixtures on the engine at a given politeness, and prints each inflow's cells, the pooled density intervals and the peak lane-change rate.
type: report
location:
  - kind: file
    value: crates/conformance/examples/onramp.rs
  - kind: file
    value: crates/conformance/examples/onramp-reference.rs
---

Run with `cargo run --release -p conformance --example onramp -- <p> [step seed]`, read at
commit 404a39b. The road, vehicles and IDM values are written out in the example "for this
probe and nowhere else", from traffic-design's decision engine-pack-mobil-fixture, since the
pack does not export them; MOBIL's b_safe and Δa_th are the pack's kesting-treiber-helbing-2007
set, and the unstated values are the onramp-* harness rules. Each of 18 inflows, 100 to 1,800
an hour and lane, ran 900 s of warm-up and an hour of 1 km × 1 min cells on 5–6 km, in under
1.5 s each.

At p 0 on the rules' seed it printed "peak: 1739 per hour and km, at density 14 per km and
lane"; at p 1, "peak: 824 per hour and km, at density 12 per km and lane". On seeds 1, 101, 201
and 301 the p 0 peaks were 1,739, 1,625, 1,794 and 1,799, and the p 1 peaks 824, 800, 817 and
800, at densities from 10 to 16 per km and lane. The fixtures' bands are 1,050–1,150 and
550–650. At 1,700 and 1,800 an hour and lane, some ramp vehicles could not enter by the end
(52 and 137 at p 1; 160 at 1,800 at p 0). Its output is evidence about the engine, never
about cities.

At 94f67fe, `--keep-right` runs the sweep under the asymmetric rules, "as a probe of how far
the rules move the engine's peak, not as the source's run", with the set's Δa_bias and v_crit
60 km/h. Without it, the four seeds gave the same peaks as at 404a39b. With it, the p 0 peaks
were 1,972, 1,882, 2,077 and 2,001, and the p 1 peaks 592, 591, 589 and 574, at densities from
8 to 14 per km and lane.

At 6ecf6d5 the example reads both onramp rules, and `--merge-when-safe` and `--random-arrivals`
replace each with another reading as a probe. On seeds 1, 101, 201 and 301, merging by
incentive at p 0 gave peaks of 1,726, 1,631, 1,794 and 1,783 at p 0, and 816, 794, 825 and 798
at p 1. Random arrivals, with the old merge, gave 1,861, 1,757, 1,794 and 1,785, and 823, 824,
818 and 808; both together, 1,903, 1,855, 1,748 and 1,715, and 836, 803, 819 and 797. At 1,000
an hour and lane each seed printed the same mean density and rate under either merge, at both
p. Under random arrivals, at seed 1 and p 0, the road took 2,526, 2,779, 2,769 and 2,781
vehicles at 1,000, 1,200, 1,500 and 1,800 an hour and lane, with 2, 242, 926 and 1,678 left
waiting.

At 5b66867 `--changes` prints under each inflow, "a diagnostic, not a probe", the changes on
the main road before the ramp, the vehicles making them, the busiest tenth's share, trucks'
share, moves to the kerb, the time since each vehicle's last change and v/v0 at the change.
At 1,000 an hour and lane on seeds 1, 101, 201 and 301, under the symmetric rules at p 0, it
printed 12,674, 14,194, 12,771 and 12,843 changes by 2,025–2,092 vehicles, the busiest tenth
21–22%, with 8–9% within 3 s of the vehicle's last change, 20–21% at 3–10 s and 27–28% at 30 s
or more, and v/v0 median 0.85. At p 1, 6,508–6,730 changes by 1,962–1,974 vehicles, 3% within
3 s, 4–5% at 3–10 s and 45% at 30 s or more, v/v0 median 0.88–0.89. Under the keep-right
rules, 14,020–15,406 changes at p 0 with 10–11% within 3 s and 22–24% at 3–10 s, and
4,957–5,150 at p 1 with 4% and 5–6%. Twelve quick changes back at p 0, printed with each
lane's leader and follower from a debug build not committed, each cleared Δa_th of 0.1 m/s²
when worked by hand from the IDM accelerations, five by less than 0.03 m/s².

At 552bd7f `--no-gap-floor`, `--delta=` and `--s1=` replace, "each as a probe and none from a
source", the engine's floored desired gap and the harness rules for δ and s1. At step 100 on
seeds 1, 101, 201 and 301, the peaks were, at p 0 and p 1: unfloored 1,876, 1,743, 1,856,
1,703 and 649, 677, 629, 632; δ 2, 1,629, 1,694, 1,694, 1,721 and 616, 583, 606, 613; δ 8,
1,711, 1,627, 1,749, 1,785 and 1,016, 954, 1,000, 1,028; s1 5 m, 1,693, 1,623, 1,541, 1,497
and 644, 621, 626, 628. The harness's own values gave the peaks of 6ecf6d5 again. At seed 1
and 1,800 an hour and lane, δ 2 left 1,725 and 1,723 waiting at p 0 and p 1, and s1 5 m 2,007 and 2,015, with
mean densities of 12–14 per km and lane, against 110 and 779 under the harness's values.

At 596dd41 `--euler` and `--dt=<s>` replace the engine's ballistic update and its 0.25 s
step, each as a probe. At step 100 on seeds 1, 101, 201 and 301, the peaks were, at p 0 and
p 1: forward Euler 1,771, 1,648, 1,775, 1,732 and 820, 798, 817, 818; ballistic at 0.1 s
1,838, 1,741, 1,847, 1,876 and 853, 786, 836, 827. At seed 1 and 1,800 an hour and lane,
Euler left 109 and 827 waiting at p 0 and p 1, and 0.1 s 111 and 168, against 110 and 779
under the harness's values.

At 4b7027c `--example onramp-reference` builds the run again "with nothing from sim-core": a
straight road of two lanes and a merge lane, with its own IDM, MOBIL criteria, ballistic
update, entry and counting, on the same pack set and onramp-* harness rules, and vehicles
from its own random stream. By default every vehicle decides from the step's start, as the
engine's do. At step 100 on seeds 1, 101, 201 and 301, its peaks were 1,713, 1,728, 1,721 and
1,667 at p 0, and 819, 833, 838 and 821 at p 1, at densities from 10 to 14 per km and lane.
The onramp example, run again at the same commit on the same seeds, gave 1,726, 1,631, 1,794
and 1,783, and 816, 794, 825 and 798, the peaks of 6ecf6d5 but seed 1's at p 0. As probes,
`--sequential`, with changes decided front to back each from the state the changes before it
left, gave 1,793, 1,909, 1,760 and 1,785, and 812, 797, 838 and 819; `--wait=4`, barring a
vehicle's change within 4 s of its last, gave 1,696, 1,755, 1,761 and 1,705, and 818, 791, 869
and 833. At seed 1 and 1,000 an hour and lane, the section's mean density and rate were 12.0
and 1,476 at p 0 and 11.3 and 728 at p 1, against the engine's 11.8 and 1,710, and 11.5 and
748. At 1,800 an hour and lane it left 98 and 148 waiting at p 0 and p 1, against the
engine's 110 and 779.

At 8556620 `--detector` and `--detector-harmonic` read each cell's density, "each a probe of
the measure", as Q / V from the vehicles crossing a virtual detector at 5 km in the cell's
minute, V the arithmetic or the harmonic mean of their speeds, in place of the mean count in
the cell. At step 100 on seeds 1, 101, 201 and 301, the arithmetic reading gave peaks of
1,611, 1,735, 1,621 and 1,677 at p 0, and 831, 800, 785 and 813 at p 1, at densities from 8 to
20 per km and lane; the harmonic, 1,700, 1,764, 1,630 and 1,648, and 846, 759, 790 and 819.
The mean count gave the peaks of 4b7027c again. At seed 1 and 1,000 an hour and lane at p 0,
the section's mean density read 11.6 at the detector against 12.0 by count, at the same rate.

At ac0a4f5 the example reads its run from the pack: "The road, vehicles, IDM values, step and
measure are the pack's `mobil-onramp-p0` scenario's, as the harness reads them". `--delta=` and
`--s1=` "replace the scenario's δ 4 and s1 0, which the source states and implies". A run at p 0
over inflows 100 and 1,800 an hour and lane printed δ 4 and s1 0 m.

At ac0a4f5 onramp-reference keeps its road and vehicles written out, and "the IDM's values
are the pack's `mobil-onramp-p0` scenario's, δ and s1 among them".

At c3be68c `--interval=<per km and lane>` and `--min-cells=<n>` replace the harness rules
`onramp-density-interval`, 2, and `onramp-min-cells`, 5, each as a probe of the measure.
Without them the run is as before: at p 0 on the rules' seed it peaks at 1,726, as conformance
does. On seeds 1, 101, 201 and 301, at widths of 1, 2, 3, 4 and 6 and least cells of 1, 5, 20
and 50, the runs printed the same inflows to the digit, the binning changing only the pooled
intervals. The p 0 peaks were 1,708–1,977 at width 1, 1,631–1,794 at 2, 1,665–1,774 at 3,
1,606–1,721 at 4 and 1,578–1,660 at 6; the p 1 peaks 833–849, 794–825, 767–813, 754–797 and
738–785. At widths 2 to 6 the least cells changed nothing up to 50; at width 1 it changed
nothing up to 20. At width 1 and 50, where the intervals from 9 to 17 a km and lane held 25 to
55 cells each, most of them were left out and the peaks fell to 727–1,708 at p 0 and 499–786
at p 1, at densities from 4 to 12, wherever a single interval reached 50 cells.

At 33d6ecd2 the --keep-right probe reads v_crit, 60 km/h, from MOBIL's set rather than writing it
in; its figures do not move.

At 93a078a5 `--section=<km>` moves the 1 km measuring section along the same runs, a probe of
where the rate sits. Under the symmetric rules on the rules' seed, from 1 to 6 km, the p 0
peaks were 2,052, 1,789, 1,914, 1,814, 1,726 and 1,861 per hour and km, at densities of 10 to
14 a km and lane, and the p 1 peaks 1,001, 971, 907, 880, 816 and 803, at 12 to 14. At p 1 the
interval of 12–14 a km and lane read 1,001 at 1 km, 850 at 3 km, 816 at 5 km and 803 at 6 km,
and the intervals either side fell with it. The 5 km figures are conformance's.
