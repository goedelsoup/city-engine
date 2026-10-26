# Draft open questions for corpora

Each file here is a **draft** `[open]` question for a corpus, written when a conformance
fixture failed or turned up something its corpus does not settle. This repo never writes to a
corpus. These drafts are for the maintainer to carry over, rewrite in the corpus's own voice,
or drop.

The evidence in them is engine output, which is evidence about the engine. It is never
evidence about cities. A draft can show that a corpus figure depends on an unstated choice,
or that two of a corpus's claims disagree once they are run. It cannot show what a real
street or crowd does.

None of traffic-design, urban-environment-health, travel-demand and land-use-activity has a question class. Each tags open
claims inline (`… is [open].`), so each draft proposes a sentence for a named node and sets out the engine evidence behind it.

| Draft | Node it would go in | Fixtures behind it |
|---|---|---|
| [traffic-design-discharge-head-and-exit.md](traffic-design-discharge-head-and-exit.md) | the pack: the free-start a beside `lankershim-2005-pooled-fit`, the `lankershim-queue-discharge` scenario's exit and cycle; `finding/lankershim-queue-discharge.yml` on what lay past the line | the six `lankershim-discharge-*` failures; engine evidence from the `discharge-causes` example at `c052127`, read against `b06775a9`; answered at `b3f596a7`, the free-start a exported and not yet run |
| [travel-demand-employment-density-scale.md](travel-demand-employment-density-scale.md) | the five Model 26W employment density nodes: the variable's scale in the estimation; the two travel-time nodes: whether travel time counts out-of-vehicle time | none; the engine runs Model 26W from `bfe5c21`, and the `mode-probe` example at `f59047f`; re-read at the pin on 2026-10-25, unanswered |
| [traffic-design-social-force-units.md](traffic-design-social-force-units.md) | the pack: V⁰, U⁰ and 2φ of the social force model's 1995 set in `m^2/s^2` and `deg`; `model/social-force-model.yml` on the ellipse step, the push's bound, the fluctuations' amplitude and impassable borders | none; the engine's schema lists the units from `7a2ca34`; engine evidence from the `crowd` example at `5b67bbb`; answered at `b3f596a7` |
| [traffic-design-three-units.md](traffic-design-three-units.md) | the pack: the Zgonnikov distance terms and the optimal-velocity tanh slope in `1/m`; the two MOBIL fixtures in `1/(h*km)` and their scenario's inflows in `veh/h` | none; the engine's schema lists the three units from `85d59ec`, and the harness has an `onramp` kind from `c3bcbda`; engine evidence from the `onramp` example at `404a39b`, a keep-right probe at `94f67fe`, merge and arrivals probes at `6ecf6d5`, a diagnostic of who changes lane at `5b66867`, probes of the IDM's unstated details at `552bd7f`, and probes of the update at `596dd41`; answered at `b3f596a7`, the two `mobil-onramp-peak-rate-*` fixtures running from it |
| [traffic-design-giving-way-delay.md](traffic-design-giving-way-delay.md) | `performance-measure/control-delay.yml` or the Fambro node: a delay model for a movement that gives way below capacity, with its bounds; a fixture for it | none; the `left-probe` and `meso` examples at `0454681`; answered in `model/gap-acceptance-queue-delay.yml` at `b3f596a7`, not exported, its hold within a permissive green `[open]` |
| [traffic-design-permissive-left-gap.md](traffic-design-permissive-left-gap.md) | `maneuver/far-side-turn-across-oncoming.yml` or `behavior/gap-acceptance.yml`: a gap-acceptance model for a permissive left turn against an oncoming stream; whether the roundabout headways hold at a signal | none; the starter city's turns are protected-only from `7780604`, and the `arrow-probe` example at `7b64047` and `86147fa`; answered at `b06775a9`, and for `1/m` at `b3f596a7` |
| [land-use-activity-vehicle-time-of-day.md](land-use-activity-vehicle-time-of-day.md) | the pack: ITE's weekday vehicle time-of-day distributions by land use; sheets for LU 215 and 220, and LU 130's hours; a note beside `dft-nts-2025`; `model/ite-average-rate-method.yml` on the peak hour's clock hour | none; the game runs `dft-nts-2025` from `906fdf8`, and the `peak-probe` example at `f2f6b8a`; answered at `1e4c97d0` but for LU 130 |
| [land-use-activity-infill-factors.md](land-use-activity-infill-factors.md) | `model/nchrp-758-person-trip-conversion-adjustment.yml`: LU 220's infill factors; whether the factors hold for a weekday; the pack: weekday-daily rates for LU 710 and 820 | none; the game runs ITE's daily rates from `cea2699`, and the harness runs `table-5-1`; answered at `1e4c97d0` |
| [travel-demand-model-26w-units.md](travel-demand-model-26w-units.md) | the pack: unit mappings for all 16 of Model 26W's held-out coefficients; `cost_by_income`'s same-year inference; the bike income misprint | none; the engine's schema lists the units from `49565d1` and `716bb20`; answered at `b85c1cc3` but for the bike income term |
| [urban-environment-health-speed-slope-unit.md](urban-environment-health-speed-slope-unit.md) | the two Tier 2 speed-correction slope nodes: a stated unit, per km/h; mean trip speed beside the set | none; the engine's schema lists `1/(km/h)` from `49565d1`; answered at `a4a940be`; the game runs Tier 2 from `bdcd655` |
| [land-use-activity-area-units.md](land-use-activity-area-units.md) | the pack: unit mappings for ITE's rates and the NCHRP 684 and 758 screens; the area basis of Clifton's coefficients | none; the engine's schema lists the units from `17c6271`; answered at `96077cdc` |
| [travel-demand-mode-choice-requests.md](travel-demand-mode-choice-requests.md) | the pack: Model 26W's coefficients beyond its nest parameters; a price year on McFadden's Model 1 nodes; whether either set is for transfer | none; no engine model runs mode choice; answered at `8083c314` |
| [urban-environment-health-pack-requests.md](urban-environment-health-pack-requests.md) | the pack: EF_R and the CNOSSOS A_R and B_R it omits, a speed correction at 40 km/h and above; `exposure-pathway/traffic-pm25-mortality.yml` on dispersion and AirQ+'s inputs | none; the engine runs `tier-1` from `5652e4c` and the `meso` example's distances at `3fadbf7`; answered at `0a01d4fc` but for the CNOSSOS units |
| [traffic-design-mobil-fixture.md](traffic-design-mobil-fixture.md) | the pack: a scenario and fixtures for `model/mobil-lane-changing.yml`'s on-ramp run; a parameter set for its IDM values | none runs MOBIL; engine evidence from the `two-lane` example at `24a1ac7` and `39c45bf`; answered at `c5d4d6b3`, and for `1/(h*km)` and `veh/h` at `b3f596a7` |
| [traffic-design-discharge-shape.md](traffic-design-discharge-shape.md) | the pack: the `lankershim-queue-discharge` scenario's measures; `model/intelligent-driver-model.yml` on v0 | `lankershim-discharge-headway`; engine evidence from the `discharge-causes` example at `fd6676e`; answered at `c5d4d6b3` |
| [traffic-design-signal-requests.md](traffic-design-signal-requests.md) | the pack: the Gazis–Herman–Maradudin model with NCHRP 731's set, MOBIL, a Lankershim queue-discharge fixture | none; engine evidence from the `arterial` example; answered at `d247ce8c` |
| [traffic-design-pack-requests.md](traffic-design-pack-requests.md) | the pack: an urban IDM set, the ring fixtures, the Seyfried fixtures | all of the below, read at `7e9369449cd9`; supersedes the three drafts below; answered at `d9594356` |
| [traffic-design-idm-ring-draw-dependence.md](traffic-design-idm-ring-draw-dependence.md) | `finding/idm-ring-table-i-simulation.yml` | `idm-ring-22-wave-speed`, `idm-ring-23-wave-speed`, `idm-ring-22-min-speed`, `sugiyama-22-stopped-cars@table-i` |
| [traffic-design-idm-urban-calibration.md](traffic-design-idm-urban-calibration.md) | `model/intelligent-driver-model.yml` | the four `sugiyama-*@table-i` failures; the refit's passes |
| [traffic-design-macro-bottleneck-capacity.md](traffic-design-macro-bottleneck-capacity.md) | `model/weidmann-speed-density-function.yml` or `mechanism/egress-width-bottleneck.yml` | the six `seyfried-*` failures |

All numbers come from `cargo run --release -p conformance` (see `conformance/report.md`) and
from the `ring-seeds` example, against traffic-design at `ee06a8d`. The exceptions are traffic-design-pack-requests.md, which reads
it at the pin; traffic-design-signal-requests.md, whose engine figure comes from the
`arterial` example at `35f233a`; traffic-design-discharge-shape.md, whose figures come from
the `discharge-causes` example at `fd6676e`, read against the pin `d247ce8c`, and
traffic-design-mobil-fixture.md, whose figures come from the `two-lane` example, read against the same pin.
