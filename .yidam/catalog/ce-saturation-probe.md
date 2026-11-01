---
name: city-engine saturation probe
description: An example that measures the headways at which micro's standing queues cross their lines from the fourth queued on, by link kind and turn, with and without walkers, against meso's curve's capacity.
type: report
location:
  - kind: file
    value: crates/game/examples/saturation-probe.rs
---

Run with `cargo run --release -p game --example saturation-probe`, read at commit bbbd50d. "At
each green's start on a lane into a signal, the vehicles standing on that lane are its queue, in
order from the line. Each queued vehicle that crosses the line on that green after the one queued
just ahead of it gives a headway, the seconds between their crossings, taken from the fourth in
the queue on, as saturation headways are. With walkers, a queue is followed only until a crossing
over its link's end, or over the start of the link a queued vehicle goes on to, is in use."

At bbbd50d, on the game's defaults over 60 minutes, meso's capacity 0.5356 vehicles a lane a
second, a headway of 1.867 s. Micro's headways, count and mean:

| walkers | link kind | left | straight on | right |
|---|---|---|---|---|
| none | gate to signal | 21 at 1.705 s | 35 at 1.704 s | 61 at 1.692 s |
| none | between signals | 188 at 3.467 s | 107 at 1.698 s | 274 at 1.662 s |
| with | gate to signal | 81 at 2.179 s | 20 at 1.735 s | 40 at 1.746 s |
| with | between signals | 181 at 1.948 s | 76 at 1.689 s | 79 at 1.653 s |

Left turns give way to oncoming traffic, so their headways are not saturation headways alone.
The counts are small beside the vehicles leaving. Its output is evidence about the engine, never
about cities.
