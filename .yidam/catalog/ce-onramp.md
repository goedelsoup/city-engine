---
name: city-engine onramp example
description: An example that sweeps the on-ramp run behind traffic-design's held-out MOBIL fixtures on the engine at a given politeness, and prints each inflow's cells, the pooled density intervals and the peak lane-change rate.
type: report
location:
  - kind: file
    value: crates/conformance/examples/onramp.rs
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
