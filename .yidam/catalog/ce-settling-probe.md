---
name: city-engine settling probe
description: An example that settles a map's gravity model by feedback from assignment, giving the passes it takes, the time on the machine, and in the busiest hour the share of trips run block to block and their mean drive, spread by what each end sends alone and by the settled gravity model, on the starter city and the larger city.
type: report
location:
  - kind: file
    value: crates/game/examples/settling-probe.rs
---

Run with `cargo run --release -p game --example settling-probe -- [map]`, read at commit
f5d6edaa, the game at 4dc3c978; the output below is the starter city and then
`larger-city.toml`. It parses the map, which carries no deterrence, settles it with
game::settled_in under MesoDefaults and MacroDefaults, and reads the busiest hour's trips by
game::city_trips on the parsed city and on the settled one. Its output:

    starter-city.toml: table-14/hbw b -0.02 c -0.002050 per s, settled below 0.001 of the hour's trips moved
    2 passes, 0.06 s on this machine
    hour 17, by what each end sends: 0.0201 of 1.2378 vehicles a second run block to block, 1.6%, 37.2 s apart on average
    hour 17, gravity: 0.0201 of 1.2378 vehicles a second run block to block, 1.6%, 36.9 s apart on average

    larger-city.toml: table-14/hbw b -0.02 c -0.002050 per s, settled below 0.001 of the hour's trips moved
    2 passes, 0.74 s on this machine
    hour 17, by what each end sends: 0.5400 of 1.0080 vehicles a second run block to block, 53.6%, 86.3 s apart on average
    hour 17, gravity: 0.5400 of 1.0080 vehicles a second run block to block, 53.6%, 82.2 s apart on average

The share of trips run block to block does not move, as a gate's trips keep their share. The
times on this machine are not part of what the probe reports about the engine.

Read again at 9966c864, the game at 307f70f9, where only the cells holding a block's end are
settled and a settle starts from the drive the city last settled on; the parsed map carries none,
so the probe's settle starts from free flow as before. Its output:

    starter-city.toml: table-14/hbw b -0.02 c -0.002050 per s, settled below 0.001 of the hour's trips moved
    2 passes, 0.06 s on this machine
    hour 17, by what each end sends: 0.0201 of 1.2378 vehicles a second run block to block, 1.6%, 36.9 s apart on average
    hour 17, gravity: 0.0201 of 1.2378 vehicles a second run block to block, 1.6%, 36.7 s apart on average

    larger-city.toml: table-14/hbw b -0.02 c -0.002050 per s, settled below 0.001 of the hour's trips moved
    2 passes, 0.75 s on this machine
    hour 17, by what each end sends: 0.5400 of 1.0080 vehicles a second run block to block, 53.6%, 85.9 s apart on average
    hour 17, gravity: 0.5400 of 1.0080 vehicles a second run block to block, 53.6%, 81.9 s apart on average

The mean drives fall by a few tenths of a second from the reading at f5d6edaa.
