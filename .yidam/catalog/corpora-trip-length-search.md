---
name: The sibling corpora's trip lengths, searched at the engine's pins
description: A search of the six sibling corpora and their pinned packs for a trip or commute length the starter city's sites could lie at, finding none.
type: dataset
location:
  - kind: file
    value: ../land-use-activity/.yidam/corpus/activity-measure/vehicle-miles-traveled.yml
---

Searched at each corpus's pin with `git grep` and `git show`, and nothing written: land-use-activity
1e4c97d0, travel-demand b85c1cc3, urban-land-markets ea0ecdb4, civic-infrastructure c1272101,
urban-environment-health a4a940be and traffic-design b06775a9, for trip length, trip distance,
commute distance or length, average trip, and miles or km per trip, in corpus nodes. No node
holds a length a vehicle trip runs. urban-environment-health's hits are walking exposure and
traffic-design's a transit control scheme; travel-demand's are catalog entries and findings on
weather, congestion and values of time.

land-use-activity's vehicle-miles-traveled node says VMT "is the number of vehicle trips
multiplied by their mean length", and "The rate tables count the first and not the second.
[inference]" Its other hits are elasticities of VMT, Ewing and Cervero's and Stevens's.

In the pinned packs, the only distances a site could take are land-use-activity's Handy 2013
caltrans-2013 sample statistics, mean_distance_to_cbd 7.746 mi and sd_distance_to_cbd 9.489 mi,
both verified, a site's distance to a CBD in the sample the adjustment was fitted on, not a
trip's length; and NCHRP 758's bus_max_distance and rail_max_distance, screens on a site's
distance to transit.
