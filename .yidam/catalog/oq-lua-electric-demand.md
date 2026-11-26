---
name: "Draft open question: the electrical demand a land use puts on its block"
description: The engine's draft open question for land-use-activity on peak or diversified electrical demand per dwelling and per square metre of floor by land use, which civic-infrastructure's peak-load node places in land-use-activity.
type: document
location:
  - kind: file
    value: docs/open-questions/land-use-activity-electric-demand.md
---

Read at its first commit, 733bbf0c. It says civic-infrastructure's peak-load node places
customer demand in land-use-activity, and that land-use-activity at 42eb3f5 holds no electrical
or energy demand: no peak or diversified demand per dwelling, no annual use per housing unit and
no demand per square metre of floor by land use. So the engine loads each transformer by its
block's weekday vehicle trip ends, its stand-in. It asks land-use-activity to hold and export a
land use's demand per ITE's units with its peak hour, or failing that whether civic-infrastructure
should hold demand per customer beside the node. Its engine evidence is the
[transformer share probe](ce-transformer-share-probe.md) at cd2af07d: on units serving one kind
the trip-end share tracks size within 0.1%, and for mixed units trips are the only common
measure. city-engine wrote nothing to either corpus; its status says it is drafted and not yet
carried over.
