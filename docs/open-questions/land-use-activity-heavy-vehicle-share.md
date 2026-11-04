# Prompt for land-use-activity: the share of a land use's vehicle trips made by heavy vehicles

**For:** a session working in land-use-activity. Its maintainer carries this over; city-engine
never writes to a corpus.
**Read against:** land-use-activity at `1e4c97d0`, the engine's pin, and civic-infrastructure's
`load-condition/traffic-loading-esal.yml` at `c1272101`.
**Status:** carried over to land-use-activity by its maintainer on 2026-11-04, and not yet answered
at the engine's pin. city-engine wrote nothing to land-use-activity.

---

city-engine generates the starter city's vehicle trips from land-use-activity's ITE rates and
start-time shares. The pack counts vehicles, and nothing in it says what kind. The engine needs
to know which trips are by heavy vehicle: they take more room on the road, and they bring
nearly all a pavement's wear by civic-infrastructure's account. For now a gameplay default
says a fifth of the trip ends at an industrial park (land use 130) are heavy vehicles and no
other land use sends any (`fleet-heavy-share-land-use-130` in `gameplay-defaults.toml`). The 20%
is borrowed from traffic-design's freeway on-ramp scenario, not read as a fact about industrial
parks. Nothing here is a claim about cities.

## What the engine asks

1. Does ITE's Trip Generation, or another source the corpus holds, give truck trip rates or a
   truck share of vehicle trips for land use 130, and for the other land uses the pack rates?
2. If so, can the corpus hold the share by land use, with its class of heavy vehicle, and the
   pack export it beside the rates?
3. civic-infrastructure's node says vehicle mix comes "from travel-demand and traffic-design".
   If the share belongs in one of those rather than here, can the corpus say where?

## Engine evidence

At the default, over 300 game seconds with the middle of the city in view, heavy vehicles drove
7,991 of 131,632 vehicle-metres, and 46 links carried some, the highest share 0.231 (the game
crate's test, at `81f7de8`). That is evidence about the engine and its default, not about any
industrial park.
