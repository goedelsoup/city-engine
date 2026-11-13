---
name: city-engine free city
description: A third map as level content, founded on seven streets at odd angles rather than a grid, closing off four blocks between them, with sites named by street and side.
type: document
location:
  - kind: file
    value: free-city.toml
---

Read at commit a806e4e5. Its header says it is "level content" whose values "lay out a map; they
are not model values and not corpus claims", laid out so that its streets meet at odd angles and
no two of its blocks are the same shape. Its map is 900 m across and 700 m up, its streets 2
lanes each way, 3.6 m wide, with a 3 m sidewalk; the signals are the starter city's. Seven
streets are founded: Harbour Road from the west edge at 150 m to the east at 195 m and Hill
Street from 450 m to 540 m, Bridge Street straight up at 150 m, Ferry Lane from 300 m at the
south edge to 600 m at the north, Quay straight up at 700 m, Market Street from the west edge at
300 m to a point on Ferry Lane, and Cross Lane between the two roads, from a point on Harbour
Road to a point on Hill Street, with no gate. Eleven sites lie beyond the gates, each naming its
street by name and, where the street meets the edge at both ends, the side; Market Street's names
no side. Five block entries name a point `at` inside each of the four blocks, two of them the
same block, offices and a shopping centre. Loaded, it lays 21 junctions, 48 links, 11 gates and
4 blocks, and the headless example runs on it.
