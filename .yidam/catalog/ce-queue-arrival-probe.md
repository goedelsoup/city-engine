---
name: city-engine queue-arrival probe
description: An example that times each of micro's vehicles' arrival at its line or the queue before it, on links into a signal, against the line's cycle, sets the red it meets against a uniform arrival's, sums the seconds it then stands at a line not green, and names what holds its lane's head when it arrives standing on a green.
type: report
location:
  - kind: file
    value: crates/game/examples/queue-arrival-probe.rs
---

Run with `cargo run --release -p game --example queue-arrival-probe -- [minutes]`, read at commit
5ad6f53. "A vehicle's arrival is the first step it stands, below 0.1 m/s, on the link, or the step
it crosses on to the next link if it never stands there. At its arrival the line its lane stops
at gives the seconds until it next turns green, 0 while green, and how far through the cycle it
is, counted from the green's start; a uniform arrival would meet a line not green for its red
share of the cycle and wait r²/2C on the mean, r being the seconds the line is not green and C
the cycle. The seconds it then stands while its line is not green are summed until it crosses
on." Of the vehicles whose arrival comes standing on a green, it names what holds their lane's
head, the vehicle nearest its end: a crossing in use over its next turn, waiting to give way as
micro's log names it, standing for neither, or moving. Shares are of all vehicles crossing on by
the turn. Unlike the [arrival probe](ce-arrival-probe.md), which times vehicles coming on to the
link, this one times them reaching the line or its queue.

At 5ad6f53, on the game's defaults with walkers, over 60 minutes:

| link kind | turn | vehicles | arriving not green / red share | s to green / r²/2C | s standing, not green |
|---|---|---|---|---|---|
| gate to signal | left | 1292 | 0.542 / 0.567 | 12.92 / 14.45 | 16.15 |
| gate to signal | straight on | 1476 | 0.636 / 0.722 | 18.74 / 23.47 | 23.88 |
| gate to signal | right | 1016 | 0.720 / 0.722 | 21.68 / 23.47 | 43.21 |
| between signals | left | 2269 | 0.507 / 0.570 | 11.33 / 14.62 | 20.31 |
| between signals | straight on | 2944 | 0.669 / 0.722 | 17.28 / 23.47 | 20.04 |
| between signals | right | 2455 | 0.800 / 0.722 | 24.97 / 23.47 | 42.26 |

Between signals, left-turners' arrivals by tenth of the cycle from the green's start (a left
line is green 0.433 of it) were 0.197, 0.019, 0.011, 0.230, 0.086, 0.040, 0.119, 0.094, 0.073
and 0.130, and those arriving in each stood 1.1, 12.9, 14.9, 28.4, 30.4, 44.8, 32.5, 26.3, 16.3
and 9.1 s at a line not green. From a gate they arrived 0.156, 0.032, 0.111, 0.115, 0.099, 0.062,
0.102, 0.128, 0.105 and 0.088, standing 0.9, 9.8, 15.3, 17.1, 14.9, 40.5, 32.7, 23.1, 13.0 and
4.0 s.

Arriving standing on a green, by what held the lane's head, share of all and seconds then
standing at a line not green:

| link kind | turn | a crossing in use | giving way | standing, neither | moving |
|---|---|---|---|---|---|
| gate to signal | left | 0.127, 25.7 | 0.050, 17.6 | 0.000, — | 0.012, 14.5 |
| gate to signal | straight on | 0.032, 47.5 | 0.000, — | 0.001, 64.0 | 0.008, 73.5 |
| gate to signal | right | 0.111, 46.8 | 0.000, — | 0.006, 62.5 | 0.023, 60.7 |
| between signals | left | 0.091, 48.6 | 0.082, 38.2 | 0.001, 0.0 | 0.020, 15.4 |
| between signals | straight on | 0.011, 64.8 | 0.000, — | 0.000, 65.0 | 0.002, 9.3 |
| between signals | right | 0.051, 75.8 | 0.000, — | 0.001, 93.6 | 0.016, 36.9 |

Its output is evidence about the engine, never about cities.
