---
name: city-engine arrival probe
description: An example that counts each tier's vehicles coming on to a signalled movement's link in 5 s bins after its green starts, with micro's seconds on the link by the bin each came on in, by link kind and turn.
type: report
location:
  - kind: file
    value: crates/game/examples/arrival-probe.rs
---

Run with `cargo run --release -p game --example arrival-probe`, read at commit eb57428. "For each
signalled movement out of a link from a gate to a signal or between signals, micro's vehicles
first seen on the link bound for it, their next leg on to the link it goes to, and meso's vehicles
newly bound for it on the link, the change in its vehicles there and those it sent on in the step,
are counted by the seconds since the movement's line last turned green, in 5 s bins over the
cycle; and each micro vehicle that leaves by the movement gives its seconds on the link to the bin
it came on in." "Meso's vehicles still reaching speed are bound for no movement and come on to it
only once they have."

At eb57428, on the game's defaults with walkers over 60 minutes, vehicles coming on a green in each
5 s bin after the movement's green starts, and micro's mean seconds on the link by the bin each
came on in; a right or straight-on green lasts 25.0 s and a left 38.5 s:

| link kind | turn | greens | row | a green | 0–5 | 5–10 | 10–15 | 15–20 | 20–25 | 25–30 | 30–35 | 35–40 | 40–45 | 45–50 | 50–55 | 55–60 | 60–65 | 65–70 | 70–75 | 75–80 | 80–85 | 85–90 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| gate to signal | left | 480 | micro | 2.667 | 0.123 | 0.165 | 0.117 | 0.185 | 0.119 | 0.169 | 0.131 | 0.173 | 0.127 | 0.142 | 0.208 | 0.113 | 0.177 | 0.094 | 0.192 | 0.108 | 0.208 | 0.117 |
| | | | meso | 2.733 | 0.153 | 0.153 | 0.153 | 0.153 | 0.153 | 0.153 | 0.153 | 0.153 | 0.153 | 0.151 | 0.151 | 0.151 | 0.151 | 0.151 | 0.151 | 0.151 | 0.151 | 0.151 |
| | | | micro s on the link | 38.8 | 53.1 | 42.0 | 44.1 | 39.0 | 43.9 | 34.6 | 44.4 | 56.9 | 50.7 | 54.1 | 42.1 | 38.6 | 33.8 | 31.3 | 26.4 | 28.8 | 18.2 | 23.9 |
| gate to signal | straight on | 480 | micro | 3.075 | 0.240 | 0.133 | 0.237 | 0.133 | 0.167 | 0.190 | 0.129 | 0.208 | 0.108 | 0.225 | 0.142 | 0.215 | 0.127 | 0.171 | 0.158 | 0.127 | 0.248 | 0.117 |
| | | | meso | 3.018 | 0.169 | 0.169 | 0.169 | 0.169 | 0.169 | 0.169 | 0.168 | 0.167 | 0.167 | 0.167 | 0.167 | 0.167 | 0.167 | 0.167 | 0.167 | 0.166 | 0.165 | 0.165 |
| | | | micro s on the link | 48.2 | 23.0 | 31.2 | 27.9 | 39.6 | 86.2 | 88.9 | 69.7 | 70.3 | 66.6 | 55.7 | 69.7 | 46.6 | 39.9 | 51.8 | 29.4 | 26.8 | 33.4 | 18.9 |
| gate to signal | right | 480 | micro | 2.175 | 0.144 | 0.085 | 0.171 | 0.079 | 0.144 | 0.108 | 0.083 | 0.146 | 0.106 | 0.165 | 0.098 | 0.163 | 0.098 | 0.131 | 0.125 | 0.075 | 0.158 | 0.096 |
| | | | meso | 2.166 | 0.122 | 0.122 | 0.122 | 0.122 | 0.122 | 0.122 | 0.120 | 0.120 | 0.120 | 0.120 | 0.120 | 0.120 | 0.120 | 0.120 | 0.120 | 0.119 | 0.119 | 0.119 |
| | | | micro s on the link | 86.7 | 67.7 | 38.3 | 78.4 | 75.5 | 107.1 | 103.8 | 94.4 | 110.1 | 86.5 | 115.5 | 77.1 | 109.2 | 87.0 | 73.0 | 74.6 | 86.9 | 75.6 | 64.0 |
| between signals | left | 960 | micro | 2.428 | 0.000 | 0.000 | 0.000 | 0.540 | 0.096 | 0.154 | 0.030 | 0.051 | 0.021 | 0.352 | 0.152 | 0.002 | 0.124 | 0.108 | 0.188 | 0.264 | 0.295 | 0.052 |
| | | | meso | 2.526 | 0.011 | 0.001 | 0.001 | 0.201 | 0.387 | 0.102 | 0.073 | 0.070 | 0.049 | 0.207 | 0.231 | 0.032 | 0.030 | 0.149 | 0.169 | 0.223 | 0.323 | 0.268 |
| | | | micro s on the link | 41.6 | — | — | — | 49.5 | 53.9 | 57.0 | 52.1 | 52.3 | 54.1 | 53.8 | 46.3 | 37.5 | 39.1 | 35.2 | 29.8 | 24.6 | 22.9 | 22.5 |
| between signals | straight on | 960 | micro | 2.965 | 0.619 | 0.120 | 0.185 | 0.066 | 0.058 | 0.036 | 0.447 | 0.245 | 0.010 | 0.096 | 0.121 | 0.185 | 0.298 | 0.356 | 0.122 | 0.000 | 0.000 | 0.000 |
| | | | meso | 2.890 | 0.222 | 0.412 | 0.141 | 0.079 | 0.067 | 0.059 | 0.170 | 0.381 | 0.076 | 0.041 | 0.151 | 0.185 | 0.243 | 0.328 | 0.307 | 0.025 | 0.001 | 0.001 |
| | | | micro s on the link | 37.9 | 14.9 | 13.9 | 6.7 | 7.3 | 27.6 | 65.2 | 64.1 | 58.1 | 53.5 | 53.2 | 49.1 | 47.9 | 41.2 | 42.5 | 44.4 | — | — | — |
| between signals | right | 960 | micro | 2.712 | 0.334 | 0.073 | 0.165 | 0.124 | 0.202 | 0.094 | 0.442 | 0.252 | 0.004 | 0.092 | 0.081 | 0.151 | 0.244 | 0.325 | 0.130 | 0.000 | 0.000 | 0.000 |
| | | | meso | 2.837 | 0.217 | 0.433 | 0.150 | 0.075 | 0.058 | 0.055 | 0.167 | 0.424 | 0.084 | 0.048 | 0.139 | 0.173 | 0.229 | 0.308 | 0.259 | 0.018 | 0.001 | 0.001 |
| | | | micro s on the link | 79.7 | 62.7 | 44.9 | 35.8 | 48.6 | 92.7 | 123.1 | 92.0 | 78.8 | 63.5 | 91.1 | 91.2 | 88.1 | 82.3 | 85.9 | 84.4 | — | — | — |

Micro's and meso's sources feed vehicles at a steady headway. Its output is evidence about the
engine, never about cities.
