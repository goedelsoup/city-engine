---
name: city-engine traveller probe
description: An example that splits the starter city's day by mode at the game's traveller and at Model 26W's estimation sample's, whose household income, vehicles a worker and drive-alone cost a mile and a trip are read around travel-demand's pack as four labelled gameplay defaults with their spans, each of the four set alone, the two parts of the cost together, and all four; nothing in play reads them. Deleted at afddd516, when travel-demand's pack came to carry the four and play read them; the readings below stand at c84b3330.
type: report
location:
  - kind: file
    value: crates/game/examples/traveller-probe.rs
---

**Deleted at afddd516.** travel-demand's pack, re-pinned at b4522b0, carries the sample's income,
vehicles a worker and drive-alone costs, so the game's traveller is the sample's and the four
`sample-*` entries and SampleTravellerDefaults are gone; there is no second traveller left to
split the city at. The file is in history at c84b3330, where the output below was read. What the
probe measured, the sample's traveller beside the game's, is now the change play makes.

Run with `cargo run --release -p game --example traveller-probe`, read at commit c84b3330. The
game's traveller is ModeSplitDefaults::load's, the gameplay defaults'; the sample's is
SampleTravellerDefaults::load's, binding::game_sample_traveller setting the four `sample-*`
entries into it, each required to be a gap of kind unexported on the sample's workers or
level-of-service node with its span and tier, in its 1990 unit, and refused the day the
pack's estimation-sample set carries its parameter. Each row is Game::set_mode_split with
that traveller, the city settled again split, and the day the sum over 24 hours of
Game::travel's persons and walkers and of the running trips' vehicle rates and vehicle-km.
Its output on the starter city:

    starter-city.toml
    the game's traveller, the gameplay defaults': income 40000 1990 dollars, 1.00 vehicles a worker, a car at 16.09 1990 cents a mile (0.100 dollars a km) and 0.0 cents a trip
    Model 26W's estimation sample's, read around travel-demand's pack as gameplay defaults with their spans:
      sample-traveller-income: 1000 1990 US$ (Verified), from finding/mtc-1990-bay-area-work-sample-workers.yml: "Household income has median 55.0 and mean 58.5 thousand 1990 dollars, 10th and 90th percentiles 22.5 and 112.5, coded at fifteen bracket midpoints. [verified]"
      sample-traveller-vehicles-per-worker: veh/worker (Verified), from finding/mtc-1990-bay-area-work-sample-workers.yml: "Vehicles a worker has median 1.00 and mean 1.33, 10th and 90th percentiles 0.50 and 2.00; 3.2% of workers have none and 47.5% exactly one. [verified]"
      sample-car-cost-per-mile: 1990 ¢/mi (Verified), from finding/mtc-1990-bay-area-work-sample-level-of-service.yml: "Outside the CBDs drive alone costs 9.19 cents a mile plus 6.2 cents a trip by least squares, and its cost a mile has median 9.79 over all workers. [verified]"
      sample-car-cost-per-trip: 1990 ¢/trip (Verified), from finding/mtc-1990-bay-area-work-sample-level-of-service.yml: "Outside the CBDs drive alone costs 9.19 cents a mile plus 6.2 cents a trip by least squares, and its cost a mile has median 9.79 over all workers. [verified]"
      as a traveller: income 55000 1990 dollars, 1.00 vehicles a worker, a car at 9.19 1990 cents a mile (0.057 dollars a km) and 6.2 cents a trip
    the day's trips, split by mode as play splits them, at each traveller:
      traveller                 person trips   walked   walk share   vehicle trips   vehicle-km
      the game's                     46671.0   4592.7       0.0984         42122.1     155411.4
      income alone                   46671.0   4225.0       0.0905         42745.3     157316.7   walked -8.0%, vehicles +1.48%, vehicle-km +1.23%
      vehicles a worker alone        46671.0   4592.7       0.0984         42122.1     155411.4   walked +0.0%, vehicles +0.00%, vehicle-km +0.00%
      cost a mile alone              46671.0   4559.0       0.0977         42196.7     155684.5   walked -0.7%, vehicles +0.18%, vehicle-km +0.18%
      cost a trip alone              46671.0   4610.4       0.0988         42087.8     155303.1   walked +0.4%, vehicles -0.08%, vehicle-km -0.07%
      both parts of the cost         46671.0   4576.6       0.0981         42162.5     155577.0   walked -0.4%, vehicles +0.10%, vehicle-km +0.11%
      the sample's                   46671.0   4214.1       0.0903         42772.9     157429.8   walked -8.2%, vehicles +1.54%, vehicle-km +1.30%
    the figures are the engine's, about its own split; nothing is fitted or applied

The sample's traveller walks 8.2% fewer trips and drives 1.54% more vehicles and 1.30% more
vehicle-km than the game's. Income from 40,000 to 55,000 1990 dollars carries nearly all of
it (−8.0%, +1.48%, +1.23% alone): Model 26W's cost term is cost over income, so a richer
worker weighs a car's cost less, and its income terms on transit, bike and walk are negative.
The cheaper mile alone drives 0.18% more vehicles and the 6.2 cents a trip alone 0.08%
fewer, so the two parts of the cost together move 0.10%; vehicles a worker, 1.00 on both,
moves nothing. The figures are about the engine's split under its own traveller, not about
workers, and nothing is fitted or applied to them.
