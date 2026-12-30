# city-engine

A city-builder game engine whose simulation is grounded in a family of knowledge corpora
rather than in hand-tuned constants. Each corpus is a sibling repository owning one question;
[`corpora.toml`](corpora.toml) lists them.

```
land use ──trips──▶ travel demand ──loads──▶ traffic-design
   ▲                     ▲   ◀──delay, safety──┘        │
   │                     └─accessibility─┐       emissions, noise
urban land markets ◀───────────────────────┘             ▼
   ▲                                       urban environment / health
   └──costs, tax base── civic infrastructure ◀──right-of-way──┘
```

## How the engine uses the corpora

- **Parameters and rules** come from each corpus's engine pack: models with structured
  parameters, and mechanism effect tables, each value carrying its evidence tier.
- **Conformance tests** come from corpus findings: the engine must reproduce, within stated
  tolerance, the empirical results its models are validated against.
- **Gameplay defaults** fill only the gaps where a corpus is `[open]` or silent, or picks
  among candidates a corpus exports without naming one for the engine's use. They live in
  [`gameplay-defaults.toml`](gameplay-defaults.toml), each labelled not a corpus claim with
  the gap it fills, and are never written back to a corpus. Where a pack omits a value its
  corpus holds, for want of an engine unit or because the node states it only in prose, the
  default, or the harness rule in `conformance/harness.toml`, quotes the node's span and tier,
  and `check-spans` holds it to the node. Where the engine runs without a value its corpus
  holds, by choice, the default is of the declined kind: it quotes the span it declines, and
  `check-spans` holds that to the node as well.
- **Divergences** — the engine failing a fixture — go back to the corpus as an open question,
  never as a finding. Simulation output is evidence about the engine, not about cities.

[`docs/corpus-contract.md`](docs/corpus-contract.md) has the detail.

## Status

The stack, fidelity tiers, space and time model are decided ([`docs/decisions.md`](docs/decisions.md)):
a headless deterministic Rust core, with a thin Bevy front end, `crates/viewer`, begun.

Built so far is the corpus contract's consumer side, with packs from all six corpora, plus one
slice of traffic:

- [`schema/engine-pack.schema.json`](schema/engine-pack.schema.json) defines the engine pack
  every corpus is held to. Its cost section carries money in its own price year's dollars, as
  `USD2002/lane-mi*in`, with each line's cost basis quoted as its scope, and from `10ed2314`
  which part of the life cycle the line prices, capital, operation, maintenance, renewal or
  debt service, as the node's `cost_component` holds it, optional until the corpus exports it;
  from `fe7a9850` the binding refuses a line a gameplay default names by node the day it carries
  a part other than the one the game prices there. Years are never
  converted into each other in a pack, and only the game carries a line by a price index, as its own choice. Its revenue section carries a
  rate the same way, in the unit the source prints, as `USD2025/CCF` or `USD2025/account*month`,
  a water rate's usage blocks with their bounds, and a property tax as a ratio, `USD/100 USD`,
  with the year levied as a note; from `ca8bf504` a line may carry the design points its source
  prints beside the rate, a part of it by purpose, a portion earmarked, a cap, a typical account's
  use, a revenue share targeted or the stock a figure is spread over, each keyed as the source
  names it, in the unit it prints, with its own tier and span, and from `e6ba169b` the binding
  refuses a gameplay default read around the pack the day a line carries a design point read from
  the default's node. Its value section carries what an asset is worth, a market,
  appraised or taxable value or a sale price, in dated dollars per dwelling or per square foot of
  floor, as `USD2024/dwelling` or `USD2024/ft^2`, naming the measure it is; a cost may be per
  square foot of floor too. Its price index section carries a series as its publisher prints
  it, in unit `index`, with its scope and base quoted, the period each value averages, and its
  values by year, quarter or month, each with its span and a note where it needs one; a year
  the source does not print is absent, never filled in. A line carried by a series is the
  engine's step, labelled as the engine's.
- `crates/pack` is the loader. It refuses `[open]` claims, validates against the schema, and
  lists every `[inference]` value for debug tools. It also reads `gameplay-defaults.toml`.
- `crates/sim-core` holds IDM on a single-lane ring, Weidmann speed–density, the
  meso → micro cordon handover, ITE's average-rate method for a site's trip ends, two site
  trip adjustments (Handy's smart-growth model, NCHRP 758's person-trip conversion), a 24-hour profile of the day's trips, which
  NTS's start-time distribution and ITE's vehicle time-of-day shares both fill (`trips`), and WHO HEAT's walking and cycling benefits. It also holds the first
  network slice: a lane graph (`network`) with IDM vehicles on it (`micro`). Vehicles cross
  junctions on zero-length connectors, and stop or go at fixed-time stop lines, once the
  green ends, by Gazis–Herman–Maradudin's stopping distance on the pack's NCHRP 731 set. A
  line may have an amber after its green. A queue's head moves off with the pack's free-start
  a, 1.9 m/s² on the Lankershim set, until a vehicle comes within 60 m ahead, the set's
  free-start clear distance; every other
  vehicle drives by the set's a. A lane change is judged by the set's a, a head's own lane as
  well as the one beside it; judged by what it drove, a head saw every lane beside it as better
  and changed lane and back each step, which was over nine in ten of micro's lane changes in the
  starter city until that was fixed. Where two lanes' paths cross in a junction, the log
  records the post-encroachment time between the streams; nothing steers by it. Its least, 1.25 s
  in the starter city, is a permissive left turn moving off from about s0 short of its lane's
  end as the oncoming vehicle clears the point, so s0 and a set it, not the all-red. Where a run allows
  it, they change lane by MOBIL's symmetric rules on the pack's b_safe and Δa_th, with the
  politeness p a gameplay default. sim-core also has MOBIL's asymmetric, keep-right rules on
  the pack's Δa_bias; only a probe runs them. A lane change counts a vehicle about to cross into the
  new lane as its follower there, and one gone on from that lane whose rear still hangs back
  onto it as its leader; a vehicle whose own rear is still back over the junction it has
  crossed does not change lane. A route may ask for a lane change to reach a turn; a vehicle
  off course moves toward it whenever MOBIL's safety criterion allows, a gameplay default, since
  MOBIL puts route-driven changes outside it, and one that reaches its lane's end off course
  misses the turn and goes on where its lane leads. One refused a lane nearer its turn is let
  in: the nearest vehicle in that lane wholly behind its rear holds back from it while it would
  brake no harder than b_safe (gameplay default `micro-let-in`; `none` is offered for a trial).
  One still refused falls in: it follows that lane's rearmost vehicle ahead of its rear as a
  leader, braking no harder than b_safe, while it can still stop behind it, to take the lane
  behind the queue (gameplay default `micro-fall-in`; `none` is offered for a trial).
  A vehicle in a lane that gives way, too near its end to stop by the stopping decision, still
  gives way while braking at b_safe would stop it there, and a change into such a lane where it
  would have to give way counts the braking for the lane's end against it, as for a red
  (gameplay default `micro-give-way-at-b-safe`; `none` is offered for a trial). Without it a
  left turner that changed lanes late at 17.9 m/s crossed 0.70 s ahead of the oncoming flow;
  with it, over an hour on four seeds, conflicts under 1 s fall from 0.75 to 0.25 a run for
  some 1.8% more time a vehicle in the city, and the game's least post-encroachment time over
  20 minutes rises from 1.10 s to 1.25 s (`--example trials-together-probe`, `--example
  pet-probe`). Figures below measured before e63e0128 were measured without it.
  Each of these, and the trials that are off unless set, is a `game::Trial`, set by
  `Game::set_trial` and kept when the city is laid again after a street is built or closed; the
  viewer's `T` picks one and `Y` flips it.
  Figures below measured on the game before letting in became its default, at 915d272, were
  measured without it, and those before falling in did, at 30b8e38, without falling in. A lane is on course if it leads on to the
  link the route takes next, onto a lane there that leads on to the link after, so a vehicle
  going straight on may take any lane that goes straight on. A change asks only that neither
  new neighbour overlap the vehicle, and MOBIL bounds braking, not gaps, so a vehicle may change
  in closer behind its new leader than s0: over the starter city's first hour that put 15 pairs
  inside s0, down to 2.42 m, while vehicles that only followed stayed at s0. Asking s0 of room
  would be the engine's own bound, which traffic-design does not hold, so it was tried and not
  kept (`MicroSim::close_gaps` records each pair inside s0). Of the hour's 237 changes back to
  the lane left within 10 s, all are MOBIL's: some a vehicle moving aside for a follower that
  its route then brings in behind it, most MOBIL's weighing turning as speeds change, since a
  change is instant and nothing holds a vehicle in its new lane; leaving the bound follower out
  changed nothing in the run but the count, so it was not kept (`MicroSim::changed_lanes`
  records each change and whether it was for the route).
  `discharge` measures queue discharge at a line, as the Lankershim finding counts it.
  `meso` loads the same lane graph as a cell transmission model, counting vehicles by cell
  rather than following them. Its flow–density curve is the uniform equilibrium of the
  micro IDM set, a gameplay default, since no corpus exports a vehicle flow–density relation
  for meso. `lens` joins the two: meso runs the whole graph and holds the links inside a
  cordon, which micro drives. Vehicles meso sends in spawn at the cordon at the equilibrium
  speed of the density they came from, vehicles leaving are handed back to meso, and micro
  sees a meso leader beyond the cordon, so queues spill back across it. The lens can move,
  turning micro vehicles into cell counts and back, and conserves vehicles throughout, though
  not their identities or routes. Meso's sources all scale by one demand factor. Each crossing waits up to about a meso step on the other
  tier's clock, and a vehicle brought in is never faster than it could stop from at a line
  that is not green. Meso keeps a line open into its amber for as long as vehicles too near to
  stop take to reach it, by the micro stop decision, judging a queue still leaving at each
  vehicle's speed on its curve's wave, a gameplay default, since no corpus exports how much
  of the amber drivers use, and charges a vehicle leaving a queue the time
  micro's IDM set loses reaching speed, another, since no corpus exports lost time. `assign` routes trips to user equilibrium by conjugate Frank–Wolfe, each meso
  movement costing the pack's BPR function at its lanes' capacity on the meso curve for the
  share of the cycle its line is open; the assignment and the capacity are gameplay defaults,
  since travel-demand holds route choice only as an inference and no corpus exports a
  movement's capacity. Micro and meso both log the metres vehicles drive on each link, and
  `emission` charges them non-exhaust PM2.5 at urban-environment-health's Tier 2 factors, the
  first source term the engine runs: road wear at a fixed rate, and tyre and brake wear scaled
  by their corrections for the trip's mean speed. The set is the one the pack names: its Tier 1
  context sends vehicle-km disaggregated by speed to Tier 2, and every metre the engine drives
  has a mean speed. Micro logs
  each vehicle's metres and seconds from when it was placed to when it left, and its metres
  take that mean speed. Meso keeps no vehicle apart from another, so its metres take its mean
  speed over all its vehicles, an engine stand-in. The engine stops at grams a
  link: no bound corpus carries dispersion to a concentration, nor the background, incidence
  and population AirQ+ would need, so it does not run AirQ+ on them. Each block takes what its
  four kerbs emit, the links with it on their right (`--example block-pm25-probe`): in the
  starter city every block's kerbs carry 1.56 to 1.66 g an hour from 07:00, and the mixed block,
  with half the dwellings on the same frontage, about twice any other's per dwelling. The game
  also emits CNOSSOS-EU rolling noise on each link and beside each block
  (`--example rolling-noise-probe`), every vehicle a light one at reference conditions passing
  at the micro set's v0, 72 km/h with no speed limit: a link's level follows its
  flow alone, and the blocks' kerbs lie within 0.3 dB of each other. Propulsion noise is not
  held. The game takes each street's two ways to the buildings beside it, 6.6 and 17.4 m away
  across the level's sidewalk and lanes, as a line source on hard ground, with no ground effect
  or screening, and weights each hour's level into an Lden, a block hearing its loudest side
  (`--example noise-exposure-probe`). The Lden's 5 and 10 dB penalties, its hours, day from
  07:00, evening from 19:00 and night from 23:00, and the 54 dB threshold of
  urban-environment-health's heart disease effect are read from its pack's exposures, from afddd516.
  Every façade in the starter city hears 65.6 to 67.2 dB, so every dwelling's relative risk of
  ischaemic heart disease is raised by about 1.064, and 40 rounds of growth add 0.05 dB.
  `Game::noise_health` weights that risk over the dwellings, and the viewer's `N` key shows it
  (`--example noise-health-probe`): every street signed 30 km/h lowers it from 1.06440 to
  1.05018, the streets beside homes alone to 1.04988, and no lever brings a dwelling under the
  threshold. It counts no cases, since the corpus holds no baseline incidence for any city.
  `Game::noise_annoyance` reads Guski 2017's curve of the residents highly annoyed by road noise,
  which urban-environment-health holds at `[verified]` and its pack does not export, around the
  pack as gameplay defaults with their spans, and `N` shows it too
  (`--example noise-annoyance-probe`): 23.4% of the dwellings' residents as founded, 364 of
  1,560 dwellings, 19.6% with every street signed 30 km/h or the streets beside homes alone,
  and the odds of being highly annoyed at 30 km/h 0.737 of the founded city's by the review's
  pooled slope. The curve is graded low quality by its review, has its minimum near 45.6 dB at
  about 7.9% and attributes nothing below about 50 dB, so no lever ends an annoyance it counts.
  `Game::active_health` gives WHO HEAT's benefit of the walking and cycling the day's trips make,
  for a worker making each commute at the mean trip, and `N` shows it too
  (`--example active-health-probe`): walking takes 0.01173 off the risk as founded, and no lever
  moves it past 0.01196. A trip walks its shortest way on foot between its links, along any
  street either way and those closed to vehicles too, rather than its drive, which leaves the
  founded city walking 17.92 min a week. Closing streets to vehicles, one or four together,
  moves that by no more than 0.02 min while it adds up to 8.0% to the vehicle-km a day
  (`--example on-foot-probe`). `Game::set_near`, a trial that is off unless set, spreads what
  each end sends to the blocks by ARSW's commuting decay in the time between them, its gates'
  share untouched, and `N` gives the trips walked and walking's share. In the starter city only
  1.6% of the busiest hour's trips run block to block, so it leaves walking's share at 0.0984, as
  founded (`--example near-trips-probe`). `larger-city.toml` is a second map, 49 blocks with one
  site a side, loaded by `Game::load_map`, on which 53.6% of those trips run block to block and
  walking's share is 0.2776. Near trips spread its blocks' trips farther apart than the gravity
  model does, so with five rounds of development, founded on that map by
  `DevelopmentDefaults::founded_on`, they lower the share to 0.2771, while the trips walked are
  longer and HEAT's risk off rises from 0.01232 to 0.01235
  (`--example near-trips-probe -- 5 larger-city.toml`). The viewer and the headless example
  take a map too, `cargo run --release -p viewer -- larger-city.toml` and
  `--example headless -- 10 10 larger-city.toml`, and the viewer founds its prices and rounds of
  development on the map it shows; `free-city.toml` is a third, founded on streets at odd angles
  rather than a grid. The walkers' neighbours are found among them sorted by cell,
  not in a grid over the whole city, so the starter city's headless run goes at about 410 game
  seconds a real second and the larger city's at about 100, from 116 and 37 before, on the
  same machine and with the same output. The routes the game splits trips on grow one tree an
  origin, not one a trip, so the larger city loads in about 2.7 s, from about 6.
  `Game::load_under` signs the streets with a speed limit, and drivers give up 40% of their
  desired speed's excess over it, a gameplay default read from traffic-design's Welsh and
  Edinburgh falls in mean speed; every meso curve, the assignment, the mode split and the noise
  follow the slower cars (`--example speed-limit-probe`). At 50 km/h the cars want 63.2 km/h, a
  lane carries 1841 vehicles an hour rather than 1928, and the average dwelling hears 1.4 dB less,
  while the city drives almost as far. `Game::set_speed_limit` signs or lifts a limit on a
  running game, which then drives as one loaded with it, and the viewer's `S` key steps it.
  `Game::set_street_limit` signs single streets with a limit of their own
  (`--example street-limit-probe`): the 44 of 80 links beside homes signed 30 km/h move 1.5% of
  their traffic onto the other streets, and the average dwelling hears 63.98 dB, as quiet as with
  every street signed, while the loudest block grows half a dB louder. That block is an office
  block with no dwellings, and signing its street too only moves the traffic onto the next
  street between the office blocks, which reaches 68.47 dB (`--example loudest-block-probe`).
  The cordon charge does not reach that traffic either: at 4 dollars it cuts the vehicles
  crossing into the office blocks by 8%, but the traffic past them and the loudest block hardly
  change, since most of it passes through (`--example cordon-and-limit-probe`).
  The game narrows no street, and a driver's desired speed reads no lane width: the grid's
  3.6 m lanes set street widths, crossings and asphalt only, and works that close a lane each way
  on the 32 links they meet leave every desired speed as it was. traffic-design's lane-narrowing
  mechanism holds, at inference, that a narrowing a driver feels or must steer around lowers
  speed a few mph, 4.5 with rumble strips and 1 to 4 at kerbed chokers, beside Ewing's 2.6 for
  narrowings, and that lane width alone is not shown to set speed; the four falls are read around
  the pack as comparators read by nothing in play. Taken off the cars' 71.96 km/h on the 44 links
  beside homes, the largest moves 0.9% of those streets' vehicle-km onto the rest and leaves trips
  and walking about as they were, where the homes signed 20 mph in a city signed 30 take 4.0 mph
  off the cars there and 6.3 km/h off the heavy vehicles, which a fall from the cars' speed never
  reaches (`--example narrowing-speed-probe`).
  `Game::vehicles_a_day_marked` follows a class of trips along the assignment's routes, and by
  it 71% of the vehicles past the office blocks travel between two of the city's gates, as do
  most of those the homes' limit adds there (`--example through-traffic-probe`).
  `Game::set_closed` closes streets to vehicles, a modal filter: no route enters a closed link
  on meso or micro, and a block's trips leave by its other kerbs. Closing the street between the
  office blocks sends that traffic back past the homes rather than round the edge: the
  vehicle-km beside homes rise 4.4%, or 5.1% with the homes' streets signed, and the average
  dwelling hears 0.22 dB more either way (`--example modal-filter-probe`). No other street does
  better: closed one at a time, each of the 16 that are neither a gate's nor needed by some
  trip makes the average dwelling louder, and the one between the office blocks least
  (`--example closure-sweep-probe`).
  `Game::build` builds streets along a lattice of the grid's streets, a line through the middle
  of each block and one through the band round the grid: works take a lane each way from each
  street they meet, the
  street opens after a game day, a gameplay default, and the city is laid again as it opens,
  its clock and state carried on. A built junction gives way in the band and runs signals in
  the grid unless the player chooses (`Game::set_control`); `Game::demolish` takes a street
  down, and `Game::build_cost` prices one at FDOT's U01 new construction of a two-lane urban
  arterial, shared over its two lanes, about 1,331 2021 dollars a lane-metre, a gameplay default
  picking one of the five models civic-infrastructure's pack exports. A ring round the grid, 8960
  lane-metres at 11.9 million 2021 dollars, takes the traffic between gates off the homes: the
  vehicle-km beside homes fall from 14909 to 1802 and the average dwelling hears 58.97 dB
  rather than 66.79, because a signalled junction costs about 25.6 s straight on at no flow
  and a ring segment 5.7 s. With it open every street but a gate's may be closed, and each
  closure still makes the homes louder (`--example bypass-probe`).
  A street built across a block cuts it in two as it opens: the road takes 0.1765 of its floor
  and dwellings, and the rest splits evenly between two halves that keep its land use, each
  with its own kerbs and trip end; demolishing the street makes it whole again without the
  strip. Across the office block the new street carries 1004 vehicles a day and the block's
  loudest side falls from 66.54 to 65.32 dB; across a home block its price of a dwelling's
  floor rises from 0.9489 to 1.0583 (`--example cut-block-probe`). A second street the other
  way cuts a block into quarters, leaving 0.6782 of it, and one that would cross a block only
  part way is refused. Prices stay with the block, and development grows each part alike: a
  cross through a home block raises its price to 1.1700, enough that a round of development
  grows it (`--example quarter-block-probe`).
  `Game::build_street` builds a street by its points, off the lattice: a run between points on
  the plan, at any angle, whose ends land on streets, founded or built, which makes no two
  junctions nearer than 40 m, the least junction spacing, and meets no street at less than 45°,
  the least meeting angle, both gameplay defaults, since traffic-design's pack exports neither. It is costed, opened and laid as the lattice's are, and a block it cuts splits by
  the area each part keeps; a part the lattice cannot name is labelled by its centre
  (`Part::At`). Through a home block's middle it cuts the block exactly as the lattice's two
  segments do, to the link, and the links' vehicles a day match within 1e-6; 48 m from the
  block's east side it leaves parts of 127.06 and 70.59 dwellings, and an east–west street from
  the founded street to it makes a T off the lattice, 620 vehicles a day on the new streets;
  one 20 m from a founded street, one stopping 20 m short of the next, too near it for a
  turning head, and one whose bend would cross
  the T's street 22 m from its end are refused (`--example free-street-probe`). `Game::demolish_street` takes one down and
  `Game::set_control_at` switches a junction it makes; saves record it as `[[street]]` with its
  points, and a lattice save loads as before.
  A city may be founded on a map that is not a grid: `[map]` gives its size and its streets'
  lanes, lane width and sidewalk, and a `[[map.street]]` each founded street by name and its
  points, from the edge or another street to the edge or another street. The blocks are the
  faces the streets close off, each named in `[[demand.block]]` by a point `at` inside it; a
  founded street's gate is where it ends on the edge, and a site names its street by name and,
  where the street meets the edge at both ends, the side its gate is on. The ground between the
  outermost streets and the edge is built on as a grid's band is, and a founded junction runs
  signals unless a `[[junction]]` chooses give-way, so a map whose junction's legs do not pair
  up on two axes is refused until one does. Such a city has no lattice: streets are built by
  points only. [`free-city.toml`](free-city.toml) is the third map, seven streets at odd angles
  closing off four blocks between them, with a street that ends on another, one between two
  others with no gate, and a T; it loads in the viewer, the headless example and the probes
  that take a map, and the grid maps load unchanged, to the digest
  (`the_grid_maps_lay_out_as_they_did`).
  A junction a street makes at an angle sorts its legs by bearing and classes each turn by the
  angle between the leg in and the leg out, through within 45° of straight on, else left or
  right; signals group the legs on two axes, the founded street's first, and a junction whose
  legs do not pair up across it, or with more than four, cannot be signalled, so a street that
  would make one where signals control is refused; where streets give way, each lane yields to
  every lane of a higher rank it conflicts with, major through and right before major left and
  minor right, before minor through, before minor left. A diagonal across the starter city at
  45° crosses two founded streets and makes two T's, every junction signallable; at a crossing
  each leg's crossing is 18 m, square to the leg and 25.3 m out from the junction's point, and
  walkers go round a 135° corner 42 m along the kerb between crossings and round a 45° corner
  not at all, as the two crossings' feet meet; three streets meeting a founded street at one
  point make five legs, which signals refuse and where the leg at 45° gives way to those at 0°
  and 180° and the leg at 135° to all four others; a street off a founded street at 30° is
  refused for its angle (`--example free-junction-probe`). Crossings are laid at signalled
  junctions only, since the engine has no model of a walker waiting for a gap where streets
  give way.
  A street by points, built or founded, may bend: a point between its ends where the plan makes
  a junction of two legs that turn is a bend, with a radius from the street's `bends`, one for
  each such point, or 30 m, a gameplay default, where it gives none; a radius of 0 or less, or
  arcs that do not fit along the stretch between two bends, are refused. Every piece ending at a
  bend has its desired speed capped at traffic-design's fastest-path speed–radius relation at
  that radius, V = 3.4614 R^0.3673 in mph with R in ft, the exponent and, from afddd516, the
  coefficient both read from the pack's set, its context saying R is in ft; a car reaches a bend
  of 30 m at 30.0 km/h against a cap of 30.1, one of 15 m at 23.3, and the same point on a
  street run straight at 52.1, and meso loads the pieces at the capped speed, so a bent street
  through a home block carries 573 vehicles a day where the straight one carries 3823
  (`--example bend-probe`). A lattice corner and two streets' ends meeting are junctions, not
  bends, and the speed a car takes a turn at stays open. The corpus's own warning, that the
  relation overpredicts on a curve drivers are slowing into, and TTI's advice against using it
  for a corner turn, are quoted beside the choice, which is the engine's.
  A street by points may end within a block, as a cul-de-sac: its end is a junction of one leg
  where every lane in runs on into the lane out, a bend of π, and the street's last piece out
  and back is capped at the relation's speed at the gameplay default `cul-de-sac-radius`, 6 m,
  4.62 m/s, since no corpus the engine reads sizes a turning head; traffic-design's U-turn node
  holds STATS19 collision counts and no geometry. Both kerbs face the block the head lies in,
  which stays one block with the street's kerbs among its own, and the head counts no
  intersection; the sidewalks run on round the head between its kerb and the building line and
  meet, so a walker turns round and the walkway gains no end, and the block's walls follow the
  slit the street makes. The head needs a street's width and two sidewalks between it and the
  streets round the block, 24 m on the starter city, and a street that would end in the band,
  on nothing, is refused as before. A spur 60 m into the starter city's south-west block makes
  the block seven kerbs, its 60 m ones a tenth of its trips each and its 120 m sides a fifth,
  carries 137 vehicles a day out and 139 back, and adds one intersection, the T at its mouth;
  Cross Lane stopped short of Hill Street leaves the free city three blocks instead of four
  (`--example cul-de-sac-probe`).
  The viewer's `R` key enters build mode: the nearest buildable segment is drawn dashed, a click
  picks it, Enter builds and Escape lets go, and before building the readout gives the cost and
  a forecast laid off the frame (`Game::laying`) of the vehicles a day on the new streets and
  the change beside homes, every link shaded by what it gains or loses. A click on a built
  street asks to demolish it, one on its junction switches its control, and works are drawn
  hatched with the time before they open. `X` switches build mode to points: a click places a
  point snapped onto a street within reach, at any angle, crossing it from the last point placed
  where it can, Enter builds the
  street through them with the same cost line and forecast (`Game::laying_street`), and a street
  built by points is demolished and its junctions switched like the lattice's. The viewer lays a player's changes on a thread of
  their own (`Game::set_laying_off_frame`), and works are laid 600 game seconds before they
  open, so neither holds up the frame: building the ring holds the call 859 ms on the frame and
  no frame over 7 ms off it, and the ring opened so differs from one laid open at once by at
  most 0.000 vehicles a day (`--example laying-probe`).
  The viewer's `H` key signs those streets, and its readout sets the loudest home and the
  loudest block beside the average dwelling. The
  city has heavy vehicles, from its industrial parks and its homes. An industrial park sends
  0.17 of its trip ends as heavy vehicles, ITE's weekday daily truck share for land use 130 from land-use-activity's pack, a ratio of averages at `[inference]`, held in
  every hour by the engine's reading. A home sends the QRFM's household trucks from the same
  pack, 0.099 single-unit and 0.038 combination destinations a dwelling a day, counted twice for
  the truck's leaving again, 0.274 heavy trip ends a dwelling over its land use's own ITE rate:
  0.0291 of the trip ends at 210 to 0.0604 at 221, held in every hour too. The doubling, and
  driving the QRFM's 0.251 four-tire trucks as cars, are the engine's reading. Heavy vehicles
  are 12 m long and want two thirds of a car's speed, gameplay defaults borrowed from
  traffic-design's freeway on-ramp scenario, and in the starter city 0.075 to 0.186 of each
  link's vehicles are heavy. Each link's heavy share is the heavy trips'
  flow through it as the assignment follows them on its own routes, over all of it; micro
  spawns heavy vehicles in that share and logs their metres apart, and meso's heavy metres are
  its metres in it. How the heavy vehicle drives beside the figures traffic-design holds for
  trucks is measured, not played (`--example heavy-driver-probe`). The pack at `0bd97e7b`
  exports no vehicle type, and the corpus holds its trucks in prose only: Treiber and Kesting's
  freeway truck column (80 km/h, T 1.8 s, s0 3 m, a 0.5 and b 1.0 m/s²), their time gap "of the
  order of 2 s", their simulator's rule of T × 1.1 and a × 0.8 with a 10 m city truck, Kentucky's
  4.42 s saturation headway for a combination truck against 2.19 s for a car, and a 19.8 m
  semitrailer with 0.57 m/s² from a stop, that last at `[inference]` for its metric. The engine
  reads the thirteen figures around the pack as gameplay defaults of the unexported kind, each
  with its span and tier, and builds five comparator drivers from the car set that nothing in
  play reads. In one queue of ten through the harness's red with the fourth vehicle heavy, the
  game's heavy vehicle takes 2.54 s at its position against the all-car 1.81 s, and 4.30 s with
  its follower against 3.56: 1.40 and 1.21 of a car, where Kentucky's combination truck is 2.02
  and HCM 2000's heavy-vehicle equivalent, held out of the pack for its pc/HV unit, is 2.0.
  The freeway column's 0.5 m/s² takes 8.63 s, 4.76 of a car, and the semitrailer 9.01, and each
  holds every later position's crossing speed under 9.6 m/s where the all-car queue reaches
  12.2; the simulator's rule and the T 2 s truck fall at 1.34 and 1.70 either side of the
  game's, and the game's driving at 19.8 m at 1.79. Length moves the headway little beside
  acceleration: 12 to 19.8 m under the game's driving is 2.54 to 3.25 s, the set's 3.81 m/s² to
  the column's 0.5 is 2.54 to 8.63. In the starter city from its busiest hour for 20 minutes
  the game's heavy vehicles run 3.76 m/s to the cars' 4.10 and the column's 2.84 to 3.73 with
  the most vehicles present, and no driver moves the heavy share of micro's metres from
  0.074–0.085 or the exits from 1,161–1,227. The 12 m and the 0.667 stand; which acceleration a
  city truck takes, and a vehicle type the pack could export, are asked in
  [traffic-design-heavy-driver.md](.yidam/asks/traffic-design/heavy-driver.md).
  The probe found two things about the engine itself. The discharge observer timed every rear
  with the run's one vehicle length, so a heavy vehicle's crossings were timed with a car's;
  from `eace5bf2` each vehicle's own length times it, and the measure is unchanged where every
  vehicle is the run's. And micro's leader search read a rear hanging back over a junction only
  along the follower's own route: a vehicle that had crossed onto some other lane with part of
  it still on the lane behind was invisible to a vehicle there, and was projected back along
  that vehicle's route for one standing at its line on another approach, so under the
  semitrailer a car changed lane 0.99 m inside such a rear and the run's smallest gap read
  −7.95 m. From `76b83c7a` a lane is single file to its end: the vehicle gone on from a lane
  whose rear still hangs back onto it leads whatever is on that lane, whichever lane it went on
  to, a lane change asks room of that rear too, a rear from another approach is read as at its
  new lane's start, and a vehicle whose rear is still over the junction does not change lane.
  Under the semitrailer the smallest gap is then 1.25 m, and no pair across a junction is
  sampled in any of the six runs, where 164 were under the semitrailer before the fix and 1 to
  23 under the others. The observer's second head was the placed queue's alone: in the harness
  cars stand 2.98 m short of the line, so the second car's front is 10.97 m back, past the 10 m
  head distance, and no second head was ever counted in conformance; from `76b83c7a` a car
  behind a head belongs to that head's queue, and every conformance figure is unchanged to the
  thousandth. The braking peak the probe prints, 1.8e4 m/s² under the semitrailer, is asked
  and never applied: from `373d2b60` the merge probe (`--example merge-probe`) keeps each step's
  hardest asked braking with the term that asked it, and the peak is the IDM's term against a
  red line, asked of a car caught by the red at crawl speed 0.044 m short of its line behind a
  slow truck, where a stand asks a(s0/s)² and moves nothing. Three such cars stand at a red for
  up to 62.55 s, a whole red, over 1,253 of the run's 24,000 steps, and the hardest braking any
  vehicle applied under that driver is 15.43 m/s². Under the game's own fleet no step asks over
  100 and none over 8 at a stand. Under the simulator's rule one car at 16.09 m/s is asked and
  applies 115 m/s² for one 0.05 s step. From `dcfcfce8` the braking-peak probe
  (`--example braking-peak-probe`) reads that as a lens insert. The car was 10.31 m short of a
  line just turned amber, too close to stop, when the lens put a car onto the lane past the line
  at 13.95 m/s with 5.31 m between them. The insert's test is kinematic: closing 2.14 m/s within
  the gap less s0 evenly needs 0.99 m/s². It passed the insert, and the IDM, whose desired gap
  there is near 33 m, asked 115. Of 20 to 40 inserts a run with a vehicle routed in behind them,
  at most three ask the follower over 4 m/s² under any driver, and this one alone over 8; traffic-design holds
  no node on placing a vehicle (`traffic-design-vehicle-insertion.md`). The earlier reading of the peak, a gap near zero to another approach's vehicle just
  across the exit lane's start, was wrong: such leaders ask at most 2.39 m/s² of a vehicle at
  its line under any driver, with no gap under 2.98 m except the freeway column's 1.29. The
  starter city has no exit lane two approaches may enter together without a rule: its 64
  through-and-left and 64 through-and-right pairs are never green together, and a permissive
  left's yield counts every vehicle on the oncoming through lane, right turners included, as
  traffic-design's Fambro node has them in the opposing flow. Entries onto one lane from two
  links within 5 s of each other are 0 to 6 a run, every one a left after a through at a phase
  change, with a post-encroachment time of 1.80 s or more. The log now carries the braking
  applied beside the asked (`max_braking_applied`), and the engine bounds the IDM's ask
  nowhere; traffic-design's IDM node holds the authors' 2026 simulator flooring the gap in the
  interaction term at s0, so a stand short of the jam distance asks nothing there, and clipping
  the result at −18 m/s². The floor would take the 1.8e4 to 0 and change nothing applied; the
  clip would brake the car asked 115 at 18 over a few steps, losing its 2.14 m/s on a leader
  still moving within 0.2 m of its gap `[inference]`. All of it is evidence about the engine, never
  about cities. Heavy vehicles wear the streets most: the game counts each link's
18-kip equivalent single axle loads, 1.09 a heavy pass and 0.0008 a car's, civic-infrastructure's
truck factors for NHI-05-037's class 9 and light vehicles. Each street's pavement is built for
its own traffic: its ESALs over a weekday's 24 assignments, times 365 and a 15-year design
period with no growth, as civic-infrastructure's design-ESAL model accumulates them, and the
structural number the pack's AASHTO 1993 flexible equation gives for them, on a 7,500 psi
subgrade at mean reliability, worn out at serviceability 2.5. The starter city's streets take
2.89 to 3.41 (`--example street-design-probe`). The subgrade is a gameplay default
(`pavement-subgrade-resilient-modulus-psi`), FHWA's baseline silty clay: civic-infrastructure's
pack carries that soil and a 3,800 psi soft clay from `6024615` (`m_r_silty_clay`,
`m_r_soft_clay`), in psi, the unit the equation's regression takes, and from `2691ed98` the
default names `m_r_silty_clay` and the binding reads its value from the pack, refusing a name
the set does not carry and a figure beside the moduli. On the soft clay the same streets
would take 3.75 to 4.38 (`--example street-design-probe -- 15 3800`), still under HERS's
floors. The factors are the pack's, at `[inference]`
for their unit, and so are the period, a flexible pavement's initial service life, the
reliability and the terminal serviceability, Iowa SUDAS's for a major collector or arterial,
each picked by a gameplay default; that the upper class's serviceability serves every street,
where SUDAS gives a local street 2.0 and a minor collector 2.25, is the engine's choice.
Taking class 9's factor for the game's heavy vehicle, the growth and the subgrade are gameplay
defaults. The game then improves each street by FHWA HERS's pavement
improvement rule from the same pack, checked once a year: a street is resurfaced, 1.8 PSR up to
4.3, when it would end the year below its deficiency level, and reconstructed to 4.6 when it is
already below its reconstruction level. The third of streets with the most weekday ESALs are
classed minor arterials, at levels of 2.6 and 2.0, and the rest collectors, at 2.4 and 1.5. In
the starter city the 27 arterials are first resurfaced in year 14 and the 53 collectors in
year 15, each again about every 14 to 16 years, and none is reconstructed
(`--example resurfacing-probe`). The classes, the share classed arterials and the yearly check
are gameplay defaults; the corpus gives no rule that places a street in a class. Each
improvement is priced at HERS-ST's national average a lane-mile from the same pack, for the
cost class the street's functional class falls in, times the link's lanes and length, in 2002
dollars, the year its source prints (`--example
street-budget-probe`). Collectors and minor arterials share a cost class, so every street
resurfaces at 205 thousand dollars a lane-mile, small urban, the column a gameplay default
picks. Over 60 years the starter city's 33.28 lane-km cost 14.10 million 2002 dollars, none in
the first 13 years and 30 percent in years 14 and 15, as every street is laid new at the
founding. The costs are planning-model averages, not a bid for any street, and the game has no
revenue to set against them yet.
Heavier axle loading wears those pavements faster (`--example pavement-load-probe`). On
pavements built for the city as it loads, a heavy share 1.5 times the industrial parks' lowers
the streets' mean serviceability after 15 years from 2.5 to 1.47, and twice it to 0.39, every
street worn out before then. Development in the starter city stops after 788 rounds, when 52
streets carry more than they were built for and wear out early, and the city's ESALs have risen
from 26,901.3 to 538,539.4 a weekday. Over 12 rounds they rise 0.03%, to 26,909.0, as the grown
homes send trucks of their own, though gate-to-gate trucks
fall, because the trip distribution draws to each end in proportion to what every end sends: the grown block
draws more of the industrial gates' heavy trips, fewer of them cross the city to other gates,
and the links per heavy trip fall from 5.0439 to 5.0433 (`--example distribution-draw-probe`). That is civic-infrastructure's sign for axle loading
on pavement condition, though the engine measures serviceability, not the condition index the
pack names.
Which factor the heavy vehicle takes scales that load (`--example truck-factor-probe`).
civic-infrastructure's pack exports eight sets of truck factors and prefers none; under the twenty
pairings of a car's and a heavy vehicle's factor the pack allows, the starter city's weekday ESALs
run from 6,530 at Pavement Interactive's class 5 to 82,614 at NHI-05-037's class 7, against
26,901 at the default's class 9, and the median structural number from 2.40 to 3.64 against 3.03,
the median HERS floor of 3.75 to 5.25 above it in every pairing. Heavy vehicles carry 98 to 99.8
percent of the ESALs, so a car's factor, 0.0008 or 0.0004, moves the city's by under 1 percent,
and SUDAS's urban truck mixes, which give no car's factor, could take NHI's. The game's heavy
vehicle is QRFM's single-unit and combination trucks at a dwelling, 72 percent single-unit;
weighed so, NHI's classes 5 and 9 give 0.519 and Pavement Interactive's 0.521, beside SUDAS's
Type A 0.492, half the default, while class 6 for the single unit gives 1.263. A smaller factor
builds a thinner street, and the thinner street is the more sensitive to heavy traffic beyond its
design: with the industrial parks' heavy share times 1.5, the mean serviceability after 15 years
is 1.47 at class 9 and 0.33 at class 5. From `6024615` a ninth set carries SUDAS's class factors
and each mix's class shares: its class 9, 1.273, gives 31,395 ESALs and a median structural
number of 3.11, and weighed by QRFM's mix its classes 5 and 9 give 0.602; the class shares
recompose each mix's composite. The default stands; which factor the heavy vehicle takes
is the engine's choice, and the corpus's open sentence on which set fits a street is left where
it is.
An improvement leaves the structural number as it was. civic-infrastructure's HERS node holds
otherwise, at `[verified]`: every resurfacing or reconstruction raises it to at least
1.5 + 0.75 an inch of D_f, Table 4-9's thickness for the ESALs forecast over the design life,
and the pack carries the six thicknesses from `6024615` in inches (`df_flexible_*_esal`, the
whole table), the schema holding the inch from `7f56928c`. From `2691ed98` the binding reads them
from the HERS set, for a probe and nothing in play (`--example street-redesign-probe`). On the starter city the floor is 4.5
for the 49 streets forecast under 2 million ESALs and 5.25 for the 31 over, against structural
numbers designed at 2.89 to 3.41; a street raised so at its first resurfacing lasts 146 to 423
years at its day's ESALs and is next improved in year 193 to 547, where the game improves each
3 to 4 times in 60 years. Loaded at 1.5 or 2 times its founding ESALs the game improves a street
5 to 8 times in 60 years and HERS's rule once. The same probe designs the city to the growth
factors the corpus could give it: at SUDAS's formula over the game's 0.97 %/yr regional growth,
1.0708, the first resurfacings move to years 15 and 16 and the street line over 60 years falls
from 235.0 to 212.0 thousand 2002 dollars a year; at the pack's 1.692 to years 23 and 26, and
141.3; the city's own development grows its weekday ESALs 0.029 % in 12 rounds, a factor of
1.0002 over 15 years at that rate. Nothing in the corpus says when a street is designed again.
Each street is designed once, for the weekday ESALs it carries as the city is founded, and
wears by those it carries now, a gameplay default (`pavement-design-load`), so development
reaches the street budget (`--example development-budget-probe`), though in the starter city
too little to show: the street line stays within 1.2% of 261.5 thousand 2002 dollars a year over
100 years through 12 rounds, no link moving more than 0.9% from its design. The heavy trips follow the
assignment's own routes, as marked trips that take every step its other trips take; each put
whole on its cheapest route instead, they jump between nearly tied routes as development
nudges the costs, swinging links' heavy vehicles by up to 17.0%, and before the homes sent
trucks by 23.3%, raising the street line then by as much as 1.7% for no reason of the land's
(`--example heavy-route-probe`).
The same resurfacing sets how much sunlight the streets reflect, the last of
urban-environment-health's source terms to run (`--example street-albedo-probe`). Each link's
lanes, 3.6 m wide, take asphalt's solar reflectance from the pack's roesler-sen-2016 set,
Roesler and Sen 2016's course at one test track, α(N) = 0.1214 + 0.1056·N^0.0152 over N years
since the lanes were laid: 12.1% when laid, 22.7% at a year and barely more after, and back to
the start when the street is resurfaced or rebuilt. Taking that set, that one site's course is
every street's, and the restart on a rebuild are gameplay defaults. The starter city's 119,808
m² of lanes reflect 0.121 when founded and 0.226 at half a year, hold at 0.229 to 0.231 from
year 5, and dip only in the years most are first resurfaced, to 0.196 in year 14 and 0.156 in
year 15, before 0.227 in year 16; on this course a resurfacing darkens a street for months.
Junctions have no width in the engine and are left out. The engine stops at albedo: no bound corpus carries
albedo to an air temperature, and the heat effect exports no magnitude.
The first policy lever is a cordon charge, run in a probe (`--example cordon-charge-probe`). A
charge on each vehicle driving into the office blocks is added to Model 26W's cost of every leg
that drives one, in the model's 1990 dollars and shared among its riders, and the commutes are
split again. With 0.900 of the starter city's workers commuting into those blocks, the vehicles
crossing inward fall 2.9% at a charge of 0.5 1990 dollars, 5.7% at 1, 11.3% at 2 and 21.7% at
4. The worker, the car's cost and the density are the commute health probe's. travel-demand's
pack gives the Stockholm charge's effect on cordon crossings as −21.0% in its 2006 trial and
−22.1% in 2013, and London's on entries to its zone as −18%; the probe prints them beside its
own, labelled as the corpus's, and fits nothing to them.
Mode choice also runs in play. Each hour's light vehicles, ITE's trip ends, become person trips
at NCHRP 758's baseline, are split by Model 26W, and the vehicles they would drive are routed;
heavy vehicles are not split. A trip's car time is its quickest route at the settled congested
flows plus its distance beyond the gate: the split runs inside the gravity model's feedback
settle on the busiest hour, each pass splitting the spread trips at the car times of the flows
averaged so far and assigning them, and every hour is then split at the busiest hour's settled
flows, the gameplay default `macro-mode-split-car-time`. Splitting again at the assignment's
own flows round after round leaves the busiest hour at 3,789 vehicles an hour, its largest
change 0.000, as the split in play is already settled at its own traffic; the streets run 4.3% slower than empty and most of a trip's time is beyond
the gates (`--example congested-split-probe`). The density is a gameplay default,
the commute probes' figure; the worker, the car's cost, the shared rides' times and the bike's
speed are Model 26W's estimation sample's, from travel-demand's pack. Over the day the game runs 42,773 of the 49,959 vehicles ITE's rates give, 0.856
(`--example play-split-probe`). `Game::set_cordon` puts the charge into play: over the office
blocks at 17:00 it cuts vehicles crossing inward from 223 an hour to 210 at 4 dollars, 5.9%.
That is less than in the commute probe, because a trip in play also drives its distance beyond
the gates, so the charge is a smaller part of what it costs.
From afddd516 the worker is Model 26W's estimation sample's: travel-demand's pack, re-pinned at
`b4522b05`, carries the sample's household income, 55.0 thousand 1990 dollars, vehicles a worker,
1.00, and drive-alone cost, 9.19 cents a mile and 6.2 a trip, and the game's 40,000 dollars and
16.09 cents a mile retire. Before then a probe split the day at both travellers
(`--example traveller-probe`, at c84b3330, since deleted): at the sample's the city walked 8.2%
fewer trips, a share of 0.0903 against 0.0984, and drove 1.54% more vehicles and 1.30% more
vehicle-km, income carrying nearly all of it, and that shift is now play's.
The split also walks and cycles some trips, and the game counts that time
(`--example active-travel-probe`). A charge of 4 dollars raises the day's walking from 2,445.7 to
2,493.3 person-hours and its cycling from 485.9 to 492.2. WHO HEAT is stated per person, so the
probe reads it on a worker whose every commute is the day's mean trip. That worker walks 17.92
min a week with no charge and 18.27 with it, and HEAT takes 0.01173 and then 0.01196 off the
risk: about a fiftieth more, against a twelfth off the traffic crossing in.
Inside the zone, on the 12 links along the office blocks, the same charge cuts the day's
vehicle-km by only 0.98%, from 4,205.7 to 4,164.7 (`--example zone-vkt-probe`). travel-demand's pack
gives London's zone vehicle-km −15%, 2003 against 2002, and the probe prints it beside its own; the engine's cordon charges trips into the
blocks, not driving in the zone, so traffic passing through pays nothing.
The game also counts the kilometres its vehicles drive, each trip's whole length, and apart
those of trips with an end on a block. Over 12 rounds of development the starter city's
dwellings grow from 1,560 to 1,572 on the same land and the larger city's from 7,680 to 7,796
(`--example density-vkt-probe`, its rounds and map arguments). Against the dwellings, the
kilometres a person trip fall on both, an arc elasticity of −0.11 and −0.37, the sign land-use-activity's pack gives for density on vehicle-miles. The blocks' trips'
kilometres a dwelling fall on both too, −0.08 on the starter city, though floor for work grows
beside the homes, and −0.65 on the larger. The pack, pinned at `d1f781c`, gives two elasticities
of a household's vehicle-miles against its surroundings' density and holds neither as
governing: −0.04, Ewing and Cervero's 2010 weighted average, and −0.22, Stevens's 2017
meta-regression controlling for self-selection and publication bias. The probe prints both
beside its own, labelled as the corpus's, and chooses neither. None of the engine's figures is
the pack's measure, and nothing is fitted to either
([.yidam/asks](.yidam/asks/land-use-activity/vmt-elasticities.md)).
Destination accessibility is checked across a map's blocks (`--example accessibility-vkt-probe`,
the larger city unless a map is given). On the larger city a block's trips drive farther on the
map the farther its mean drive to the floor for work, a slope of +0.15 in logs across its 48
blocks with dwellings, so blocks nearer work drive less, the pack's sign; the starter city's 7
are too few to weigh, −0.03. The pack gives −0.20 against job accessibility by auto, where
the 2010 weighted average and the 2017 meta-regression agree, and the probe prints it beside the
slope. The slope is against time to work, which falls as access rises, and compares blocks of
one city, not households holding other things equal, so nothing is fitted to it.
Design, the third of land-use-activity's Ds the engine can state, is measured and adjusts
nothing: intersections per area over the city and around each block, a junction of three or
more legs within Clifton's half-mile buffer of the block's centre, clipped to the city's extent
(`StarterCity::design_measures`, `--example design-measures-probe`). The pack exports one
parameter of Clifton's Model I, the standardized coefficient on intersection density, which the
corpus says ranks the measures and adjusts nothing; the model's own coefficients are not
exported, and the corpus holds the model to apply only to the 5 to 6 p.m. rate at Portland
convenience stores, restaurants and bars, none of the game's uses, so the trial the
free-geometries plan named was not built. Since the re-pin at f4f05c1 the pack exports design's
effects, and the probe prints them beside its own: vehicle-miles fall by sign, at −0.12 and
−0.14 as two estimates neither held as governing, and walking rises at 0.39 on a measure that
pools walk trip counts with the share of walking. What counts as an intersection the corpus holds
`[open]`, so three legs stays a labelled gameplay default. On the starter city the half mile
reaches every corner from every block, so each reads the city's 27.7 intersections a km²;
cutting the nine blocks one after another north–south takes it to 48.5, over which the
kilometres a person trip rise, an arc elasticity of +0.035, the walk share falls, −0.060, and
the walked trips fall, −0.102: the mode choice has no design term, and a cut moves a block's
trip ends and takes its strip. The corpus's figures are of a household's travel against its own
surroundings, so nothing is fitted
([.yidam/asks](.yidam/asks/land-use-activity/design-measures.md)).
The share of intersections that are four-way, the second of design's three measures, is read
the same way: a junction of four or more legs over those of three or more, for the city and
within each block's buffer, none where the buffer sees none. The corpus holds its elasticities
`[verified]` and the pack exports none of them, so three labelled gameplay defaults read them
around the pack with their spans, −0.12 and −0.06 of vehicle-miles and −0.06 of walking, the
opposite sign to intersection density's, and the binding refuses each the day the pack exports
a design effect naming the share. The starter city's sixteen crossings are a share of 1; the
free city's ten intersections, seven of them crossings, 0.7. A cut's two Ts lower the share and
a later cut joining at one raises it back, so the nine cuts take it to 0.7857 while density
rises, and against the share the engine's kilometres a person trip run −0.083, the corpus's
sign by that coincidence, and its walk share +0.148 against the corpus's −0.06; nothing is
fitted. Block size, the third measure, has no elasticity in the corpus, so the engine measures
it and sets it beside nothing: a block is a face of the plan between the middle lines of the
streets round it, and its size the mean area and perimeter over the faces, for the city and for
those whose centres lie in a block's buffer. The starter city's nine blocks are 1.44 ha and 480 m
round, and the nine cuts halve them to eighteen of 0.72 ha, against which the kilometres a
person trip run −0.029 and the walk share +0.052; the free city's four blocks average 4.42 ha
([.yidam/asks](.yidam/asks/land-use-activity/outstanding.md)).
Taking roadspace away and adding it are checked against travel-demand's signs the same way
(`--example road-supply-probe`). Closing a street across a screenline leaves the trips across
it as they were, 20,801 vehicles a day against 20,795, and the city drives 0.7% more, where the
pack says traffic across a screenline falls. Opening the ring adds 43% to the lane-km and 6.9%
to the vehicle-km, an elasticity of 0.19, the pack's sign, but only because trips take its
longer way round: the engine's trips are ITE's for its land and never answer its streets, so
it has neither suppressed nor induced traffic. The pack now gives magnitudes, −10.6% of the
treated road's prior traffic for roadspace taken away, the median of 62 results, and an
elasticity of 1.03 for US metropolitan interstates over ten years; the probe prints them beside
its own as the corpus's, and fits nothing to them.
The new building probe sets one round's new dwellings beside the prices of dwellings around them
(`--example new-building-probe`). urban-land-markets' pack says new buildings lower rents
within 250 m by about 6%, against listings 250 to 600 m away. In the engine the block that
builds falls 3.424% against the far blocks, but the other blocks within 250 m rise 0.058%: the
sign holds only on the block that builds, where its older dwellings stand beside the new.
A water main lies under every block of street, both its links, and breaks by Shamir and
Howard's exponential model from civic-infrastructure's pack: 0.02 times a kilometre a year when
laid, the rate growing by e^(a·age), each main drawing its own a uniformly from the pack's
observed range of 0.05 to 0.15 a year from a fixed seed, every main new when the city is
founded. Left alone, the starter city's 40 mains, 6.08 km, break 0.122 times a year at
founding and 40.8 a year by year 50 (`--example water-break-probe`): the exponential is run
past any span it was fitted on. The range is the pack's; the starting rate, the uniform draw
and the mains' age are gameplay defaults, since the pack exports no break rate at the reference
year. So the game renews them: a main is replaced when it would break once a kilometre a year,
and the new one wears again from new with the same a, so each lives 26 to 72 years. It is
priced at Fort Worth's 2023 replacement estimate, 350 dollars a foot at the 6–8 in band. Over
100 years the mains cost 14.65 million 2023 dollars, 146.5 thousand a year, nothing in the
first 20 years and most in the fourth decade, and break 133.8 times against some 250,000 if
never renewed (`--example water-renewal-probe`). The level, the cost line and the band are
gameplay defaults. The water budget is in 2023 dollars and the streets' in 2002 dollars, and
the game sums neither into the other, but for the one balance carried by CPI-U below. Breaks are an expectation the viewer
shows, not events in play, and their repair is not priced.
Both of the model's sets, and the fits by material the corpus holds and its pack leaves out, are
read beside the game's mains by `--example water-break-set-probe`. Kleiner, McDonald and Rajani
2003's N0 and a for Ottawa's cast iron of 1961–71, 0.073 breaks a kilometre a year and 0.046 a
year, and for its ductile iron of 1972–77, 0.064 and 0.037, and the 0.1 at age zero Kleiner and
Rajani 2004 assume for an illustration, are read around the pack as gameplay defaults with their
verbatim spans, each refused the day a set of the model carries it, and read by nothing in play.
Every held starting rate lies above the game's 0.02 and every held a below the range the game
draws from: a main laid at 0.02 reaches the replacement level in 145 years under Kleiner and
Rajani 2002's a of 0.027, in 85 under the cast iron's 0.046 and in 26 to 72 under the range. Laid
at the fits' own pairs the mains live 57 years as cast iron and 74 as ductile iron, the whole
network replaced within one twenty-year span, at 11.5 thousand 2023 dollars a kilometre a year
against the game's 24.1; laid at 0.1 under the range they live 15 to 42 years and cost 45.4.
Renewed at the game's level the network breaks 0.22 times a kilometre a year over 100 years,
35 per hundred miles a year in the engine's arithmetic; replaced at a quarter of the level it
breaks 14 per hundred miles for 41.1 thousand a kilometre a year, at an eighth 9 for 58.4. The
level itself, one a kilometre a year, is 161 per hundred miles a year. The range, the 0.02 and
the level stand as above.
The nine water main cost lines the pack exports are read beside the game's by `--example
main-cost-probe`, which prices the century's renewal, 85 replacements relaying 12.76 km, at each
in its own year's dollars and carries each a foot into 2023 by CPI-U and the NHCCI and into 2022
by ENR's CCI where the series prints both years, the engine's arithmetic and not the corpus's.
Lubbock's 2022 new-main charges, 45 to 128 dollars a foot, carry to 0.13 to 0.42 of the game's
350; Fort Worth's six bands run 350 to 900, one to 2.6 times it, and the inventory average its
scope quotes is 381 a foot; Philadelphia's 2018 distribution rate, 331 a foot at inference,
carries to 402 by CPI-U and 559 by the NHCCI; Walski's 1982 relays, 97 and 116 a foot, are
carried by nothing, as no held series prints 1982, and ENR's prints no 2023. Carried by CPI-U
the renewal lines a series can reach lie within 15 percent of one another and the game's at the
low end. Every node holds its cost component, renewal or capital; the engine's cost line carries
a field for it from `10ed2314`, which the pack fills on every line from `6024615`, and from
`fe7a9850` the renewal line is refused the day it carries any other; the replacement line the
game reads is renewal, so nothing is refused. The cost line and the
band stand as above.
The city's water utility bills each of its 1,560 dwellings as one account on a 5/8 by 3/4 inch
meter using 10.09 CCF a month, Fort Worth's billed residential average, at civic-infrastructure's
2025 rates: a 13.75 dollar service charge, then 2.28 a CCF for the first 6 and 3.19 for the
rest, each block's rate on its own slice. That is 40.48 dollars a month, 485.73 a year, and
757.7 thousand 2025 dollars a year for the city (`--example water-revenue-probe`). The rates are
the pack's; the meter, the use and one account a dwelling are gameplay defaults. The charges are
in 2025 dollars and the mains' renewal in 2023's, so the two are shown apart and never netted,
and the charges pay for the whole utility, with no node to say what share renewal may draw.
Floor for work is not billed, as the pack's volume rate is residential.
Two figures the rate lines carry as design points from `6024615` are read as comparators, at
verified, and set beside that bill (`--example water-bill-probe`): the billed winter volume, 6.00 CCF a month,
which Fort Worth reads as indoor use, and the utility's target of 30 percent of water revenue
taken through its fixed charges. The service charge is 34.0 percent of the game's bill, above
the target; at the indoor volume alone the bill is 27.43 a month, 329.16 a year, so of a year's
121.08 CCF some 40.5 percent is water used outside and 32.2 percent of the bill is charged for
it, the rising blocks pricing outdoor water above indoor. A year of three winter months at 6.00
CCF and nine at 11.45 bills exactly what the flat year does, both volumes lying in the second
block where the bill is linear, and only a month over 18 CCF raises it, by 7.50 for one at 20.
A block of 240 dwellings billed as 240 accounts pays 116.6 thousand a year; the same use pooled
on one master meter and run through the residential blocks pays 155.5 to 181.1 thousand, a
third to a half more, by the meter's size, nearly all of it the volume. Which dwellings are
master-metered, and on what class and meter, is open in the node, so the sizes are swept and the
game keeps one account a dwelling.
Read as one, the water system's seventeen gameplay defaults fall three ways: ten the game plays
by, four with no corpus figure behind them (a main's rate when laid, 0.02; the replacement level,
1.0; one account a dwelling; mains new at founding), five selections among what the pack exports
(the restated range for a and its uniform draw, Fort Worth's estimate at its 6–8 inch band, the
smallest meter) and the billed average every account uses; and seven read around the pack as
comparators at verified that nothing in play reads, two from the rate nodes and five from Shamir
and Howard's N(t0) and a nodes. On every comparator the city lands on the engine's own side: its
mains break sooner than any fit the corpus holds, living 26 to 72 years against 85 to 145, and
are replaced at fifteen times the target the corpus holds, priced at the lowest renewal band the
pack exports, and its bills carry a fixed share above the target. The three findings have three
causes, the playable century the mains' defaults were set for, the tier and shape the cost was
picked by, and billing the average, not one, and none is evidence that a rule is wrong. The two
water drafts whose questions had an engine half, the rate lines' design points and the cost
line's component, have it done and are ready to carry over; the break rates draft has none until
the corpus names where a new main's rate and a target would go. Nothing in play changed.
The city levies civic-infrastructure's fiscal 2025 property tax, 0.6725 dollars per 100, on each
dwelling's value from urban-land-markets' pack: Tarrant's 2025 roll's appraised value of Fort
Worth's apartments over the survey's count of flats in buildings of five or more, 160,016 dollars
a flat at 2025 prices. That is 1,076.11 a dwelling and 1,678.7 thousand 2025 dollars a year for
the city (`--example property-tax-probe`). The rate and the value are the packs'; taxing the
starter city's flats on it is a gameplay default (`property-tax-base`), chosen by a person in
place of the single-family parcel's 233,538 net taxable at 2024 prices, which it was before
`23b9022e`, and the corpus holds that the flats outside Tarrant lower the figure by an amount it
leaves open. That value is the founded city's average dwelling's, and each
dwelling's moves from it with its block's price of a dwelling's floor, as urban-land-markets says
Texas appraises at market value; so the founded city pays the same, and as the city's workers
grow from outside the levy rises faster than its dwellings, to 2,390.0 thousand after 40 rounds
against 1,872.4 with one value for every dwelling (`--example priced-tax-probe`). A rate is dollars over dollars, so the levy is in the value's
2025 dollars, the water charges' year, and the budget sums the two only as it sums any lines of one year. Floor for work is
taxed apart, at the same rate on the roll's appraised value a square foot of gross floor from
urban-land-markets' pack, land and building together: Tarrant's 2025 roll's low-rise office
line, 115.88 dollars, for a land use of the 700s, and its retail line, 117.20, for one of the
800s, 1,247.32 and 1,261.53 a square metre at 2025 prices, any other floor for work untaxed.
Which office class, and the roll over the metro's trade prices, are gameplay defaults
(`office-floor-value`, `retail-floor-value`). Each block's floor moves from the founded city's
average square metre with its block's price of floor for work, as a dwelling's does, so the
starter city's 40,000 m² of offices and 2,500 of shops pay 356.7 thousand 2025 dollars a year,
a line of its own in the values' year's dollars (`--example property-tax-probe`). The pack's
apartment line a square foot of gross floor, 144.32 dollars at 2025 prices, is read and applied
to nothing: at it today's base is 103.0 m² of gross floor a flat, and at 1,000 ft² the city's
flats would pay 1,514.1 thousand 2025 dollars against 1,678.7 (`--example apartment-tax-probe`);
the gross area of a Fort Worth flat is open in the corpus.
The game gathers these into a budget of six lines (`--example budget-probe`): over 100 years
it spends 261.5 thousand 2002 dollars a year on streets and 146.5 thousand 2023 dollars on
mains, and takes in 757.7 thousand 2025 dollars in water charges and 1,678.7 thousand 2025
dollars in property tax. It totals spending and takings only within a price year, so no year
holds both sides and the city's balance is not one number; the averages move with the span,
the streets' to 235.0 thousand and the mains' to 118.7 thousand over 60 years. The fifth line
is what a cordon charge takes, in Model 26W's 1990 dollars, 0 until a charge is set: 4 dollars on
the office blocks charges the 2,099 vehicles crossing in a day, on 250 days a year, London's charging days read
from a travel-demand node its pack leaves out, at `[inference]`, over Stockholm's some 225,
which rest on a question its node holds open, and takes 2,099.3 thousand 1990 dollars, alone in its price year
(`--example budget-probe -- 100 4`). The sixth is the tax on floor for work, 356.7 thousand 2025
dollars, which shares its year with the water charges and the property tax, so 2025 takes
2,793.2 thousand.
The game keeps a ledger of this money as it plays: an account for each price year, opened at
nothing, to which each line books a year's dollars over a game day, a gameplay default, and to
which a street built is charged at its build cost in 2021 dollars as its works start.
Demolishing gives nothing back, and no account is summed with another. A cross through a block
is charged 1,278.1 thousand and the ring 11,928.8 thousand; the ring lowers the street improvements
a year from 261.5 to 182.9 thousand 2002 dollars, as it takes wear off the grid, while a cross
through the mixed block lowers the property tax from 1,678.7 to 1,651.8 thousand 2025 dollars,
the dwellings its strip takes not made up by its price (`--example ledger-probe`).
The player can levy building homes, a share of construction cost the pro forma pays as it pays
the fees, so new floor for living breaks even higher: at 1.1406 times the mean with no levy and
1.3443 with a levy of 0.2. A dwelling is taken to cost Fort Worth's 2025 permit valuation for a
dwelling in buildings of five or more units, 166,349 2025 dollars, a gameplay default
(`levy-dwelling-cost`), and each round of development enters the levy on the dwellings it adds in
the ledger's 2025 account, the property tax's. Over five rounds a levy of up to 0.1 adds a
dwelling a round as no levy does, a levy of 0.1 taking 83.2 thousand, and a levy of 0.2 adds none;
yet the property tax a year after them is 1,750.4 thousand under every levy, as the regional
growth, not the dwellings, raises it (`--example levy-probe`). Floor for work is not levied, as no pack prices it.
civic-infrastructure answered the engine's question
([.yidam/asks](.yidam/asks/civic-infrastructure/price-index.md)) by holding
CPI-U for 1990–2025 and ENR's Construction Cost Index for 1990–2022, and at the engine's
request ([.yidam/asks](.yidam/asks/civic-infrastructure/price-index-export.md))
its pack, pinned at `198ab99`, exports both as printed. The game carries every account into
2025 dollars by CPI-U, the only series that prints all six years, a gameplay default, and gives
that one balance beside the six, with CPI-U's note that its 2025 rests on eleven months. It is
a second-best for costs, the game's reckoning and not the corpus's: civic-infrastructure holds
that CPI-U prices what urban households buy, not what a utility or a city buys, and names a
construction series for each cost, FHWA's own re-estimate for streets and ENR's index for mains.
Neither reaches the takings' 2025; at `9db9476` the pack adds FHWA's NHCCI, quarterly
from 2003 to mid-2025, which reaches neither 2002 nor a whole 2025. Carried, the founded city spends 620.4 thousand 2025
dollars a year and takes 2,793.2 thousand; the ring's 11,928.8 thousand 2021 dollars is 14,172.7
thousand, and with it built the carried balance is first not below zero after 7 budget years.
From 2021 to 2022 ENR's index carries the ring's charge 0.7% lower than CPI-U does, so over the
one year both print from the build's own year the two series nearly agree (`--example
carried-ledger-probe`).
The NHCCI prints quarters only, and civic-infrastructure's node leaves which quarter, or which
mean of quarters, stands for a year to the reader. The game takes that step as its own, a gameplay
default (`quarterly-index-year`): a year of a quarterly series is the mean of the quarters it
prints, and a year resting on fewer than four is a part of the year and says so. Nothing in play
reads it; the ledger still carries by CPI-U. Read so, the three series part widely over a street's
cost: from 2021 to 2022 ENR's index carries the ring's charge 0.7% below CPI-U and the NHCCI 17.0%
above, 15,069.1 thousand against 12,883.4; into 2025, which the NHCCI prints as two quarters, the
NHCCI carries it 30.2% above CPI-U, 18,449.9 thousand against the 14,172.7 the game owes. Over the
2023 main costs the two agree, and every taking is in 2025 dollars, which neither carries. The 2002
street lines no construction series reaches: ENR's ends at 2022, where it stands 22.3% above CPI-U
from 2002, and the NHCCI starts after (`--example price-index-probe`).
The city borrows what that carried balance falls short of nothing, paying 4% a budget year on
it, booked to the 2025 account, and a build is refused that would leave it owing more than six
budget years of its carried takings, five before `23b9022e`, raised by a person once taxing flats
on their own value left five years short of the ring; both are gameplay defaults, as no corpus holds a city's
borrowing rate or debt limit, and running costs are never refused. The founded city may owe up to
16,759.0 thousand, so the ring can be built at once, leaving it owing 14,172.7 with room for one
cross more; read with the ring's works run open, at 4% it owes nothing after 7.23 budget years
and pays 2,099.6 thousand in interest, against 6.30 years at no interest. Under a limit of one
budget year's takings it would have to save 5.24 budget years before the ring is allowed
(`--example borrowing-probe`).
The ledger splits what it pays on that debt into interest and principal at each budget-year close,
and the budget readout gives the latest closed year's debt service as a share of the property tax
levy and as a rate per $100 of the taxable base, beside Fort Worth's own rate split, which
civic-infrastructure's pack carries as design points of the rate line from `6024615`: $0.5250 of
its $0.6725 for general operating and $0.1475 for debt service, with the City Charter's $1.90 cap
on the whole, comparators the game plays nothing by. The
city levies the whole rate and repays with its whole surplus, so with the ring built and open its
debt service is 110.6% of the levy a year, 0.7440 per $100 against Fort Worth's 0.1475, and
spending and service together would take 0.92 per $100 under the cap; at Fort Worth's share of the
levy, 446.5 thousand a year, the ring would never be paid down at 4%, the interest on it alone
being more, and would take 31.7 budget years at no interest (`--example debt-service-probe`).
The same line carries the city's general obligation bonds' coupons, 2% to 5% and the 2025 series
at 5%, and a 20-year term at inference; nominal rates beside a ledger held in 2025 dollars, so
the ledger's 4% stays a gameplay default and the probe runs it at each coupon beside: the ring is
paid down in 6.72 budget years at 2% and 7.51 at 5% against 7.22 at 4%, and the level payment
clearing it in the bonds' 20 years would take 42.6% to 55.9% of the levy against Fort Worth's
21.9%. The debt the rate services and the most Texas law lets the city owe are held in the
corpus's node and not yet in the pack; the schema takes a stock of money in one year's dollars as
a design point's unit from `c435ac1d` (`USD2025`, `1000 USD2025`), and the probe reads
`go_outstanding` and `debt_limit` the day the line carries them.
The same pack's rate node holds the 7.25-cent pay-as-you-go portion of the rate that Fort Worth
dedicates to street maintenance and other capital needs, and its own ceiling of about $10,000 a
lane-mile a year if all of it went to streets; the pack carries the portion as a design point of
the rate line from `6024615`, at inference, and the ceiling stays a gameplay default, for the pack
carries the lane-miles and no ceiling in money; the budget readout sets the street
improvements line beside them: as founded the streets take 22.9% of the levy, 0.1538 per $100 of
the taxable base against the portion's 0.0725, and 22.5 thousand a lane-mile against the ceiling's
10.0; with the ring open, 16.1%, 0.1085 and 11.1 thousand over 29.5 lane-miles, the ring drawing
load off the grid's arterials, and the portion would raise 219.5 thousand a year on the city's
base against the 328.3 the streets then spend, with the ring's 14,172.7 of capital 64.6 years of
its take. Comparators, played by nothing (`--example street-revenue-probe`). That probe also reads
the budget with the ring's works started and not yet open, when each street they meet keeps one
through lane fewer each way and the ring is not laid; the borrowing and debt service figures above
read it in that state until `9c308378`, when their probes were made to run the works open before
reading (`Game::run_works`); the street line shows the two states as 376.7 thousand against 328.3,
and the borrowing and debt service figures moved by under half a percent.
A distribution transformer serves every block too, and its insulation ages by IEEE C57.91 from
civic-infrastructure's pack: Dong et al.'s aging constants, Ross, Vuylsteke and Mathieu's rated
rises, and the 30 °C reference ambient. Each is rated, as the city is founded, to carry a steady
0.85 of its rating for the weekday trip ends on its block of street, and afterwards carries
the trip ends there now on that rating, so development that adds trips to a block loads the
units on its kerbs; a street meeting a gate serves no block and carries nothing. A steady load
leaves every rise at its ultimate value and the oil time constant, which the pack gives only as a range of
181 to 332 minutes, never enters; each draws its own loss ratio uniformly from the pack's 2.67 to 3.57. The starter city's
24 transformers run their hottest spot at about 95 °C and age at about 0.2 times the normal
rate, consuming one normal life of 20.5 years in 96 to 104 years (`--example
transformer-aging-probe`). At full rating the same unit takes 20.5 years, and at 1.3 times it
takes under one, so the load sets the answer. The load, its share by trip ends and the draw are
gameplay defaults, since the pack exports no load. Aging is shown in the viewer; nothing fails in play.
Replace each unit new as it consumes one normal life, and the 24 serving trip ends lose 0.24
units a year at the default's even load, 1.17 at full rating and 10.1 at 1.2 times it. Holding
the mean at 0.85 but spreading the loads evenly by 0.3 either side loses 0.92, since a unit ages
faster than its load rises (`--example transformer-load-probe`). Twelve rounds of development
grow the mixed block's homes and, from round 5, the offices on it and beside it, and the 8 units on
their kerbs rise from 0.85 to as much as 0.88 of rating, so the city loses 0.25 units a year
instead of 0.24 (`--example transformer-development-probe`). civic-infrastructure's pack
says peak-load aging raises SAIDI, with no magnitude, but holds no outage duration and exports no
count of customers a unit serves, so the engine stops at units lost, and its draft open question
asks for both.
The game can also run each unit through a day instead of at a steady load: its load in each hour
its block's weekday trip ends in that hour, the busiest founding hour carrying the 0.85, stepped
a minute at a time with its own oil time constant drawn from the pack's 181 to 332 minutes and
the pack's 5-minute winding constant until the day is periodic, and aged by F_EQA, the day's
mean of F_AA. Steady stays the default (`transformer-load-cycle`): the city's trips by hour are
the one daily shape the engine has, and that a block's electrical load follows its trip ends is
the engine's stand-in, not a claim from any source. So run, the 24 units' hottest minute falls
to 79 to 87 °C, the city loses 0.0099 units a year instead of 0.2389, and the day ages a unit as
a steady 0.52 of rating would (`--example transformer-cycle-probe`). DOE's first-year peak
triangle, 50 to 130 percent of rating with its apex at 75, its annual per-unit loads of 0.27 to
0.32 and Dominion's measured peak mode of 0.46 are read around the pack from
civic-infrastructure's peak-load node as labelled gameplay defaults with their verbatim spans,
refused the day the pack carries them: each unit's founding peak may be drawn from the triangle
instead of DOE's median (`transformer-peak-load-draw`, off by default), which spreads the peaks
over 0.62 to 1.13 and the steady city's loss to 0.6369 units a year; the other two are
comparators, and the city's day runs a mean of 0.44 of its peak, so at 0.85 its units' mean
load is 0.34 to 0.38 of rating, above DOE's 0.27 to 0.32.
Three more of the node's figures are read around the pack as comparators read by nothing in
play: Dominion's modes by bank type (0.51 residential, 0.53 mixed, 0.41 commercial), Kissimmee's
design standard of 2 to 3 homes on a 25 kVA unit, and Central Hudson's sizing of new units at 80%
of nameplate. Classed by what their two links' blocks hold, the 24 units are 14 serving homes, 2
work floor and 8 both; at Central Hudson's 0.80 the city loses 0.1426 units a year, and at
Dominion's mode for each kind 0.0094, against 0.2389 at the game's 0.85. The game's 1,560 homes
sit on 22 units, 30 to 120 a unit, where KUA's standard would set 520 to 780, so its one unit to
a block of street counts some 24 to 35 times too few units to lose, though no unit's own aging
moves. Through twelve rounds of development the trip-end share loads each unit serving one kind
within 0.1% of its founding load scaled by its homes or floor, so the share decides little;
for the 8 mixed units trips are the only common measure, and no corpus holds a demand per
dwelling or per square metre (`--example transformer-share-probe`).
The game can also time the city's signals by Webster's optimum cycle from traffic-design's
pack, C = (1.5 L + 5 s)/(1 − Y), though nothing in play does: the level's 90 s plan still
times every junction. Fed the hour whose critical flow ratios sum highest, 08:00 at Y 0.356,
with each phase's busiest approach anywhere in the city, the engine's own lost time of 4.61 s a
phase and its meso curve's saturation flow, the rule gives a 50.7 s cycle with 7.6 s arrows
and through greens of 5.1 and 6.5 s, against the level's 8 and 25 (`--example
webster-timing-probe`). Routed under it at 08:00, the mean trip takes 102.6 s against 116.9 and
the busiest signalled movement runs at 0.27 of capacity against 0.30, but an 18 m crossing no
longer fits its green, so a level with walkers refuses it. The split and the design flows are
gameplay defaults. traffic-design's pack now exports the rule's inputs as site inputs, the FHWA
manual's lost time of 4 s a phase and start-up lost time of 2 s, and HCM 2000's base saturation
flow, 1900 a lane an hour against the meso curve's 1928; the probe prints them beside the
engine's, labelled as the corpus's, and the plan keeps the engine's so that it loses what macro
and meso lose. Nothing is fitted to them.
Walkers cross only at the junctions, but the game can reckon what crossing between them would
cost. Each block is given a crossing across the street's 18 m, its critical gap the HCM's
tc = L/Sp + ts with traffic-design's 3 s start-up and the 1.0 m/s of its slower TCQSM set,
21.0 s, and a walker arriving at random waits Adams' delay for that gap in the block's routed
two-way flow (`--example midblock-crossing-probe`). From 21:00 to 06:00 every block is quicker
than the 38.3 s a walker waits for WALK at a signal; at the peaks four at most are, and at 17:00 the
waits run from 72 to 293 s, or 44 to 153 s at the other set's 1.2 m/s. A refuge halving the
crossing brings them to 11 to 22 s. The wait's form and the choice of set are gameplay defaults,
the pack exporting no delay though the corpus reads the TCQSM's as Adams', and the corpus holds
the HCM's critical gap conservative against the gaps walkers accept.
The game's walkers move by the social force model, and the game can set them beside walkers
that steer by traffic-design's time-to-collision power law, E = k τ⁻² e^(−τ/τ0), which repels
two walkers by how soon they would touch rather than how near they are (`--example
ttc-encounter-probe`). Two walkers meeting head on a little off line turn aside 4.0 to 4.3 m
apart under the law, against 2.4 to 2.7 m under the social force, but step aside 6 cm rather
than 21 to 53 cm, and on the pack's 0.1 m discs brush past 0.23 m apart. Two social force
walkers crossing at right angles, 0.5 m out of step, circle each other and never arrive, where
the law's walkers pass. Neither resolves an exactly symmetric meeting without noise. The law's
k, which the pack omits, the driving relaxation time and a cap on the push are gameplay
defaults; nothing in play walks under the law.
The game can also estimate how many of a mixed-use development's peak trips stay on site, by
land-use-activity's NCHRP 684 internal capture estimator: each pair of uses carries the fewer of
the trips one sends and the other takes in, scaled in the PM by the walk between them
(`--example internal-capture-probe`). Nothing in the starter city qualifies: each site is one
land use, and the middle block's offices and shopping centre are two of the three uses the
method asks for. On a hypothetical development of 200,000 sq ft of office, a 200,000 sq ft shopping
centre and 600 flats, 23.3% of the PM peak hour's trip ends stay on site with no walk between
uses, 15.7% with every pair 500 m apart. Each use's share entering is the pack's, retail's 48%
at `[inference]`; the picks of ITE rates and three readings of the method are gameplay defaults.
Swept as a probe, retail's share entering moves the result from 16% to 25%. Nothing in play
captures trips.
The game reads urban-land-markets too, for Ciccone and Hall's density production function, by
which output per worker rises with how densely employment is packed (`--example density-probe`).
The starter city's blocks hold offices, but nothing in the game counts their workers, so the
probe sets the relation on hypothetical zones: under γ, output per worker rises 2.5% each time density doubles, and reading one cluster
in zones fine enough to see it, rather than in one zone a hundred times its size, gives the same
18% as a hundredfold rise in density, with nothing in the city changed. Summing by γ rather than
θ is a gameplay default. Nothing in play counts employment to sum the relation over.
It also runs Ahlfeldt, Redding, Sturm and Wolf's quantitative city, where workers choose a
block to live in and one to work in and wages, floor prices and land prices follow, with
productivity and amenity raised by the workers and residents nearby (`--example arsw-probe`),
and sets it on the starter city's nine blocks for the viewer to show.
The pack carries it with three sets of Berlin's estimates, from the city's division, its
reunification and both pooled, each with the paper's three shares; the engine runs the pooled
set at each estimate's mean, a pick that is a gameplay default. The blocks are apart by the
walk and the drive between them weighted by the mode shares, which send every trip by car, so by
the busiest hour's drive, kerb to kerb, a gameplay default, and a commute within a block takes
Berlin's median 0.916 minutes, the pack's own-block time; and the walk alone is offered for a trial.
A block's own workers and residents are left out of its productivity and amenity sums, the
specification urban-land-markets' node says was estimated, a gameplay default
(`arsw-own-block-spillover`), and `in`, counting them at the own-block time, is offered for a
trial; a city whose only blocks to work in have no workers around them is refused. On the
starter city, against each price's mean over the blocks, the middle block's land earns 2.03
times the mean land rent, the block of offices and flats north of it 1.68 and the six flats
blocks 0.66 to 0.70, and the flats beside the offices take the highest floor price, 1.28. On a
hypothetical row of nine blocks with offices in the middle, which counts each block's own
density in its spillovers, as its one block of offices has no workers around it otherwise,
residents and floor prices fall 4.9% a block with no residential spillovers and land
as the fourth power of that; with them, the row's end block falls further. The viewer shows the
prices and nothing in play acts on them.
At those prices it runs the residual land value pro forma, what a unit of new floor would leave
for a block's land after its building cost, fees, the developer's profit and finance
(`--example pro-forma-probe`). The pack exports the profit and fees as the GLA toolkit's points,
20% and 12%, beside guidance's bands, 15–20% and 8–20%, and the engine takes the GLA's pair, a
gameplay default. New floor's value over cost, 1.34, is the pack's, from NAHB's 2024 price
breakdown at inference. The finance rate, the build period and the share of the period at which
costs fall come as bands, 7.01–8.09% a year, 7.5–21.7 months and 0.38–0.40, and the engine picks
8.09%, 21.7 months and 0.40, the ends nearest a large apartment building, gameplay defaults. New
floor then pays only above 1.14 times the mean price, so only the homes beside the northern
offices would be built on. Each term moves that: a value over cost of 1.3 puts break-even at
1.18 and 1.5 at 1.02, a rate of 0 to 10% a year at 1.04 to 1.16, and a build period of 1 to 4
years at 1.10 to 1.27. Development acts on them (`--example development-probe`): a round is a
year, a gameplay default, and each use on a block where new floor of its kind pays grows by its
price over break-even raised to a tenth of the pack's floor supply elasticity, 0.42 over the
decade 2000 to 2010, rounded up; the round prices the blocks again and puts the grown city's
trips into play. A block at break-even adds nothing, so a round at first adds one dwelling to
the mixed block's 120, and floor for work comes to pay as the workers grow (below). Over 100 rounds
every block grows, the city reaching 2,860 dwellings and 72,641 m² of commercial floor, and it
is still growing; so it is at every value over cost from 1.2 to 1.5.
The pack also exports, at inference, the stages either side of the build period: approval, from
application to decision, 3.7 to 8.4 months across communities, and the months after completion by
which half and nine-tenths of new apartments let, 3 and 12. Play prices neither, and the engine
can (`--example approval-lease-up-probe`). With the land bought at application, approval delays
the building and the sale alike, so it takes 2.5% off each residual at 3.7 months and 5.5% at 8.4,
and leaves break-even at 1.14 and development as it was. Lease-up delays the sale alone, priced
on floor for living only and with no rent counted during letting: break-even for living rises to
1.16 at 3 months and 1.24 at 12, the homes beside the northern offices still pay, 9.4% and 2.6%
of their building cost against 11.7%, and over 100 rounds the city reaches 2,805 and 2,655
dwellings against 2,860, commercial floor as it was.
A level may set a permit, the most dwellings and floor for work development may leave on a
block, level content standing in for land-use regulation, which no corpus gives limits for; the
starter city sets none. Under a permit of the most any block holds, 240 dwellings and 22,500 m²,
development at 1.5 stops after 87 rounds and at 1.4 after 95, every block at its permit.
A permit that binds keeps a block's price up (`--example regulation-price-probe`). After 100
rounds development leaves the mixed block at 1.0527 times the other blocks' price of a dwelling's
floor; under permits of 160, 140 and 120 dwellings it stays at 1.1916, 1.2527 and 1.3263. That
is the sign urban-land-markets' pack gives for land-use regulation on sale prices.
Development holds the city's workers, while the quantitative city's own closure lets them move
freely to and from the wider economy at a reservation utility. The engine can open it, founded
on the city as it stands, and then prices rise across the city as it draws workers
(`--example open-city-probe`). Open, the city draws 1.04 times its founding workers over 40
rounds, the mixed block alone growing, its price falling in its floor to the −0.322 against a
building cost that does not rise at all. The model's own floor cost, rising to the 0.333, would
only just keep pace. So the game keeps the city holding its workers; under a permit of the most
any block holds the open city stops after 89 rounds, the mixed block's homes grown from 120 to 167.
What carries development on instead comes from outside (`--example regional-growth-probe`). Each
round first grows the city's workers by Dallas–Fort Worth's payroll jobs, 0.97% a year, the
middle of the pack's 0.84–1.1% band, a gameplay default (`regional-growth`), and prices every
block against the city's means as founded, raised as the workers to the λ + α. The city holds its
workers within a round, so new floor that lowers a block's price below break-even still stops it
there. Floor for work first pays at round 5, a block of homes beyond the mixed one at 18, and
every block of homes by 27; over 40 rounds the city reaches 1.47 times its founding workers and
1,740 dwellings against 1,560. With no growth, development stops after 33 rounds; at 0.5 to 1.9%
a round it builds in every one of 40. The growth, not the pro forma, keeps the city building,
and a round is a year whose growth the game's clock and ledger do not yet follow.
The same commutes between blocks give WHO HEAT's benefits of walking and cycling to work
(`--example commute-health-probe`), each worker making 5.7 one-way commutes a week, read from
travel-demand's node for the DfT National Travel Survey's commuting trips a worker, at `[verified]`. In play nobody walks or cycles to work, as NCHRP 758's baseline
gives walking and biking none, so HEAT finds nothing; split by Model 26W on the commute probe's
values, a block's workers would walk 6 to 19 min a week, taking 0.6–0.9% off every worker's
mortality risk, and every worker would cycle under a minute a week, taking under 0.1% off. The
two are printed apart, as the pack gives no rule for adding them.
Run one signalized approach with
  `cargo run --release -p conformance --example arterial`. `--example discharge-causes` varies
  the discharge run one input at a time and releases traffic-design's fifteen-car queue, signals the exit just past the junction so traffic queues beyond the line, and times starts from a standstill as traffic-design times them on the street; `--example two-lane` runs a two-lane approach with
  and without lane changes, and at p 0 and 1 as probes. `--example onramp` sweeps the on-ramp
  run behind traffic-design's MOBIL fixtures at a given p, with the run's values read from the
  pack's `mobil-onramp-p0` scenario as the harness reads them; `--keep-right` runs
  it under the asymmetric rules, `--merge-when-safe` with ramp vehicles merging whenever it is
  safe, `--random-arrivals` with Poisson arrivals, and `--no-gap-floor`, `--delta=` and `--s1=`
  with the IDM's floor, δ or s1 replaced, and `--euler` and `--dt=` with the update or its
  step replaced, each as a probe; `--changes` prints who
  changed lane under each inflow, and how soon each changed back, as a diagnostic.
  `--example onramp-reference` builds the same run again with nothing from sim-core, to tell
  the engine's micro simulation from the run as the harness reads it; at p 0 and 1 its peaks
  match the engine's within the spread of four seeds. `--sequential` has changes decided front
  to back, `--wait=` bars a vehicle from changing again soon after its last, and
  `--detector` and `--detector-harmonic` read each cell's density at a virtual detector, as
  probes; none brings either peak near its band.
  `social_force` moves walkers for the micro tier by Helbing and Molnár's social force model,
  on traffic-design's 1995 simulation set: elliptical repulsion between walkers, repulsion
  from walls, and no fluctuations. Every value comes from the pack, V⁰ 2.1 m²/s², U⁰ 10 m²/s²,
  the 200° angle of sight and the ellipse's 2 s step among them; leaving out fluctuations and
  holding walls are the engine's. The walls' push is not weighted by the angle of sight, as
  traffic-design's node now reads the paper. The push grows without bound near the ellipse's
  axis, and at 2 s dense crowds press walkers into the walls: a 5,000-walker corridor at 3 a
  square metre stops 1.2 million steps at a wall, where at 0.25 s it stopped none. Walls hold
  whatever the step, by an engine rule, and no walker ends outside. `walkway` routes walkers
  over a graph of sidewalks and signalled crossings: each comes in at an end, walks a shortest
  way to another, waits at a kerb while its crossing is closed, joining the walkers already
  waiting there, and steps off only while it is open. A walker pushed further than its reach
  off its way goes back to it before going on. The routing is the engine's; no corpus holds
  how walkers choose a way.
  `mode_choice` runs a nested logit over any tree of nests, each nest's θ on the root's scale,
  and on it a work-trip choice among drive alone, two shared rides, transit, bike and walk of
  Koppelman and Bhat's Model 26W, on travel-demand's set. The pick between the pack's two
  mode-choice models is a gameplay default. Bike's income term is the pack's −0.0097, its
  node holding the printed −0.0970 a misprint. The game splits its trips with it in play
  (described with the cordon charge above). `--example mode-probe`
  prints its shares over a probe's commutes. Table 9-3 prints the work-zone density term per
  employee a square mile. travel-demand holds that it is not the variable's scale, whose median is 24 and maximum 1,068 in the estimation data, and
  leaves what the scale is open, so its pack omits the five terms, and the game reads their
  nodes' values from a gameplay default. The probes sweep the density over the data's range, handing each
  value to the binding as if in the printed unit. At the median, drive alone's share on a 1 km
  commute moves from 0.608 to 0.595. At the maximum it falls to 0.111, and on every commute
  to between a ninth and a quarter of what it is at none. The model's travel time counts
  out-of-vehicle time, with out-of-vehicle time by distance added on top, as the engine reads
  it.
  `trips` turns vehicle trips into person trips by NCHRP 758's Eq. 1 at a baseline's
  occupancy and shares, and `mode_choice` counts the vehicles a split's riders drive, a shared
  ride of two as half a vehicle each. land-use-activity's baseline is no transit and no walking
  or biking at 1.02 to 1.05 persons a vehicle, and names no value in that range, so the game
  reads 1.035 from a gameplay default; for a shared ride of three or more a
  gameplay default picks 3.5, the cost occupancy of Model 26W's estimation sample in
  travel-demand's pack. `assign` gives each trip its cheapest route over the
  assignment's arcs. The game runs these in play, and `--example commute-probe` turns the
  busiest hour's ITE trips, routed to equilibrium, into person trips, splits them by Model 26W
  over their routes and counts the vehicles they would drive. Each trip runs between two of
  the city's ends, adding the level's distances behind its gates at meso's free speed, 72 km/h,
  on an empty road: 0.2 to 6.8 km, 3.4 km on average. At no employment density the split
  drives 0.85 of ITE's vehicles, and the trips between homes and the industrial park or the
  offices 0.87; at the estimation data's median density 0.84 and 0.86, and at its maximum 0.42
  and 0.47. Gate to gate, on routes of 240 to 1120 m, it drives 0.60, 0.58 and 0.13, 0.33 of its
  persons walking at no density.
- `crates/plan` is the city's plan as geometry: streets laid between points on a plane,
  resolved to the junctions where they meet, the links between them, each street as the links
  it was cut into, and the faces the streets enclose. It knows no lane, signal or block. The
  game compiles its grid, and the streets built on the lattice or by points, into a layout and
  lays the lane graph on what the plan reports; a founded street keeps its link ids when a later street cuts
  it. A test records how each grid map lays out, so the layer can be held to it.
- `crates/binding` turns pack values and gameplay defaults into the SI parameters sim-core
  runs on. It is the only crate that knows both sides.
- `crates/game` is the headless game loop. A clock turns real frame time into whole 0.05 s
  micro steps, scaled by game speed and capped per frame. The loop runs the lens, with micro
  on the links whose ends are both in the camera's view and meso everywhere, on the game's
  micro and meso defaults. Above game speed 20, the speed the frame budget is sized for, the
  lens empties and the whole city runs on meso. Every 5 game-minutes the macro tier assigns
  the city's trips and sets meso's turning shares from the result, which the lens draws its
  routes from too. Each assignment runs on a thread of its own, off the frame, and its routes
  take effect 5 game-minutes after it starts; a frame that reaches that time first waits for
  it, so the game runs the same on any machine. An assignment of the hour's trips starts from
  the routes in effect, so while nothing it reads has changed it stops at once. Vehicles enter at gates, where every street meets the city's edge. Behind
  each gate lie sites, a land use, a size in dwellings or floor area, and a distance from the
  gate, which are level content: the houses 1.5 km out, the flats 1 km, the industrial park
  3 km, one site beyond each end of each of the four streets each way. No corpus holds a trip
  length, and the loop does not read the distance. The nine blocks between the four junctions a
  side hold uses too, also level content: offices and a shopping centre on the middle block,
  more offices on the blocks east and north of it with flats beside the northern ones, and flats
  on the six others. A block's trips start and end at its kerbs, each its length's share of the
  block's kerbs, the gameplay default `kerb-split`, frontage, since no corpus says where a use's
  vehicles meet the street: on the founded city every kerb is a block long and takes a quarter;
  with home block (1, 1) cut north–south its halves send a third of their trips to each long
  kerb and a sixth to each short one. The engine ran on an equal share a kerb from its founding
  until `--example kerb-split-probe` measured what frontage moves — on the cut city 305 vehicles
  a day between links and the day's vehicle-km up 12 of 155,336; on the free city 648, vehicle-km
  up 110 of 113,203 and the walk share from 0.0827 to 0.0822 — and frontage was confirmed; equal
  stays the other value, laid for comparison. Vehicles bound
  for a block leave the network at the end of a kerb's lane; meso takes them off as they enter
  it, by the assignment's share. The gates and the blocks are the city's ends. A
  gate sends in half its sites' weekday trip ends at land-use-activity's ITE daily rates, and a
  block half its uses': LU 210, 215, 220 and 221 per dwelling, LU 130 and 710 per floor area
  and LU 820 per leasable area, the picks a gameplay default, since the pack exports nine
  jurisdictions' sets and names none. Half, because every trip runs from one end to another
  and makes an end at each. The blocks add about 7% to the sites' daily trip ends. Each end's
  trips go to every other end by NCHRP 365's gamma gravity model, from travel-demand's pack:
  what goes to the gates in proportion to what each gate sends, as a gate stands for many
  sites beyond it, and what goes to the blocks spread over them in proportion to what each
  sends times the friction factor t^b e^(ct) of the drive between them. Each block's trips are
  drawn by home-based work's curve, b −0.020 and c −0.123 a minute, and the model is singly
  constrained, each end sending what it sends and drawing what it is given: both gameplay
  defaults, since the pack gives each trip purpose its own curve, and the form the engine's
  own. travel-demand's node now says NCHRP 365 balances the table to each zone's attractions
  too, by the Fratar method, so the distribution it describes is doubly constrained; the engine
  can run that form (`sim_core::trips::balance`) and play declines it, a gameplay default of the
  declined kind. On the starter city and
  after a hundred rounds of development, singly constrained, each block draws 0.3% to 4.1% more
  than it sends and the gates from 1.1% less to 0.2% more; balanced, each draws what it sends within
  3.4e-5, one Fratar pass, and the feedback still settles in two, the mean drive between blocks
  falls 0.09%, the trips to the gates rise 0.5% and the busiest hour's vehicle-hours and
  vehicle-kilometres move less than 0.1% (`--example doubly-constrained-probe`). The drive is fed back, as the corpus has it: the busiest hour's trips are spread on
  the drive on empty streets, assigned, and spread again on the drive averaged over the passes
  so far until a pass would move less than 0.1% of the trips between the blocks, a gameplay
  default, the drive it would move them from kept; on the starter city that takes two passes
  (`--example settling-probe`). Each settle after starts from the drive the city last settled
  on, so one with nothing changed keeps it in a pass, and a saved map holds it and the
  flows it settled to, and a loaded map's first settle starts from them, so one saved late in a
  development run loads in about 5 s, not 25; a map saved without them settles again, split. The
  blocks are about half a minute to a minute and a half apart, so the curve draws a block's
  trips only a little nearer: in the busiest hour their mean drive falls from 36.9 s to 36.7 s.
  Which way vehicles turn is the assignment's, not the level's. The city's
  demand follows the time of day: each game hour every site and block use sends that hour's
  share of its day's trips by its own land use, each gate's stream runs at what its sites send
  and each kerb's at its share of what its block's uses send, a quarter on a whole block, and macro
  assigns that hour's trips from the start of the hour before, to take effect as it turns. The
  housing uses take land-use-activity's
  ITE weekday vehicle shares by clock hour, as do the offices and shopping centre, and the
  industrial park, which ITE has no sheet for, NTS's all-purposes shares; both picks are
  gameplay defaults. The city is busiest at 17:00. `--example peak-probe` sets the trips this
  gives a site in ITE's peak windows beside ITE's own peak-hour rates: the housing uses get 0.88
  to 1.26 times them, where NTS's shares, which every site took before, gave 0.80 to 2.17; the
  offices 0.63 and 0.78 and the shopping centre 1.01 and 0.93, AM then PM, where NTS's gave the
  shopping centre 5.68 times ITE's AM rate; and the industrial park keeps 1.28 times ITE's AM
  rate and 0.79 times its PM one. The city is
  [`starter-city.toml`](starter-city.toml), a grid of signalized two-way streets with an
  amber long enough to leave no dilemma zone. Its values are level content, not model values.
  Vehicles go straight on or turn. A left turn goes on its own arrow, then on its street's
  through green it gives way to oncoming traffic: by traffic-design's Fambro 1977 set for a
  turn from a left-turn lane, a driver takes a gap of at least the 4.5 s critical gap, and
  drivers through the same gap follow at the 2.5 s turn headway. Fambro's model is a capacity
  formula, so reading its two headways as each micro driver's rule is the engine's. On meso a
  permissive left turn's movement serves Drew's capacity for those headways at the oncoming
  flow, and the assignment prices its arc the same way at the flow it assigns, solving again
  until those capacities settle, and adds the wait meso charges a vehicle crossing on it, if
  meso charges one. Each round is priced at the running mean of the rounds' flows, which stops
  routes nearly tied flipping one way and back each round. Right turns go only on green.
  Turns are taken at speed, since junctions have no length and nothing sets a turning
  speed. Walkers walk a sidewalk along each side of every street and cross at the signalled
  junctions, one crossing square to each leg, 18 m kerb to kerb over a street's five lanes, set
  back along the leg to where its kerbs have drawn clear of the next leg's; the lane and
  sidewalk widths are level content. A crossing lets walkers step off only in the first 7 s of the
  through green it runs beside, and its clearance is timed at 1.0668 m/s, so the game refuses a
  level whose green, amber and all-red leave a crossing less than its walk and clearance. The walk
  is the MUTCD floor traffic-design's pack exports, picked over its low-volume 4 s by a gameplay
  default; the clearance speed is the MUTCD's 3.5 ft/s, which the pack's MUTCD set carries from
  traffic-design `7df02bda` and the binding reads, from afddd516, in place of the gameplay
  default's 1.07 m/s. 60 walkers an hour come in at each end of a sidewalk at the city's
  edge and walk a shortest way to another end drawn at random, keeping only to WALK; no corpus
  holds any of that, so it is gameplay values. They run on the social force kernel at micro's
  step while the lens is on, from a seed of their own, and leave above speed 20. A micro
  vehicle at the end of its lane holds there, if it can still stop, while anyone on a crossing
  it would drive over, over its own link's end or the next link's start, is on the half beside
  that link's lanes or heading for it, and the lens sends meso the same crossings, which holds
  every movement over one in use while it is, so a vehicle is held off the lens as on it
  (gameplay default `meso-walker-holds`; `none`, meso seeing no walkers, is offered for a
  trial). No walker sees a vehicle. The tiers' times below are compared without walkers. With
  them, micro's vehicles take 121.6 s a vehicle over ten minutes on eleven seeds, against 95.8
  without, and meso's 111.9 against 107.9; those entering in minutes 40 to 60 take about 239 s on
  micro and 162 on meso, against 130 when meso saw no walkers. With letting in the game's
  default, micro's take 121.6 s and 113.3, and on the game's seed those entering in minutes 40
  to 60 take about 235 s (`--example link-probe`), a little less than without it
  (`--example late-hour-probe`). Micro's queue head moves off
  again from a stand each time walkers clear, which meso does not charge; charging meso's head
  lag from then, a sim-core trial off in the game, brings meso to about 168 s, still far short of micro
  between signals and hardly changed on the links from a gate (`--example turn-release-probe`).
  Where walkers clear, its test of a queue mostly fires where micro's head stands, so that is
  not what misplaces it (`--example lag-restart-probe`); nor is what a restart costs, since meso
  without the lag already lets through about what micro does a lane (`--example
  restart-cost-probe`). Micro's right-turn queues from a gate stand about half longer
  than meso's when walkers clear (`--example no-turner-probe`). The tiers send on about as many
  right-turners, micro's queues discharge at least as fast, and walkers hold them about as long;
  the gap lies mostly at red (`--example turner-time-probe`, `meso-turner-time-probe`,
  `saturation-probe`). Most right-turn queues clear in a green on both tiers, but micro carries
  about 0.2 more right-turners on each link from a gate through the cycle, most still moving as
  the green ends (`--example residual-queue-probe`), 20 m or more back from the line rather than
  standing at it (`--example green-end-probe`), mostly in a line of right-turners still drawing
  up in their one lane (`--example behind-probe`). From a gate both tiers send as many
  right-turners a green, spread over it alike, so micro holds more at the same rate of leaving
  (`--example discharge-profile-probe`). Micro's spend most of their extra time standing 20 to
  100 m from the line, where meso's pass near their free speed (`--example approach-probe`);
  meso holds about as many near the line, not more (`--example storage-probe`). Through traffic
  in the kerb lane costs them under a second each once their way is open
  (`--example kerb-lane-probe`), and both tiers take them in at the same steady rate through the
  cycle (`--example arrival-probe`); micro's miss a green more often, and two or more
  more often too (`--example greens-waited-probe`), most still coming as the green
  ends, half of them on a few greens that end with many (`--example left-behind-probe`),
  mostly on two links, one after another, where walkers hold the turn long
  (`--example heavy-green-probe`). Micro's longest run there begins on a green its right-turners
  did not use, even once walkers cleared (`--example green-run-probe`): walkers two links
  on fill the kerb lanes back to the one they turn into (`--example link-snapshot-probe`).
  Through vehicles stand in those lanes because they turn right one junction on, and only the
  kerb lane leads there (`--example kerb-lane-change-probe`). Summed, micro's surplus over meso
  on a link is mostly turners, right on both kinds of link, then left between signals
  (`--example surplus-split-probe`). Its left-turners are more because each stays longer, standing
  at a red three-quarters as long as straight-on vehicles despite a longer green (`--example left-surplus-probe`).
  They reach the queue no worse in the cycle than chance, but those queued late in a green behind a
  head held by walkers or giving way miss it and wait out the red (`--example queue-arrival-probe`).
  Walkers at a green's end cost meso as much; what splits the tiers is a head giving way, which
  meso passes at a reduced rate and micro not at all until a gap (`--example green-end-hold-probe`).
  More than half of a losing wait is walkers on the crossing into the street it turns into, and
  when the amber opens a gap it stops at its own line instead (`--example give-way-wait-probe`).
  Meso sends nearly three times as many left-turners in the amber, 371 an hour against 139, while the
  straight and right movements use it alike (`--example amber-pass-probe`).
  In the green, meso's extra left-turners go once the walkers clear, where micro's oncoming
  straight-on traffic fills more of the time (`--example left-clear-probe`).
  That traffic shares a lane with right-turners and waits behind one held for walkers, 2.44 s
  each between signals, where meso's straight-on queue is its own (`--example straight-hold-probe`).
  Micro still sends more straight on, but 92 of those are missed turns and meso loses none
  at its lines (`--example turn-account-probe`).
  Over route seeds micro's links between signals take on 404 fewer vehicles than meso's, mostly
  on hops between signals (`--example interior-entry-probe`).
  Missed turns cost it at most 3 of those hops, on one seed of six; on the others they add hops
  (`--example miss-route-probe`).
  The lens's route draws give meso's turning shares (`--example share-draw-probe`), and meso
  sends in them (`--example meso-share-probe`): most of the shortfall is micro's vehicles still on
  its links at the end, which would have gone on and on again.
  Micro keeps a vehicle on a link between signals 55 s to meso's 37 all hour, and its
  right-turners about 81 s (`--example link-time-probe`).
  Meso's right-turners take 50 s, and micro's extra time is far more in its right-turners than in
  its left (`--example turn-time-probe`).
  Meso's left-turners are quick because their line is green for 0.43 of the hour to 0.28 for
  straight on, while micro's queue near three-quarters as long as its straight-on vehicles (`--example queue-time-probe`).
  Micro's left-turners queue mostly at red, near twice what an even arrival would wait there, as
  though their queues do not clear in their green (`--example queue-place-probe`).
  A fifth of micro's left-turners between signals wait through a red, against a fifteenth
  going straight on, and micro leaves over four times meso's left-turners at each red
  (`--example reds-waited-probe`).
  Micro sends on more left-turners than meso in the arrow and a third fewer in the permissive
  green, so what it leaves at a red waited for a gap (`--example left-at-red-probe`).
  Yet both tiers' left-turners face nearly the same oncoming stream when permissive, with gaps
  enough for eleven to sixteen times what either sends on (`--example permissive-gap-probe`).
  Two-thirds of micro's waiting left-turners wait for an oncoming vehicle that comes within the
  critical gap, and a fifth let go a gap that turns out wide (`--example gaps-let-go-probe`).
  Those gaps are let go for an oncoming right-turner held for walkers, which micro's left-turner
  reckons as about to cross (`--example reckoned-arrival-probe`).
  A trial that lets micro's drivers count such a held vehicle as not arriving
  (`MicroSim::set_walker_holds_reckoned`, off) sends hardly any more, since the same walkers then
  hold the left-turner, and brings close conflicts (`--example walker-reckoning-trial-probe`).
  Neither tier sends a left-turner while its own crossings are in use; micro's third fewer falls
  while they are free, when it mostly has no left-turner waiting and meso sends well short of
  capacity (`--example left-held-or-free-probe`).
  By the part of their own line's cycle, micro sends more left-turners than meso in the arrow
  and fewer on amber, where its standing left-turner stops; over the cycle the tiers send as
  many from a gate (`--example left-when-probe`).
  Micro's larger arrow is its larger stock: it holds 0.08 to 0.35 more left-bound vehicles than
  meso as every part of the cycle begins, and still sends a smaller share of those waiting as
  the arrow begins (`--example left-carry-probe`).
  Followed cycle by cycle, the left-turners micro's arrow leaves are mostly still moving up to
  the line as it ends; half or more wait round to the next arrow, and between signals about as
  many are left on a lane not leading on as miss the turn (`--example arrow-leftover-probe`).
  They are the back of its queue, not late arrivals: micro sends more than meso early in the
  arrow but almost none in its last seconds (`--example arrow-stock-probe`). That is micro's own
  rule: it reckons an opposing vehicle held at red to arrive as its line turns green, so its
  first left-turner gives way once less than the 4.5 s critical gap of the arrow is left, while
  meso sends to the arrow's end (`--example arrow-end-probe`). That arrow is 14 s, because a
  permissive left's line stays green through its 8 s arrow's amber and all-red; traffic-design's
  reading of the manual puts a yellow arrow there, and bounds its critical gap to arrivals once
  the opposing queue has cleared, so neither tier's rule for those 6 s rests on the corpus.
  Built with left turns protected only, so the arrow ends in its own amber, the tiers' left
  stocks nearly agree: micro's exceeds meso's by 0.03 to 0.07 a left turn a cycle, against
  0.27 to 0.34 as the level has them (`--example protected-only-probe`).
  Those 6 s are not where most of the split lies: a trial that shows a permissive left's line
  its arrow's amber and all-red there (`Signals::arrow_amber`, off) leaves micro's excess at 0.25
  to 0.30, little less than without it, and meso sends more than micro in the permissive green (`--example arrow-amber-probe`).
  In that green neither tier sends much while the oncoming queue discharges; meso sends nearly
  three times micro's in the amber from a gate, and more mid-green between signals as walkers clear,
  both far below the gaps' capacity (`--example permissive-green-probe`).
  Letting micro's left-turner giving way go early in the amber, as meso's flow does
  (`MicroSim::set_yield_on_amber`, off), cuts micro's excess from 0.27 to 0.34 to 0.04 to 0.17,
  though a few then reach their line after the all-red (`--example amber-yield-probe`).
  Mid-green micro is not short of left-turners at its line: most of its surplus over meso stands
  there behind one giving way, and its shortfall is in how often that one goes, mostly while
  walkers clear (`--example mid-green-stock-probe`).
  The tiers part in the first 6 s after the crossing clears: micro's left-turner waits out the
  right-turners the same walkers held, released close together, while meso sends near Drew's
  capacity, which takes the stream's gaps as random (`--example since-clear-probe`).
  Holding meso's left turn while the queue it gives way to discharges, after Fambro's model
  (`MesoSim::set_queue_clears_first`, off), takes about half that gap out of the first 3 s but
  none of the hour's: meso sends what it holds later in the green (`--example clears-first-probe`).
  With both trials on, micro's excess is 0.03 to 0.16, nearly all of the cut micro's own
  (`--example paired-trials-probe`).
  Micro's left-turners spend 36 to 37 s on their link against meso's 23 to 27, standing about
  twice as long, though meso charges its start-up and slowing beyond the line
  (`--example left-time-probe`).
  That charge is only about 2 s a send; counted in, micro's left-turners still take 8 to 11 s
  longer (`--example left-charge-probe`).
  Nearly nine tenths of micro's surplus standing is within 20 m of the line, about 11 to 12 s a send of it
  within 8 m (`--example left-stand-probe`).
  Most of it is at red, not waiting for a gap (`--example left-head-probe`).
  Meso's critical-density count hides some of its own standing at red; counted all against all,
  micro still holds 6 to 7 s a send more near the line (`--example left-cell-probe`).
  Its permissive surplus is its left-turner letting opposing vehicles due first go by, not the
  size of its critical gap (`--example left-margin-probe`).
  Micro's trials close about two thirds of that gap from a gate and two fifths between signals, and
  yield on amber brings some 84 close conflicts an hour (`--example left-trials-probe`).
  Nearly all of those are its left-turners meeting left-turners from the cross street
  (`--example amber-conflict-probe`).
  Each has one crossing its line on red at near full speed, its stop decision put off past
  where it could stop, into the cross street's arrow (`--example amber-left-pair-probe`).
  Kept to judging only while it could still stop, it sends none over on red and closes
  almost none of the gap (`--example amber-stoppable-probe`).
  As the level has it, nearly all its left-turners' time on the link is spent in the pocket,
  not in reaching it (`--example left-lane-probe`).
  Between signals they hardly reach their speed on the link, losing some 10 s a send moving
  (`--example left-move-probe`).
  Most of that is lost within 60 m of the line, on green and not (`--example left-loss-probe`).
  Between signals, over two in five of those that come on while their left is green wait out
  the red, though the median spends 21 s on the link (`--example left-spread-probe`).
  More than half of them could have reached the line in that green at their own speed
  (`--example left-catch-probe`).
  A green that leaves a queue in the pocket sends no more than one that leaves none, two or
  three (`--example left-per-green-probe`).
  It sends none while walkers are on a crossing of its turn, and greens that leave a queue
  have some 6 s more of that (`--example left-green-head-probe`).
  Meso's is held alike; micro's falls short of meso's only in its permissive part with the
  crossings free, some two thirds of meso's rate between signals (`--example left-part-sends-probe`).
  There it has a left-turner waiting a fifth of the time and, while one waits, sends about
  meso's rate between signals and more than meso's from a gate (`--example left-head-rate-probe`).
  The oncoming stream holds that head for the same share of the time on both kinds of link;
  between signals it is slower once its gap is clear (`--example left-head-hold-probe`).
  Room on the link it goes to is alike on both, and does not account for it
  (`--example left-exit-room-probe`).
  Between signals its head stands at its line longer once its gap is clear, 2.25 s a spell
  against 1.77 s (`--example left-clear-head-probe`).
  Those spells are mostly its own amber, more often between signals, and on green a pull-away
  more often on the free start (`--example left-spell-end-probe`).
  In its own amber micro's sends about two-fifths of meso's, most of its shortfall from a gate
  (`--example left-amber-sends-probe`).
  Micro's yield-on-amber trial closes that only by crossing on red; kept to vehicles that could
  still stop, it closes almost none (`--example amber-trial-sends-probe`).
  A head standing at its line as the amber comes on seldom has its gap clear in the 1 s that
  leaves it (`--example amber-head-window-probe`).
  Yet nearly every such head's gap clears within the amber, most by 3 s
  (`--example amber-gap-clears-probe`).
  With the stoppable trial such a head mostly starts on its gap and stops again when its 1 s
  is up (`--example amber-restart-probe`).
  Judging instead while it could still reach its line, an off-by-default trial, sends more than
  meso's in the amber, taken from the arrow; from a gate micro's left turn already sends
  meso's hour (`--example amber-reach-sends-probe`).
  Its crossings on red all fall early in the all-red, each by a left-turner whose window shut once it
  could no longer stop (`--example amber-reach-red-probe`).
  Kept to vehicles that could still stop, it all but ends those and sends no more in the amber
  than with the trials off (`--example amber-reach-stoppable-probe`).
  Between signals, over the hour, micro's left turn now sends as many as meso's, and the few
  left-turners it loses came on bound for it and went some other way (`--example left-hour-account-probe`).
  Every one of those goes straight on from a lane that does not lead left (`--example left-gone-probe`).
  They came on outside the pocket, about half of them starting on the link, and were refused it for want of room
  (`--example left-lane-miss-probe`).
  Letting such a vehicle wait at its lane's end for a gap, an off-by-default trial, ends the
  misses but cuts what micro sends over the hour by a seventh (`--example wait-course-probe`).
  Letting such a vehicle in instead, another, spares a sixth of the misses and keeps what
  leaves the city over the hour (`--example let-in-probe`); it is now the game's, the gameplay
  default `micro-let-in`. With walkers it saves every vehicle about 0.3% of its time in the city
  over the hour, 212.1 s against 212.8 on the mean of eight seeds (`--example late-hour-probe`).
  Nearly all of that falls on the links between signals, four-fifths of it standing
  (`--example let-in-cost-probe`).
  The holding back itself takes only a thirtieth of it, and of the vehicles held back for,
  more go on in their lane than get in (`--example holding-back-probe`).
  About three-quarters of the saving between signals is vehicles bound right standing less in their
  queue, with hardly fewer left turns made (`--example let-in-turn-probe`).
  Even with the vehicles standing behind the holders while they hold, the holding comes to only a
  fourteenth of what letting in saves (`--example behind-holder-probe`).
  It spares near half the left-turn misses, and right turns still miss, kept from their lane the length of the
  link beside a standing queue (`--example let-in-miss-probe`).
  Nearly every one of those between signals comes a lane off and hardly ever changes lane, and the kerb queue
  it needs reaches on average seven-eighths of the way back along the link, against a third
  for those that make the turn (`--example right-miss-probe`).
  Letting such a vehicle slow to fall in behind that queue, another off-by-default trial, spares
  two-fifths of those misses but adds about 1.4% to each vehicle's time in the city (`--example fall-in-probe`).
  Four-fifths of what it adds between signals falls on the vehicles bound right themselves
  (`--example fall-in-turn-probe`).
  The misses it leaves come on with the kerb queue reaching back to within some 15 m of the
  link's start, too little room to fall in (`--example fall-in-miss-probe`).
  Of those, two in five came straight on, missing at some eight times the rate of those a left
  turn puts there, and a third had paths naming the kerb lane they never reached
  (`--example came-on-probe`).
  With all three trials on, falling in, any-lane turns and keeping clear, micro misses about a third
  as many turns as with letting in alone, for some 11.3% more time a vehicle, and close conflicts
  stay under one a run (`--example trials-together-probe`).
  Falling in is now the game's too, the gameplay default `micro-fall-in`; in the headless run over
  ten minutes it leaves the city's counts and smallest gap as they were.
  The left turns between signals it still misses come on off course beside a queue for the turn
  reaching some 101 m back of 120, five in six of them held back for to no avail
  (`--example left-miss-probe`).
  Over the hour the left turn between signals sends as many as meso's with or without it, though one
  seed's hardest stop rises by a quarter (`--example let-in-hour-probe`).
  That stop is micro's log counting deceleration asked of a vehicle at a stand; by the speed lost,
  letting in brakes no harder, and few hard stops come from a lane change (`--example hard-stop-probe`).
  The misses left are turners the turn before put on the far side of the road: nearly every right-turn
  miss between signals began in the inner lane (`--example miss-origin-probe`).
  Letting a turn enter any through lane of the street it turns onto, `any_lane_turns` on the
  grid, offered for a trial and off unless set, spares half the misses but brings close
  conflicts (`--example any-lane-probe`).
  Those are left-turners stopped in the junction, the kerb lane they enter standing back to it
  (`--example close-call-probe`).
  Keeping a junction clear, `set_keep_clear` on micro, a trial off unless set, holds a vehicle
  that can still stop at its line while the lane past it is full to its start; with any-lane turns
  it brings their close conflicts from sixteen over six seeds to six (`--example keep-clear-probe`).
  Two of those six are left-turners judged to have room while they could still stop, the lane
  past most likely filling in the last second (`--example clear-call-probe`).
  Judging that room by where the lane's rearmost vehicle would come to rest,
  `set_keep_clear_rest`, a trial off unless set, leaves one on each of two
  seeds, and lets no vehicles overlap (`--example rest-clear-probe`).
  None now overlap under either rule; those that did were each a lane change into a pocket just left by
  a left-turner whose rear was still over the junction, which the hold hid (`--example overlap-probe`).
  Keeping clear now never hides a leader still over the junction; as the lane stands it is
  unchanged and keeps every seed's smallest gap above 2 m, and by rest lets no vehicles
  overlap either (`--example seen-leader-probe`).
  Holding a vehicle only for walkers on its half, `own-half`, offered for a trial, cuts that to
  136 s, but vehicles then drive over a half with a walker on it 270 times an hour on the mean
  of eight seeds, against 55 by the default, so the default keeps the walker heading for it.
  traffic-design holds how a pedestrian changes a turn as `[open]`, so the rule is a
  gameplay default, `vehicle-yielding-to-walkers`. `--example walk-probe -- [minutes]`
  reports them, beside the same city run without walkers. Over the first hour 1,896 came in and 1,545 left, with at most 415 on the
  walkway; of 6,527 crossings none started outside WALK, the median took 16.2 s and the 99th
  percentile 29.6 s, and 50 ended after the conflicting traffic was released. Eight took over
  a minute. In the longest, 230 s, two walkers meeting at right angles at a corner stall
  against each other's push, which the 1995 set leaves unbounded near the ellipse's axis and which no
  fluctuation shakes loose, since the formulation's fluctuations are left out and the corpus
  gives them no amplitude. Over that hour 40 of micro's 11,165 vehicles reaching a lane's end
  drove over a crossing in use, unable to stop; legs ran at 3.99 m/s against 5.53 without
  walkers, and 178 vehicles were on micro at the end, 105 of them standing, against 138 and 109.
  `--example held-probe -- [minutes]` splits what the walkers cost. Over that hour 89% of
  the time a vehicle was held for them fell on right turns from the kerb lane, and through
  vehicles stood behind those turners, 6,437 vehicle-seconds. Micro records why it kept each
  from the lane beside (`MicroSim::kept_lanes`): MOBIL refused that lane for 142 of them, and
  for 6,296 never weighed it, since the vehicle turns right at the junction after and the lane
  beside leads only onto lanes of the next link that do not, and a lane is on course only if it
  leads on two links ahead. Tried one link ahead, or with one change back allowed, the course
  freed them, to 782 and 413 vehicle-seconds, but missed 118 and 76 turns against 17, so it
  stays. Until micro took a vehicle's
  course by link they could not change lane at all, as the lens draws a path lane by lane, and
  stood 16,929; with walkers the city's vehicles then stood 223,342 vehicle-seconds more than
  without, and now 98,416. Over a third of what is left is the kerb lane standing at red, from
  118,677 to 159,518 vehicle-seconds, as a turn held through its green leaves a queue.
  Left-turn pockets stood at red 52,970 against 45,530: a left turner giving way to the
  oncoming right-turners walkers hold is held by the same walkers, though micro counts it as
  giving way. Left turns on the permissive green fell from 1,495 to 832, and more waited for
  the next arrow. A draft question asks traffic-design what pedestrians cost a
  turn ([.yidam/asks](.yidam/asks/traffic-design/pedestrian-turn-saturation.md)).
  Drive it with
  `cargo run --release -p game --example headless -- [speed minutes [map.toml]]`, with the whole city in
  view. `game::meso_city` loads the city on the meso tier from the same gates, sending and
  routed as in a given hour; `--example meso -- [minutes]` runs the lens with the whole
  city in view and meso alone from empty at the busiest hour, side by side. Meso gives a
  left-turn lane its own cells, as a lane group, so a left turn held for a gap holds back
  nobody until its lane is full, and it uses the amber as micro's drivers do. The lens draws
  routes by meso's turning shares, and its vehicles change lane to reach their turns, so the
  tiers carry the same turns. It draws a route three of micro's lookaheads, about 3.8 km, past
  the link it starts on, and carries it on once less than two and a half are left, choosing
  again the lanes ahead from the link after next, so a vehicle sees its route as far as it
  looks and comes to each link on a lane that leads on. A turn newly drawn as a route is
  carried on can fix the lanes back along it, which a route drawn whole meets where its vehicle
  spawns and a route carried on meets by a lane change near its vehicle. Drawn two lookaheads
  ahead and carried on below one and a half, routes on a 30 by 30 grid in view missed 281
  turns on average over twelve seeds and thirty minutes when first tried, of about 76,000 lane
  changes for routes, against 247 drawn whole; drawn three ahead, 248, the frame after a lens
  opens at 70 by 70 about half a millisecond slower. The same grid now misses 2,321 on average
  of about 73,000, a rise that came in when a vehicle could take any lane leading on to its
  next link (dfcefb5b) and is not yet understood. The tiers' turns differ by 0.068, and in the
  starter city, about 500 m across, no route runs that far.
  Meso charges each start what micro's vehicles lose
  accelerating, reckoned at the pack's free-start a since micro's queue heads move off with it
  on an empty road. When every site took NTS's shares and the
  city was busiest at 08:00, the tiers agreed over ten minutes on the game's seed, but that
  seed drew micro's luckiest routes: over twelve seeds micro averaged about 4% slower over ten
  minutes and 5.5% over thirty, and the figures below are from that demand. At 17:00, the
  busiest hour now, with about two-thirds of the vehicles, micro averaged 1.7% slower over ten
  minutes and 2.2% over thirty while left turns were protected-only. The game crate's test of
  the two tiers takes micro's mean over those seeds, not the game's one. Micro's route draws
  sent each 8 s left arrow a varying number of vehicles a cycle, it served at most five, and
  the cycles that brought more left a queue; meso splits flow by the shares, so its arrows
  rarely held one over. The draws are independent, as the lens makes them, and held over an
  arrow serving five whole vehicles they accounted for about the thirty-minute gap at 08:00.
  With left turns permissive, both tiers run faster, micro 86.8 s a vehicle over ten minutes
  on the mean of twelve seeds against meso's 84.8, and micro is slower by 2.4% over ten minutes
  and 3.2% over thirty. With micro's heads on the free-start a micro takes 88.6 s, and meso,
  charging its starts at that a, 86.5, so micro is slower by 2.3% over ten minutes. The heads
  also cost micro about one vehicle a cycle at a line, which meso's start-up, taken off its
  cells, does not model; so meso also holds a queue at a red line back as a released micro
  queue falls behind its slower head, a lag reckoned from the IDM set, about 1.3 s 8 s into a
  green and 1.86 s once settled. On one oversaturated lane that takes micro's shortfall from
  0.99 vehicles a cycle to 0.15, and in the city it moves either tier by 0.03 s. At longer
  greens micro lets out about one vehicle a cycle more than meso: a released IDM queue runs
  ahead of the curve's capacity while it accelerates, a car ahead of meso's line by the
  eleventh and two by the forty-first, and meso's cells cannot carry that flow. The engine
  records the difference and does not raise meso's capacity to match. Micro's drivers slow and
  wait for gaps at any flow; with micro's critical gap at 0 micro is slower by 0.87% over ten
  minutes and 1.17% over thirty, so giving way accounts for about 1.5 and 2.0 points of the gap.
  traffic-design holds Adams' delay, a lone driver's wait for its gap, but its pack does not
  export it, so meso charges it below capacity as a gameplay default, and nothing to a vehicle
  with a queue ahead, which its cells already hold at Drew's capacity. That moves micro's lead
  only from 2.36% to 2.24% over ten minutes and from 3.21% to 2.99% over thirty: most of the
  city's permissive turns cross with a queue ahead, and what micro's turners lose there is not
  a lone driver's wait. The engine leaves the rest in place. The assignment that routes both
  tiers adds the same wait to a permissive turn's arc, over the share of its open time that
  oncoming traffic is open too, about 0.3 to 0.9 s at the busiest hour. Turning shares move by
  up to 0.34, since many of the grid's routes cost nearly the same, and about a fifth of the
  flow giving way goes another way. Fewer vehicles turn left at all, and both tiers run faster,
  micro 83.3 s and meso 78.9 over ten minutes and 88.5 and 84.4 over thirty, so micro's lead
  widens to 5.57% and 4.89%; with micro's critical gap at 0 nothing changes. The left-probe
  example puts the widening in the left turners waiting at red, which fall more on meso than on
  micro, while a turn in its permissive green costs each tier about what it did. BPR on a
  capacity scaled to the green slows a movement only near that capacity, so until the
  assignment charged it, a movement's wait at red cost nothing. The gameplay default
  `macro-red-wait` charges each movement with a line a lone driver's mean wait at its red,
  arriving at random: r²/2 over the cycle for each r seconds the line is closed. traffic-design's
  pack exports the HCM 2000 control delay, whose node holds that this is its uniform term at no
  flow, and binding refuses a pack whose Arrival Type 3 set would give another. Until ecdce135
  the engine charged it at every flow, and the figures that follow were measured so. That is about 21 s for
  a through movement and 13 s for a left turn open on its arrow and in its permissive green.
  Macro's mean time rises from 33.1 s a vehicle to 91.1 at the busiest hour. More of the flow
  turns left, 3,849 vehicles an hour on the turns against 2,453, and every arc stays below a
  third of its capacity, so BPR adds little. The one-lane pockets back up at red, which a lone
  driver's wait does not see. Both tiers run slower, micro 95.4 s and meso 94.2 over ten minutes
  and 104.1 and 102.8 over thirty, so micro's lead falls to 1.27% and 1.30%, and with micro's
  critical gap at 0 to 1.50% and 1.51%. The left-probe example puts the slowing in the left
  turners waiting at red: their vehicle-seconds there rise from 17,305 to 32,478 on micro and
  from 15,501 to 33,887 on meso over minutes 10 to 40. The engine keeps the charge, since meso
  holds every vehicle at red, and does not raise it to fit the tiers. `--example red-probe`
  sets each movement's delay on both tiers beside its charge: a signalled movement is charged
  21.3 s and costs 25.6 on micro and 24.1 on meso, and one that gives way 13.1, 18.3 and 15.0.
  0.368 of micro's crossings never stand, against 0.533 before the charge, though a signalled
  movement is open 0.29 of its cycle: the old routes ran in platoons through successive greens,
  which a random arrival does not see. Charging each driver by when it crossed the line before,
  tried at d329f93 and reverted, leaves 0.387 never standing and widens micro's lead to 3.09%,
  so the engine keeps the lone driver's wait. `--example platoon-probe` prices one commit's
  routes at another's. The routes found before the charge, at a91cbfb, cost 88.95 s a vehicle
  at d329f93's prices, against 92.62 for the routes d329f93 finds itself. But they are 3.5% from
  equilibrium, since each driver gains by leaving a platoon whose loss falls on the others, and
  assigning from them moves them to within 0.093 of d329f93's own. At main's prices they cost
  94.10 against 91.07. `--example gap-probe` routes each hour's trips as the game does, from
  nothing and again from those routes: at every hour the relative gap at the capacities and
  waits the routes' own flows give is within the 1e-4 target to the digits printed, at most 0.00010, at 07:00, 13:00 and 14:00,
  so the 0.0038 d329f93's own routes stood at was that trial's. From ecdce135 `macro-red-wait`
  is the control delay itself at each signalled movement's flow, d1 with PF 1 and d2 with k 0.5
  and T 900 s from the Arrival Type 3 set, I 1.0 for an isolated signal, since the corpus holds
  metered arrivals open, and no initial queue; the uniform term is the lone driver's wait over
  1 − min(1, X)·g/C, and `lone-driver-uniform-arrival` stays offered. At the busiest hour its
  routes cost 117.27 s a vehicle against 112.08 under the lone driver's wait; the lone driver's
  routes stand 0.0109 from its equilibrium and assigning from them ends within 0.009 of its
  own, while its routes stand 0.0002 from the lone driver's equilibrium and end 0.151 away, so
  the flat wait left routes loose that the control delay pins. Over ten minutes micro takes
  115.7 s and meso 107.8 against 114.3 and 107.9. From f1004db5 `macro-pedestrian-turns`
  scales each signalled movement onto a link with a crosswalk by traffic-design's HCM 2000
  pedestrian adjustment for permitted turns, set `hcm-2000`, each movement its own lane group,
  its walkers the walkers' expected flow over the crossing and its protected share the open
  time while nobody walks; a movement that gives way is an opposed left, and `none` stays
  offered. Micro and meso do not read it. Right turns keep 0.80 to 0.91 of their capacity at
  the starter city's walker flows, and at the busiest hour the routes cost 117.87 s a vehicle,
  the routes found without it standing 0.0003 from its equilibrium; over ten minutes micro
  takes 117.3 s and meso 107.9. The meso example ends with
  what each tier drove and the PM2.5 that comes to. Over twelve seeds the tiers drive the same
  distance to within 2% in ten minutes, though micro takes longer, and the tiers test holds them
  to it.
  `SEED` on the meso example, turns-probe, miss-probe, polite-probe, free-probe, link-probe, pair-probe, stand-probe, line-probe, brake-probe, held-probe, walk-probe, pet-probe, close-probe, back-probe, churn-probe, first-probe and `--example arrow-probe` draw the lens's routes from another
  seed; arrow-probe makes the left turns protected-only, follows each arrow cycle by cycle, tests its arrivals against
  independent draws, and prints what they would hold over an arrow of CAPS a cycle.
  `CRITICAL_GAP` sets the left turns' critical gap on both tiers of the meso example, and
  `--example left-probe` follows each permissive left turn on both tiers: the turns made on its
  arrow, permissive green and amber, its oncoming flow against Drew's capacity, and the
  vehicle-seconds spent on it in each state.
  `--example link-probe`
  breaks the two tiers down link by link, `--example churn-probe -- [minutes]` counts micro's
  lane changes step by step, the changes back to the lane left and those by a head on its free start and how many of those were for its route (seven in ten over twelve seeds),
  `--example brake-probe -- [minutes]` reads each vehicle's braking step by step and splits
  the steps above the stop decision's deceleration by what held it, with the hardest the IDM
  asked for beside the hardest applied, taking `START`, `NOWALK` and `SEED` as the miss probe
  does,
  `--example polite-probe -- [minutes]` runs the starter city with MOBIL's politeness set by
  `P`, taking `START`, `NOWALK` and `SEED` as the miss probe does, and prints the vehicles taken
  on and left, the lane changes, those for a route, the misses, the smallest gap, the hardest
  braking and the mean speed (from p = 0 to 1, about a tenth more lane changes and little else),
  `--example free-probe -- [minutes]` runs the meso example's whole-city lens at the busiest
  hour and counts the vehicle-steps on a queue head's free start and the lane changes made from
  it, with `NOFREE` running micro without the free start,
  `--example link-probe -- [minutes]` runs the same lens beside meso alone and sums each tier's
  vehicle-seconds link by link, by the kind of link, with meso's time reaching speed, each
  tier's lost time against v0 and micro's time stood, its time lost slowing and not against v0, its stops and its lane changes, then what IDM loses slowing from
  v0 to a stand on an empty road, each tier's time on the links into a signal by the next turn,
  each tier's time by meso's cells along each kind of link, with meso's time lost
  there at its curve's speed, and the links where the tiers differ most, with walkers on the
  lens if `WALKERS` is set, which meso has none of,
  `--example pair-probe -- [minutes]` splits each of micro's lane changes on the same run by
  whether it came within a third of a second of the vehicle's coming on to the link or of its
  last change, back or on, and how soon,
  `--example line-probe -- [minutes]` sums each tier's vehicle-seconds in the line's cell of
  the links into a signal on the link probe's run, by the next turn and by 5 s of the turn's
  cycle from its green, and the same upstream of it, with the vehicles each tier sent over the
  line in each 5 s and its seconds on the link for each, and what each sends a lane a green in
  each of the green's first 20 s beside the curve's capacity and a released queue, `HEADLAG`
  as on green-probe,
  `--example stand-probe -- [minutes]` reads micro's vehicles stood on the links into a signal
  on the same run, by lane and by meso's cells back from the line, the gap each stands behind
  another and how far back each lane's queue reaches, where the head stands and, for a head stood
  when its line turns green, how soon it moves off and crosses,
  `--example back-probe -- [minutes]` splits the changes that go back within 10 s by
  how each was made and what the vehicles around did (309 to 372 an hour over twelve seeds, every one MOBIL's both ways), `--example first-probe -- [minutes]` reads the lane changes
  vehicles make in the step they come on to micro (97 to 135 an hour over twelve seeds, all but 1 to 8 of them
  MOBIL's, most away from a standing queue, three in four off a lane through the whole path, and
  how often each group misses a turn, those the lens starts off course among them, and
  every vehicle by the lane it came on on; `START` as on
  the miss probe), `--example miss-probe -- [minutes]`
  splits each turn micro missed by how it came on to the link it missed from and what kept it
  from the lane it needed (over the first hour from 07:00, 57, every one having come on to a
  120 m link off course, 33 standing at red beside a queue in that lane, 9 passing on
  green beside right-turners held for walkers and 15 on green with none beside; START and NOWALK set the hour and leave walkers
  out, and walkers add about two-fifths to the misses at 07:00 and double them at 17:00; it counts too the
  vehicles that came on to micro off course, 38 to 58 an hour at either hour with walkers or without, most of them where
  the queue in the lane they needed reached the cordon, and how many misses share a 90 s
  signal cycle with another on the same link against as many independent ones, by kind too), `--example pet-probe -- [minutes]` splits the post-encroachment times under SSAM's
  screen by the two movements and how each crossed its line, and counts the permissive left turns that came on to their lane inside their stopping distance (37 of 22,608 over 24 seeds' first hours, the only ones under the 1 s all-red) and the arrivals after a vehicle on amber that was still on the point at the next green, `--example close-probe -- [minutes]` puts each pair micro finds inside s0 down to what came just before (over twelve seeds of an earlier demand the smallest gap ran from 2.35 m to 2.71 m; the game's draw now has 1.28 m, a follower at 0.31 m/s closing on a leader on a lane ahead),
  `--example turns-probe` counts the lens's lane
  changes and missed turns over 30 minutes from the busiest hour, without walkers unless WALKERS is set, weighs micro's turns, and those its vehicles meant to take, against the shares in force as each vehicle left its link (a run crossing an hour ends on the next hour's) and the routes it drew against meso's shares, beside how far sampling alone would leave them, runs meso on the lens's turns, and takes LEFT and ACCEL to widen
  the arrows or raise micro's acceleration and GRID to run a larger grid, and `--example green-probe` runs one signalized
  lane on both tiers, NOSTART running meso without its start-up charge, NOFREE starting
  micro's heads at the set's a, SETSTART charging meso's starts at the set's a, NOLAG running meso
  without its head lag, `HEADLAG=standing` holding meso's queues back from a head standing s0
  short of the line and `HEADLAG=rising` that lag never falling, and SWEEP
  stepping the green from 5 to 14 s; `--example release-probe` releases a standing queue on the
  IDM set and prints how far it runs ahead of meso's line, SETA moving its head on the set's a;
  `--example queue-start-probe` releases a queue of 18 on micro and prints what each car loses
  against v0 beyond the line, by each 500 m of 3000 m, beside what a lone car loses from its speed
  at the line, and each tier's seconds lost per vehicle beyond the line on 3000 m and on a city
  block, meso with its start-up as the game charges it, at the set's a, with none, and as the
  game charges it with the set's slowing to a stand charged each vehicle that stood queued, and
  with the set's slowing back from a stand charged each vehicle crossing on behind a queue;
  `--example slow-probe` runs one lane from a gate into a signal on both tiers and prints what
  micro's vehicles lose there stood, slowing and not and on the lane after, what the IDM set
  loses slowing to a stand on an empty road, and meso's loss on both lanes with its start-up as
  the game charges it and at the set's a, beside what a slowing charge from the set would add,
  and as the game charges it with that slowing charged each vehicle that stood queued at the line
  and with the set's slowing back from a stand charged each vehicle crossing on behind a queue.
  `--example approach-probe` runs the slow probe's road and prints, by meso's cells back from the
  line, what micro's vehicles lose there stood, slowing and not and what meso's cells lose at
  their curve's speed, plain and with that slowing back from a stand, then micro's moving loss by the gap to the stand ahead beside a lone car
  of the IDM set slowing to a stand.
  `--example discharge-probe` prints each tier's crossings of the slow probe's line by second
  into the cycle and the seconds lost on the link and the lane after, micro also on the mean
  over its arrivals' phase in the cycle, and when each tier puts each of a released queue of 18
  over the line, with their mean headway beside meso's at capacity; meso runs each time also
  with the set's free-start head lag taken against its curve's capacity and carried past it,
  which `--example queue-start-probe` runs too.
  `--example scale -- [junctions [lens-blocks [warm-up [minutes [demand]]]]]` times the
  starter city's grid at a larger size, each street's gate given the first street's sites, and
  splits the frames in which an assignment's routes took effect from the rest; it times the
  filling of the lens as it opens, and at speed 1 it
  waits out each frame's 1/60 s, as a front end would, `SPIN` waits by spinning rather than
  sleeping, which keeps the processor awake, `PACE` waits out the frames at speed 100 as well,
  and `EACH` prints each such frame. On the
  machine it was run on, at 70 by 70 junctions, 19,880 links, one assignment from nothing took
  about 100 s while each round at the capacities its flows give started from nothing again;
  with each round starting from the last one's flows it takes about 12 s, and the next hour's,
  the slowest, about 23 s against about 250 s. Started from the routes in effect, one took
  about 1.4 s, most of it in finding each link's turns by a pass over every arc and each
  movement's arc by a search through them; found in one pass and by a map, it takes about
  0.45 s, and one from nothing about 10 s against 11.4 s. Most of what was left was finding
  each origin's cheapest routes; on networks of 4,096 links or more they are now found on the
  machine's cores, a few origins a core at a time, and their trips' flows added in the order
  of the origins, so the flows are the same; one from nothing takes about 3.3 s, and one from
  the routes in effect about 0.27 s. With 99,432 origin–destination pairs at that size now, one
  from nothing stops at the 200-iteration cap in about 35 s; each step heading for a mix
  conjugate to the last one's, as it now does, it ends nearer the gap, 1.3e-4 against 1.8e-4,
  in the same time, and one from its own routes takes about 8 s against 16 s. Off the frame, the hour's turn had waited 241 s when the next hour's
  assignment started 5 game-minutes before it and about 20 s when it started an hour before.
  Meso alone at speed 100 took about 60 ms a frame while an empty micro still noted every
  yield in the city each step and meso allocated its working figures each step; without
  either it took about 11 ms, 99th percentile 15 ms. On networks of 4,096 links or more a meso
  step now spreads its passes across the machine's cores: first each link's own figures, then
  each link gathers the offers into it, in a fixed order of the movements and sources feeding
  it, and works out what it takes in, then each link moves its cells on. So every run's
  figures are unchanged. Each signal's place in its cycle is worked out once a step and each
  link's cells are held together, which cut the step's work by about 8% with the same
  figures; meso alone takes about 4.3 ms, 99th percentile 6.3 ms, and about 4.5 ms, 99th
  percentile 5.6 ms, since a step keeps the state it works out apart from the state it reads,
  so that it can be worked out ahead (below). Run back to
  back, 300 game seconds now pass in under a second, before an assignment started from the
  routes in effect took to finish, so the frames routes took effect in waited for it, about
  0.6 s; it is now done first, and so, since its routes are found on every core, is the
  next hour's from nothing, for which the hour's turn waited about 3.9 s. Paced to the frame they pass in 3 s and the assignment is
  done first either way. At speed 1 a lens of
  6,240 links holding at most about 2,600 vehicles took 1.9 ms a frame on average, 99th
  percentile 13 ms, against 20 ms before the step was spread. The 99th percentile fell in the
  frames a meso step runs in, one in 60, which took 13 ms on average when the frame sleeps
  between them, their own 99th percentile 16 to 17 ms, at the frame's 16.7 ms, and 3.2 ms,
  99th percentile 4.0 ms, when it spins; frames with micro steps alone took 5.3 ms and 0.7 ms.
  While the lens runs micro, each micro step now works out its share of the next meso step
  ahead of it, on its own thread, and the meso step works out again only the links changed
  since, such as a held link whose room changed, and those whose figures follow from theirs;
  the figures are the same. Frames with a meso step now take 10 ms sleeping, their 99th
  percentile still about 17 ms, and 2.0 ms, 99th percentile 2.6 ms, spinning; frames with
  micro alone take 6.5 ms and 1.1 ms; all frames' 99th percentile is 11 ms and 2.0 ms. Each
  link's vehicles are now kept in one array beside the links, and its totals in the log in
  arrays of their own, so the step takes on what it worked out with a swap of each and a short
  tally rather than passes over every link: a step worked out ahead takes about 0.35 ms,
  against 1.6 ms or more. Frames with a meso step now take 7.9 ms sleeping, their 99th
  percentile 13 ms, under the frame, and 1.9 ms, 99th percentile 2.5 ms, spinning. Each micro
  step's share of the next meso step is now worked out on a thread of its own while the micro
  step runs, rather than after it: frames with micro alone take 5.4 ms sleeping, 99th
  percentile 8.0 ms, and 0.73 ms spinning, 99th percentile 1.0 ms, against 5.9 ms, 99th
  percentile 10.6 ms, and 1.2 ms; all frames' 99th percentile is 8.5 ms and 1.4 ms. The worst
  frames came about 1.3 s after every light in the city turned green together, when the
  vehicles at the front of each queue, about 1,750 of them when the lens has just opened,
  crossed their lines in one step, and each searched every vehicle on a junction point for
  conflicts: 19 ms sleeping and 6 ms spinning. Each now finds who is on a point by its lane,
  and the worst frame sleeping is 13 ms, one with a meso step, and spinning 10.5 ms, the frame
  the lens opens in; frames with micro alone are at worst 10.5 ms and 1.3 ms. So the engine's work fits the frame, and what is over it is the processor slowing down
  while the frame sleeps: a fixed loop that touches no memory runs 2.3 to 3 times slower
  paced by sleeping than by spinning, and the step's passes over the cores take about 8.5 ms
  sleeping against 1.6 ms spinning, whether the links are dealt out in equal runs or claimed
  in small ones. Asking for user-interactive scheduling did not change it, nor did spinning
  only the last 1 or 4 ms before each frame. Opening that lens took about a
  second while meso counted its vehicles afresh after each link it handed over; it now takes
  about 5 ms. The frame after it, in which about 1,850 vehicles the filling left owed come
  onto micro at once, took about 27 ms either way while each was drawn its route to the
  cordon; drawn about 3.8 km ahead and carried on, it takes about 15 ms run back to back, and
  the worst frame spinning is about 16 ms, while sleeping it stays about 28 ms. At 30 by 30 and three times the demand, a lens of
  3,480 links holding at most 8,400 takes 3.9 ms, 99th percentile 15 ms. With the lens over the
  whole city, holding up to 15,200, frames with micro alone took 10.8 ms sleeping, worst
  20.5 ms, and 2.7 ms spinning, while each step drew routes for 120 to 180 vehicles that could
  not be inserted, every lane free to them crowded by vehicles on the lanes leading in. A
  vehicle that cannot enter any free lane at its speed is now drawn its route's links, so the
  run's random numbers move as before, but laid no lanes and tried no insert; a step's lists
  of vehicles by lane are kept between steps, a vehicle is found by its id by a binary search,
  a vehicle's lane changes are weighed from the lanes leading to its next one, found once, and
  the first vehicle across a lane given way is found once a step. Frames with micro alone now
  take 9.5 ms sleeping, 99th percentile 13.6 ms, worst 15.2 ms, and 1.9 ms spinning, worst
  4.0 ms; frames with a meso step 10.4 ms and 2.1 ms, their worst sleeping 17.0 ms; the
  results are the same to the hash. Spawn still spent most of its time finding each link's
  spawn speed, 80 rounds of bisection on the IDM, at every try; it is now found once after
  the density it comes from changes, and in filling a link once a cell, so filling that lens
  takes 35 ms against 73 ms. A step that runs meso finds what spawn reads of each lane in the
  pass it counts vehicles in. Frames with a meso step now take 9.4 ms sleeping, worst 14.6
  ms, and 1.9 ms spinning; frames with micro alone 8.9 ms, worst 15.1 ms, and 1.6 ms; so in
  that run every frame fits the 16.7 ms budget. Starting an assignment copied all of meso on
  the frame, about 10 ms at 70 by 70, so paced at speed 100 the frames routes took effect in
  took 17 to 19 ms; every assignment's thread now shares one copy, taken as the game is built,
  of what an assignment reads, which nothing in the game changes, and those frames take 4 to
  6 ms, the hour's turn 16 ms, with the same results by hash.
  `--example crowd -- [plaza|corridor [walkers [density [seconds]]]]` times the micro tier's
  walkers against the sizing target of about 5k pedestrians in a lens. On an M4 Pro with 12
  cores, 5,000 walkers in a plaza at 0.5 to 2 a square metre, or a 4 m corridor at 1 to 3,
  take 0.65 to 1.73 ms a step on average, worst 2.18 ms, and 3.9 to 11.6 ms on one thread.
  At speed 1 a frame carries at most one 0.05 s step, so 5k walkers fit the 16.7 ms frame
  with room for the lens's vehicles. With `WALKERS` set (and `WALKER_DENSITY`, 1 a square
  metre unless given), the scale example steps that many walkers in a probe plaza beside the
  lens, on the same frames and cores. At 30 by 30, with up to 2,599 vehicles on micro and
  5,000 walkers, frames with a micro step take 7.8 ms sleeping, worst 13.4 ms, and 2.1 ms
  spinning, worst 7.3 ms; the walkers' step 5.1 ms sleeping and 1.7 ms spinning. At three
  times the demand, up to 8,062 vehicles, the worst frame takes 17.5 ms sleeping and 9.4 ms
  spinning.
- `crates/viewer` is a thin Bevy 0.17 front end over the game, for watching and play-testing
  the engine, not for evidence about it. It draws the starter city in 2D: each lane, its stop
  line in the signal's colour, micro's vehicles coloured by their speed against IDM's v0, heavy ones drawn wider,
  meso's links shaded by how full they are, the walkers, and each crossing white while it
  shows WALK and red while it shows DON'T WALK, and a magenta ring for ten game seconds where
  a vehicle missed its turn. The camera's view is the game's
  view, so panning and zooming moves the lens, and `G` follows the vehicle clicked, keeping its
  link in view so it stays on micro; `K` saves the map of the city as it stands, its blocks'
  floor grown by development, to `target/saved-city.toml`, which the viewer loads again with
  `-- target/saved-city.toml`, with the streets built, the controls chosen and the blocks they
  cut, the streets closed, the speed limits signed and the cordon charged, starting at the hour
  of day it reached, the ledger as it had booked it, the streets being built, each to open
  when it would have, the trials switched, the levy set, the permit chosen, the founding its prices are read
  against and the drive between its blocks and the flows the gravity model last settled on, so a grown city grows on as it would have, though not the traffic on its streets,
  which starts afresh from that hour; `O` opens that saved map in place of the city shown, at
  the speed the viewer had; space pauses, `[` and `]` step the speed, and
  a corner shows the clock and counts. Clicking a vehicle shows its speed, lane, signal,
  leader, next turn, whether it is on course and whom it lets in or falls in behind, with its
  route drawn; clicking a junction shows each approach's signals, vehicles and queues; and
  clicking a street shows its link's pavement, the ESALs it has carried, and the years over
  the next 60 in which HERS's rule resurfaces it, with the water main under its block and
  the breaks it is expected to have, and the transformer serving it with its hottest spot,
  its aging and the share of a normal life it uses over those 60 years. `E`
  shades each link by the non-exhaust PM2.5 the game spreads over it by metres driven, per km
  of link per hour over the last five game minutes: emission along links, not a
  concentration. `W` shades each link by the years its pavement would last if the last five game
minutes' loads held day and night, a projection from a moment of the day, not a forecast; its
colours centre on the 15 years each street is built for, so a peak hour shows red. `L` shades
each block by the land rent the quantitative city gives it against the city's mean and rings
those where the pro forma says new floor would pay, and a street's panel adds its block's prices
and residuals. `B` runs a round of development: the ringed blocks' floor grows, the game's trips
follow without traffic restarting, and the HUD says what grew. `P` steps the permit each round
grows under: the level's own, then the most any block holds, then the least, under which no
block grows; a saved map holds the permit stepped to beside the level's own, and opens again at
it, as a step of its own if the grown city's steps no longer hold it. `V` steps a levy on building homes through 0, 5, 10 and 20% of the cost, which
the rings, the panel and each round of development then read. `M` lists the city's budget, each
line in its own price year's dollars and the totals within each price year, worked out again as
development adds dwellings, streets are built or the cordon's charge changes, and under them
the ledger's balance in each price year and the last street paid for, and the budget and the
balance carried into 2025 dollars by CPI-U, labelled as the game's choice, with what the city
owes, the interest it has paid and its debt limit, past which the street tool refuses a build,
and the carried balance as each of the latest eight budget years closed. `C` steps a charge on the vehicles
driving into the office blocks through 0, 0.5, 1, 2 and 4 1990 dollars, outlines the blocks and
gives the vehicles an hour crossing in; the game splits its trips again at each step. `S` steps
the limit the streets are signed with through none, 50, 40 and 30 km/h and gives what the cars
and heavy vehicles then want and the level the average dwelling hears; `H` signs only the
streets beside homes 30 km/h, and both give the loudest home's and the loudest block's level too.
`N` gives the level the average dwelling hears, the dwellings above the 54 dB threshold, the
risk of ischaemic heart disease over them against a quiet street's and the share of their
residents highly annoyed by Guski 2017's curve, worked out again as the
city's homes, streets, speeds or cordon charge change, and the minutes a week a worker at the
day's mean trip walks and cycles, with WHO HEAT's reduction in mortality risk for each. Vehicles are shaded
against the cars' desired speed on their own link. No overlay models
anything, and their colours and sizes are drawing choices. CI installs the Linux window libraries Bevy links against.
- `crates/conformance` runs every fixture against sim-core. The scenario kinds it runs, and
  the inputs each reads, are in [`docs/scenario-kinds.md`](docs/scenario-kinds.md).
- [`packs/`](packs/) holds one pack per corpus, six in all. Each is the corpus's own,
  generated by its engine-pack capability and pinned here as an unedited copy at the commit
  [`corpora.toml`](corpora.toml) records. Each value records its node, a verbatim span and
  its tier.

| Pack | Models | Source terms | Parameter sets | Parameter values | Fixtures | Effects |
|---|---|---|---|---|---|---|
| traffic-design | 25 | — | 42 | 194 | 27 | 1 |
| land-use-activity | 8 | — | 28 | 621 | 6 | 8 |
| urban-environment-health | 2 | 3 | 7 | 66 | 1 | 4 |
| civic-infrastructure | 5 | — | 12 | 105 | — | 2 |
| travel-demand | 2 | — | 2 | 24 | — | 7 |
| urban-land-markets | 3 | — | 5 | 32 | — | 4 |

Source terms are what a unit of activity emits: rolling noise per vehicle, non-exhaust PM2.5
per vehicle-km, and pavement albedo. The engine runs all three. Each corpus lists what it left out, and why, in
`.yidam/computed/engine-pack-omissions.yml`. A range a source reports with no distribution
is carried as `observed-range`: bounds only, never sampled. The schema carries trip rates per
1,000 sq ft of gross floor area and of gross leasable area as two units, never mixed, and per
dwelling unit, and land-use-activity's pack maps its ITE rates in those units and the NCHRP
screens to them. Its ITE rates per employee, per student and per fueling position stay out.
The schema also carries coefficients per minute, per minute per mile, per vehicle per worker
and per employee per square mile, as a choice model's are, one on a cost over an income in the
same year's money, which needs no price year, and one per km/h, as a speed correction's slope. Those fit 13 of the Model 26W coefficients
travel-demand's pack leaves out, and the slopes of urban-environment-health's Tier 2 speed
corrections, which its pack maps to per km/h at `[inference]`. Money has a unit only with its price year: the schema carries a coefficient per thousand 1990
US dollars, for Model 26W's three income terms, converted to per 1990 dollar and never to
another year's, since the engine converts no coefficient by a price index. With it, all 16 of Model 26W's held-out
coefficients have a unit, and travel-demand's pack mapped 15 of them, leaving out the bike
income term, which it now exports as −0.0097, the printed −0.0970 a misprint. Running
the model needs each worker's household income in 1990 dollars, which a scenario would bring.
Money alone has a unit only with its price year too: from the traveller-units phase the schema
carries thousands of 1990 US dollars for a household's income, vehicles a worker, and 1990 cents
a mile and a trip for a car's cost, the four units travel-demand's pack withheld Model 26W's
estimation sample's medians for want of, and the game's traveller reads them over its defaults
the day a re-pin carries them, refusing a default the pack now covers. Until then the car's cost
a trip is a gameplay default of 0, so play does not move.
McFadden's six stay out, their price year held `[open]`. The schema carries a unit per metre,
as Zgonnikov's distance term is, without which traffic-design's go probability is near zero.
It also carries vehicles per hour, converted to per second, and a rate per hour and kilometre,
converted to per second and metre, which MOBIL's fixtures need. traffic-design's pack maps
all three at the pin. Still not in the schema: a
coefficient per unit of a measure, as Clifton's slopes are. Some values are held `[open]`, such as AASHTO's layer coefficients. The 16 CNOSSOS
rolling-noise coefficients, once left out for want of a unit, are mapped in dB at `[inference]`.

**Conformance: 20 of 39 outcomes pass**
([`conformance/report.md`](conformance/report.md)). Handy's four smart-growth figures pass,
the Los Angeles office among them, and so does WHO HEAT's walking cap. NCHRP 758's D.C.
office near rail passes at each end of the report's baseline occupancy, 1.02 and 1.05
(0.45 and 0.47 of ITE); land-use-activity gives both ends as scenarios, since the report
names no value inside the range. The 32 traffic-design outcomes:

| Outcome | Fixtures |
|---|---|
| Pass | The Sugiyama ring refit passes all of Sugiyama's bands. Table I's settled-ring figures pass: both waves, the mean speed and the equilibrium speed. Weidmann's derived figures pass. |
| Fails, and the corpus says it should | IDM Table I fails all five of Sugiyama's bands on the ring: waves of 12.3 and 12.8 km/h against 17–23, an equilibrium speed of 7.8 km/h against 25–35, no car stopped against 3–8, and a fastest car at 15.4 km/h against 35–45. traffic-design's own run of Table I on the ring gives jams at 10–14 km/h with cars averaging about 7 km/h, and whether any car stops depends on the draw. The ring refit passes every band, so the cause is the set, a freeway calibration, not the engine or the harness. |
| Fails, and the corpus says it should | Seyfried's bottleneck flows are 24–38% above the macro capacity Weidmann's peak gives. traffic-design reads the gap as one between arrival conditions, a purposeful laboratory crowd against a placid one. Each fixture expects to fail on weidmann-1993, so the cause is the pairing with that set, not the engine or the harness. |
| Fails, as the engine's probes predicted | MOBIL's on-ramp peaks run high: 1,726 lane changes per hour and km against 1,050–1,150 at p 0, and 816 against 550–650 at p 1. The engine's divergence node predicted both from the probes it ran before the pack exported the run, and an independent build of the run with nothing from sim-core matches the engine's peaks. traffic-design now states δ 4 and s1 0, and no least time between a vehicle's changes. Whether a source states the IDM's floor stays open there. |
| Fails, and the corpus says it may | Lankershim's queue discharge against the Lankershim set fails all six of its fixtures, and in the same direction: the engine's queues leave too fast. At the scenario's 100.5 s cycle, with each queue's head on the pack's free-start a, the mean from the fourth position on is 1.77 s against 2.01–2.19 s, and positions 2 to 5 run 2.20, 1.92, 1.80 and 1.74 s against means of 2.68, 2.39, 2.21 and 2.09 s. Cars cross the line at a median 12.4 m/s against 9.31–9.77. Each fixture says the set's v0 is untested, since no speed limit is held for the street, and that a failure may be the set's v0 or a, not the model. traffic-design's calculator gets 1.70 s on the set even when its start is held to the street's 1.06 s move-off, and the engine reproduces its 1.66 s without one, so the late start is not the cause. The `discharge-causes` probe ties two of the misses to candidates, neither of them the model. With a at 2 m/s², positions 2 to 5 fall inside their bands, at 2.67, 2.36, 2.19 and 2.08 s. The set's a is not pinned, but traffic-design reads a city street at about 2 for the first car away and 2.5–4 behind it, and at 2.5 only positions 2 and 3 pass. The harness's exit is clear, and traffic-design now reads the street's as clear too: 47 of 106 heads had no vehicle within 60 m ahead, and 57 of 58 at the busiest line reached the next line, 208 m on, without standing, so the 9.5 m/s crossing speed is the queue's own. A signal 50 or 100 m past the junction moves the engine's crossing speed to between 7.6 and 12.6 m/s, but it lengthens the later positions, not the early ones. The set's a is a follower's, and the engine's queue heads take it, starting at 3.72 m/s² to 8 m/s where the street's free starts take 1.78; with its head at traffic-design's free-start fit of 1.90, a released queue's second headway rises to 2.36 s and its mean only to 1.71 s, and traffic-design's calculator gets the same. The pack now exports that fit beside the set, and the engine gives it to each queue's head: position 2 rises from 1.95 to 2.20 s and the mean from 1.75 to 1.77 s, so every fixture is nearer its band and none passes. No one input passes all six, and moving two to match them would be a fit, so the cause stays unknown. |

Each failure was written up as a draft question in
[`.yidam/asks/`](.yidam/asks/) and carried to traffic-design, which answered
all of them by `d9594356`. A second draft, from the first signalized street, was answered at
`d247ce8c`. Ten more are answered in the packs pinned now: traffic-design's on
what the discharge fixture should measure, on a fixture for MOBIL, held out for its units, and
on a permissive left turn's gap choice, answered with Fambro's capacity model and Zgonnikov's
go probability; land-use-activity's on area units, on NCHRP 758's LU 220 factors, their
peak-hour scope and daily rates for office and retail, and on ITE's hourly vehicle shares, for
four of the game's five land uses; travel-demand's on its mode-choice coefficients and on units
for Model 26W's held-out ones; and urban-environment-health's on its road-wear factor, speed corrections and the stage between
emission and AirQ+, and on a unit for its Tier 2 speed slopes. Four more, to traffic-design, are answered at
`b3f596a7`, the pin: on the three units the schema now lists, on the social force model's
units, on the Lankershim queue's head and the road past its lines, and on the delay to a
movement that gives way below its capacity. That last is answered in the corpus, with
Troutbeck's and Brilon's forms, but not in the pack. One newer draft, to travel-demand, on
the scale of Model 26W's employment density and whether its travel time counts time out of
the vehicle, is answered at `e6b5260`, and at the pin `dc95d96f` the pack follows the nodes,
omitting the density terms while their unit is held open. The engine has eleven open questions, and each waits on a claim a
corpus holds open or a value its pack omits. At b3f596a7 one closed,
whether the on-ramp run had a least time between one vehicle's changes, and one opened:
whether the game's dense crowds can be read as the social force model's while traffic-design
holds crowds above 0.3 a square metre open.
Two newer drafts, carried over on 2026-11-04, are answered at the pins: civic-infrastructure
gives the loads each vehicle class brings a pavement at `bb0f7f11`, and land-use-activity the
share of a land use's trips made by trucks at `5098ad42`. The game runs both.
A third, on what building and resurfacing a pavement costs, is answered in part at
civic-infrastructure's `d2fbe7e2`: its pack exports FHWA's HERS pavement improvement rule
and the AASHTO layer coefficients, and no cost. The game runs the HERS rule; it reads no layer
coefficient yet. At `d58fb2c` civic-infrastructure decided to keep its costs out until the
schema carried money with its price year and each cost's scope. The schema now does, and at
the pin `17c6cc0` the pack exports 18 costs so; the game reads HERS-ST's six to price its
street improvements, and Fort Worth's 2023 water main replacement estimate to price its
mains' renewal.
A fourth, to civic-infrastructure, asks for what IEEE C57.91 needs to reach a transformer's
hot-spot temperature, for a link from insulation aging to failure, and for Shamir and Howard's
starting break rate and a by material. It is answered in part at the pin `347d678`: the pack
exports the rated top-oil and hot-spot rises, the winding time constant, the loss ratio and a
30 °C reference ambient, and not the oil time constant, a load, aging to failure or the starting
break rate. At the pin `d43dee8` the pack adds the oil time constant for 5–175 kVA units as a
range of 181 to 332 minutes, and holds DOE's peak loading out for want of a triangular kind and
a printed apex, the starting break rate out for its open standing, and a load shape, an hourly
ambient and aging to failure open. The game runs C57.91 at a steady load that is a gameplay
default, so the range does not enter.
A fifth, to civic-infrastructure, drafted on 2026-11-05, asks for what a city takes in: a water
charge per account and per unit of water with its price year, what a residential account uses,
and a revenue instrument for streets. It is answered in part at the pin `1a28830`: the pack
exports Fort Worth's 2025 water service charge by meter size, its residential volume blocks and
fiscal 2025's property tax rate in the revenues section the schema carries from `3931b46b`, in
the shape civic-infrastructure decided, and holds use by dwelling type, the streets' share of the
levy and a fuel-tax distribution open. The game bills its dwellings the water charge, and levies
the property tax once urban-land-markets gives a value to levy on.
A sixth, to urban-land-markets, drafted on 2026-11-06, asks for that value: what a dwelling
sells for or is assessed at, and a structure cost, each with its place and year, so the property
tax has something to levy on and the pro forma's value over cost could be read rather than
picked. It is answered in the corpus at `b61256a`: Tarrant's 2025 roll's average Fort Worth
single-family parcel, $305,370 of market value at 2024 prices, a new Southern house's $146.94 a
square foot of floor and NAHB's 2024 construction cost of about $162 a square foot, with
commercial floor's value open. Nothing leaves its pack until the schema has a value slot, which
it carries from `7e4cbb59`. At the pin `22ff2f8` the pack exports those values, with the
parcel's $233,538 net taxable for the city, and NAHB's figure as a cost; the game levies the
property tax on the net taxable value until `23b9022e`, and from it on the roll's appraised
value of an apartment a flat, which the pack carries from `eb5da7a`.
A seventh, to urban-land-markets, drafted on 2026-11-06, asks why that price, $146.94 a square
foot, falls below NAHB's construction cost of about $162, about 0.91, if the price holds the
builder's margin and the cost leaves it out. It is answered at the pin `20294f3`: the two
describe different houses, NAHB's sample selling dearer than the houses Census counts; the pack
exports NAHB's own sale price with the lot, $251.34 a square foot, and each line's scope says what
it may be set over. The engine kept its value over cost of 1.3 until the pin `ea7287e`, where the
pack exports NAHB's 2024 value over cost, 1.34, and the engine reads it. From `856023b9` the engine reads DOE's peak
loading around the pack as a labelled default and runs a day shaped by its own trips by hour,
and the draft asks, as its eighth question, for a held load shape and for C57.91's scaling of
the oil time constant.

## Commands

```sh
cargo test --workspace                       # unit tests, loader tests
cargo run --release -p viewer [-- map.toml]  # the starter city, or a map, in a window
cargo run --release -p conformance           # run fixtures; writes conformance/report.md;
                                             # exits 1 if any outcome differs from baseline.toml
cargo run --release -p conformance -- --bless   # accept changed outcomes
cargo run -p pack --bin check-spans          # fail if any cited span is no longer verbatim
cargo run -p pack --bin pack-inspect -- --inference   # list [inference] values in use
cargo run -p conformance --bin engine-state  # each pin, pack counts and outcomes per corpus
mise run engine-checks                       # check-spans, the tonpa pins and conformance, after a re-pin
```

`engine-state` reads the baseline rather than running fixtures. `yidam run engine-state`
commits its output to `.yidam/computed/engine-state.yml` for the engine corpus.

A fixture whose scenario kind or model the engine has not built yet, or whose scenario or
parameter set lacks an input the kind reads, is recorded as `not-runnable`, with the reason,
and held in the baseline like a pass or a fail.

`check-spans` reads each corpus through its own pinned CLI (`<corpus>/.yidam/bin/yidam`).

Each corpus is also a [tonpa](.yidam/.vendor/prelude/guidelines/directories.md) dependency in
`.yidam/tonpa.toml`, a path pinned to the commit its pack came from. `yidam tonpa install`
reads each corpus's `.yidam/corpus/` out of its git objects at that commit into
`.yidam/tonpa/<name>/`, which git ignores, so `yidam check-diff` can ask whether a type the
engine adds under `crates/` is one some corpus names. It never gates.
`.yidam/authorship.yml` leaves `crates/pack` and `crates/conformance` out of that question. A
test holds each `rev` equal to its `pack_commit`. On every re-pin, move it with
`yidam tonpa add ../<corpus>@<pack_commit>`, then run `mise run engine-checks`. That task is
not part of `mise run ci`, because it reads the sibling corpora and a CI checkout has none.

## Layout

| Path | What |
|---|---|
| `corpora.toml` | the corpora, and the pack read from each |
| `docs/corpus-contract.md`, `docs/decisions.md` | the contract; a pointer to the design decisions, which live in `.yidam/corpus/design-decision/` |
| `docs/scenario-kinds.md` | the scenario kinds the harness runs, and what each reads |
| `schema/` | the engine-pack JSON Schema |
| `packs/` | engine packs, copied from each corpus and pinned |
| `gameplay-defaults.toml` | values no corpus supplies, labelled as such |
| `conformance/harness.toml` | harness rules where a fixture states no tolerance or definition |
| `conformance/baseline.toml`, `conformance/report.md` | recorded outcomes; the latest report |
| `starter-city.toml`, `larger-city.toml`, `free-city.toml` | the maps: two grids, and one founded on streets at odd angles; level content, not claims |
| `.yidam/asks/` | draft `[open]` questions for corpora, one directory each, read against a pin |
| `docs/proposals/` | proposals not yet acted on |
| `.yidam/` | the engine corpus: its nodes, sources, decisions and capabilities (below) |
| `AGENTS.md` | instructions and standing rules for agents working here |

## The engine corpus

This repository also keeps a yidam corpus about the engine itself. It asks *what the engine is
built to do, why it is built this way, and how well it reproduces what the corpora claim*. Its
nodes are components, design decisions, contract terms, scenario kinds, corpus bindings,
divergences and engine choices. It holds no claim about cities, and exports nothing to the
engine or to any corpus. The plan is in
[`docs/proposals/engine-corpus.md`](docs/proposals/engine-corpus.md).

Its git history is part of the graph: files under [`.yidam/corpus/`](.yidam/corpus/) are
nodes, [`.yidam/catalog/`](.yidam/catalog/) holds the sources they cite,
[`.yidam/decisions/`](.yidam/decisions/) the choices that shaped it (among them
[the ontology](.yidam/decisions/ontology.yml), and [why `yidam lint`'s orphan-in findings on
design decisions and corpus bindings are left standing](.yidam/decisions/orphan-in.yml)), and
[`.yidam/.vendor/prelude/`](.yidam/.vendor/prelude/) the model it runs on (read-only; start
with its [GLOSSARY.md](.yidam/.vendor/prelude/GLOSSARY.md)). Commits under `.yidam/` use
yidam's closed verb vocabulary; engine code keeps ordinary messages (see
[AGENTS.md](AGENTS.md)). Phases run on `phase/<name>` branches and settle onto `main` with a
merge commit.

### Status

<!-- REGEN: yidam status
Regenerated by: `yidam regen status`
Fields: corpus node count, open questions, catalog entries, claim counts, genesis date.
        Phase counts and index freshness are not here: this block is committed and gated,
        so it holds only what every checkout of the commit agrees on — and a phase ref and
        a built index are both facts about one machine. Ask `yidam phases`,
        `yidam index status`, or `yidam status --format json`, for those.
-->
**368 nodes** · 21 open · 351 sources · claims 2995v / 1188i / 41o · edges 897v / 24i / 0o · genesis 2026-10-18
<!-- /REGEN -->

### Artifacts

<!-- REGEN: yidam vault-status
Regenerated by: `yidam regen`, which runs `yidam vault-status` with every other generator.
Fields: each declared vault, its audience, what it holds, how many catalog artifacts
        route to it, and the index/embeddings/bundle `.yidam/index.lock` records there.
Committed files only — never the local cache and never the network, so the block reads
the same in every clone. `yidam vault status` answers what is on *this* machine, and is
read-only; the hyphenated command is this generator and rewrites this file.
-->
_No vault configured. Artifacts are kept in the local cache and go nowhere else._
<!-- /REGEN -->

### Working on the corpus

```
mise run yidam-build      # install the pinned yidam CLI into .yidam/bin
mise run regen            # refresh every REGEN block; commit the result as `regen:`
mise run ci               # the corpus gate, then cargo fmt, clippy, test and doc
mise run due              # what is owed a look; never a gate
```

To replace or refuse an inherited task, define it in [`mise.overrides.toml`](mise.overrides.toml),
not in `mise.toml`. The yidam release this corpus was vendored from is recorded in
[`.yidam.toml`](.yidam.toml); `mise run yidam-vendor-update` moves to a newer one.

The gate is the table below, generated from the workflow. There is no remote, so the
workflow itself never runs; `mise run ci` is how it is held.

<!-- REGEN: yidam gates
Regenerated by: `yidam regen`, which runs `yidam gates` with every other generator.
Fields: every `run:` step of every job in `.github/workflows/ci.yml`, in the order they
        run, with what switches a job on and which steps report without gating.
Read off the workflow and nothing else, so it cannot disagree with what a push is held
to. A gate added to the workflow appears here on the next `mise run regen`; a table
edited by hand is a stale block, and `regen --check` says so.
-->
Generated from [`.github/workflows/ci.yml`](.github/workflows/ci.yml): 29 steps across 7 jobs, in the order they run. Every row can fail a push unless its notes say otherwise.

| job | step | runs | notes |
|---|---|---|---|
| privacy (private paths stay private) | Is anything declared private? | _a 7-line script_ |  |
| privacy (private paths stay private) | Read the pinned yidam commit | _a 10-line script_ | when `steps.declared.outputs.any == 'true'` |
| privacy (private paths stay private) | Resolve the pin to a release tag | _a 14-line script_ | when `steps.declared.outputs.any == 'true'` |
| privacy (private paths stay private) | Download the released binary | _a 14-line script_ | when `steps.declared.outputs.any == 'true' && steps.release.outputs.tag != ''`; reports, gates nothing |
| privacy (private paths stay private) | Compile the yidam CLI (light build) | _a 3-line script_ | when `steps.declared.outputs.any == 'true' && steps.download.outputs.ok != 'true' && steps.yidam-cache.outputs.cache-hit != 'true'` |
| privacy (private paths stay private) | Say which yidam is answering | `yidam --version` | when `steps.declared.outputs.any == 'true'` |
| privacy (private paths stay private) | Listed paths may not sit in a public repository | _a 6-line script_ | runs `yidam policy gate disclose/at_rest`; when `steps.declared.outputs.any == 'true'` |
| corpus (graph gate) | Read the pinned yidam commit | _a 19-line script_ |  |
| corpus (graph gate) | Resolve the pin to a release tag | _a 14-line script_ |  |
| corpus (graph gate) | Download the released binary | _a 14-line script_ | when `steps.release.outputs.tag != ''`; reports, gates nothing |
| corpus (graph gate) | Compile the yidam CLI (light build) | _a 3-line script_ | when `steps.download.outputs.ok != 'true' && steps.yidam-cache.outputs.cache-hit != 'true'` |
| corpus (graph gate) | Say which yidam is answering | `yidam --version` |  |
| corpus (graph gate) | Report how stale the vendored prelude is | _a 60-line script_ | reports, gates nothing |
| corpus (graph gate) | Install declared dependencies | `yidam tonpa install` | when `hashFiles('.yidam/tonpa.toml') != ''` |
| corpus (graph gate) | graph-check | `yidam gates run graph-check --format github` | runs `yidam graph-check` |
| corpus (graph gate) | lint | `yidam gates run lint --range origin/main..HEAD --format github` | runs `yidam lint --commits` |
| corpus (graph gate) | REGEN blocks are current | `yidam gates run regen` | runs `yidam regen --check` |
| detect layers | check | _a 4-line script_ |  |
| watch (it runs, and it can see) | The ledger says the watch runs and sees | _a 53-line script_ | only when `.github/watch/heartbeats.tsv` exists |
| crates (domain computer) | sudo apt-get update && sudo apt-get install -y pkg-config libudev-dev libx11-dev libxkbcommon-dev libwayland-dev | `sudo apt-get update && sudo apt-get install -y pkg-config libudev-dev libx11-dev libxkbcommon-dev libwayland-dev` | only when `Cargo.toml` exists |
| crates (domain computer) | cargo fmt --all -- --check | `cargo fmt --all -- --check` | only when `Cargo.toml` exists |
| crates (domain computer) | cargo clippy --workspace --all-targets -- -D warnings | `cargo clippy --workspace --all-targets -- -D warnings` | only when `Cargo.toml` exists |
| crates (domain computer) | cargo test --workspace | `cargo test --workspace` | only when `Cargo.toml` exists |
| crates (domain computer) | cargo doc --no-deps --workspace | `cargo doc --no-deps --workspace` | only when `Cargo.toml` exists |
| packages | uv sync --all-extras | `uv sync --all-extras` | only when `packages/pyproject.toml` exists; in `packages/` |
| packages | uv run pytest | `uv run pytest` | only when `packages/pyproject.toml` exists; in `packages/` |
| web | npm ci | `npm ci` | only when `web/package.json` exists; in `web/` |
| web | npm run build --if-present | `npm run build --if-present` | only when `web/package.json` exists; in `web/` |
| web | npm test --if-present | `npm test --if-present` | only when `web/package.json` exists; in `web/` |
<!-- /REGEN -->
