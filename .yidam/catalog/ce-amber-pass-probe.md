---
name: city-engine amber-pass probe
description: An example that counts each tier's vehicles sent by a signalled movement into a signal by the state of its line, green, amber or red, with the share of greens in which each tier sent any in the amber, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/amber-pass-probe.rs
---

Run with `cargo run --release -p game --example amber-pass-probe -- [minutes]`, read at
commit fbf4547. "For each signalled movement out of a link from a gate to a signal or between
signals, micro's vehicles are counted as they cross from the link on to the link it goes to, by
the state of its line on that step, and meso's as its log adds them over a step, by the state of
its line as the step begins; a green with its amber runs from the line's turning green to its
turning red."

Over 60 minutes at the busiest hour, meso's step 1.00 s, its stop decision using 3.11 s of the
amber at the curve's speed at capacity for every movement, vehicles sent a green:

| link, turn | micro green / amber | meso green / amber | greens with an amber pass, micro / meso |
|---|---|---|---|
| gate, left | 2.551 / 0.107 | 2.524 / 0.232 | 0.107 / 0.954 |
| gate, straight on | 2.908 / 0.167 | 2.828 / 0.180 | 0.158 / 0.988 |
| gate, right | 1.881 / 0.235 | 1.895 / 0.254 | 0.217 / 0.948 |
| between, left | 2.283 / 0.051 | 2.367 / 0.155 | 0.051 / 0.960 |
| between, straight on | 2.976 / 0.091 | 2.759 / 0.106 | 0.083 / 0.988 |
| between, right | 2.228 / 0.329 | 2.461 / 0.329 | 0.291 / 0.948 |

Neither tier sent any vehicle on red. Micro counts 972 left greens between signals and 486 from
a gate, meso 960 and 480: micro's last step lands on the hour, where half the left lines turn
green, and counts that green with nothing sent in it.

Its output is evidence about the engine, never about cities.
