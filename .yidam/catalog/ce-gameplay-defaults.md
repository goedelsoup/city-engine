---
name: city-engine gameplay defaults
description: Values the engine runs on because no corpus supplies one, each labelled as not a corpus claim.
type: document
location:
  - kind: file
    value: gameplay-defaults.toml
---

Read at commit c3b13c3. It holds five entries, micro-idm-parameter-set,
micro-stop-decision-set, micro-lane-change-rules, micro-lane-change-politeness and meso-model,
all standing in for gaps in traffic-design.
Each names its gap kind: open, absent, or selection among exported candidates. The loader (crates/pack/src/defaults.rs) refuses an
entry without `not_a_corpus_claim = true`, a stated gap and a rationale.
The four micro entries' used_by fields say the game loop reads them through
game::MicroDefaults::load and drives the starter city with them; meso-model's says nothing
reads it yet.
At 6fabd52 it holds a sixth entry, meso-vehicle-flow-density, value micro-idm-equilibrium,
gap_kind absent, standing in for a gap in traffic-design: "A cell transmission model needs a
flow–density relation for vehicles. traffic-design exports none for meso: the one vehicle
model it tags meso is the BPR volume-delay function, which gives speed against volume over
capacity and says nothing of density, and it exports no capacity, jam density or wave speed for
a street." Its rationale says the two tiers "share one steady state and the cordon handover's
spawn speed, which is that equilibrium, joins them without a jump", and that "taking them from
a car-following fit at all is the engine's assumption, not a corpus finding". At db5ef7e
meso-model's used_by names sim_core::meso::MesoSim and game::meso_city, which "loads the
starter city on it, beside the game loop".
At 969a262 it holds eight entries. macro-assignment, value user-equilibrium, gap_kind absent,
stands in for a gap in travel-demand: "travel-demand holds route choice, and stochastic user
equilibrium as the assignment that loads it, but as an inference, and its pack exports no
assignment model and no dispersion for a logit route split. traffic-design holds the BPR
volume-delay function that closes the loop, and nothing on how trips choose among routes." Its
rationale says user equilibrium "is the limit of stochastic user equilibrium as perception
errors vanish, so it needs no dispersion the engine would have to invent". macro-movement-capacity,
value meso-curve-for-its-green, gap_kind absent, stands in for a gap in traffic-design: "The
BPR function divides volume by capacity, and traffic-design exports no capacity for a street, a
lane or a signalized movement; the decisions record names HCM node capacity for the macro tier,
and no corpus exports it." Its rationale says "the macro and meso tiers then agree on what a
movement can carry", and that "that BPR applies to a movement rather than a link, and that
capacity scales with green, are the engine's assumptions, not corpus findings". meso-model's
used_by now says game::meso_city loads the starter city on it "as the game loop's meso tier,
under the lens".
At 906fdf8 it adds macro-demand-profile, value dft-nts-2025/all_purposes, gap_kind selection,
standing in for a gap in land-use-activity: it "exports the NTS weekday start-time distribution
with two sets, DfT's NTS 2025 for England, hour by hour from midnight for each of five purposes
and all purposes together, and FHWA's NHTS 2022 for the United States, five bins of three hours
from 06:00 to 22:00 for all purposes, and names neither for the engine's use." Its rationale
says "the game's clock runs through the day, and only the NTS set gives a share for every hour
of it", and that "one country's weekday shape applies to the player's city, and that every
stream follows the same shape, are the engine's assumptions, not corpus findings; the shares
are the pack's".
At a332d8a it adds macro-trip-distribution, value gravity-without-deterrence, gap_kind absent,
standing in for a gap in travel-demand: it "holds destination choice as a choice travellers
make, and how it shifts when a road is taken out of service, but its pack exports no trip
distribution model and no deterrence function; no other corpus exports one." Its rationale says
"each of the city's edge gates sends its trips to every other gate's exit in proportion to what
that gate sends in, so the city's edges stay balanced and nothing the packs do not export is
needed. With no deterrence a near gate draws no more than a far one, and no trip leaves where it
came in. Both are the engine's assumptions, not corpus findings."
At 3b7adb5 it adds entry meso-amber, value micro-stop-decision, corpus traffic-design, gap
absent: "traffic-design exports no lost time and no extension of effective green, and its
yellow change interval node gives the interval's length, not how much of it drivers use." Its
rationale says vehicles "within x_c = v·δ + v²/(2a) of the line when it turns amber go through
and reach it within δ + v/(2a), so a movement stays open that long into the amber, no longer
than the amber", and "That every driver within x_c goes and every driver beyond it stops is the
engine's assumption, as it is for micro; traffic-design holds that drivers at one distance
choose differently, the Type II dilemma zone." macro-movement-capacity's value becomes
meso-curve-while-open, its rationale pricing a movement for "the share of the cycle its line is
open to meso, its green and the amber meso-amber lets a queue leaving at the curve's speed at
capacity use".
At cfc82c9 it adds entry micro-lane-change-for-route, value mobil-safety, corpus
traffic-design, gap absent: "traffic-design's MOBIL node says MOBIL only decides whether to
change lane at once, and puts route-driven and preparatory behaviour outside it; no corpus holds
a rule for a lane change made to reach a turn." Its rationale: "A vehicle off course moves a
lane nearer its turn whenever MOBIL's safety criterion holds, its new follower braking no harder
than b_safe, and it would itself brake no harder than b_safe there, whatever MOBIL's incentive;
it never moves farther off course. One that reaches its lane's end still off course misses its
turn and goes on where its lane leads, and the lens draws it a new route from there." and "The
rule, and the miss, are the engine's assumptions, not corpus findings; b_safe is the pack's."
At 509b7e6 it adds entry meso-start-up, value micro-idm-free-acceleration, corpus
traffic-design, gap absent: "traffic-design exports no start-up lost time and no lost time per
phase, and its IDM sets give acceleration, not the seconds it costs." Its rationale charges a
vehicle "the seconds the IDM set micro-idm-parameter-set names loses accelerating on an empty
road from the speed it leaves at, less those from the speed of the cell it enters: about 3.0 s
from rest, 0.6 s from the curve's capacity speed", and says "That the free-road loss is what a
vehicle in a queue pays is the engine's assumption; IDM's vehicles behind a leader accelerate
less."
At c258df8 the meso-amber rationale adds: "While vehicles that stood queued at the line when it
turned green remain, the speed judged is each one's own on the meso curve's wave of a queue
leaving, at its distance from the line that long into the green, as micro's vehicles behind the
line are still gathering speed when the amber comes; after a short green they are slower, and
fewer go." macro-movement-capacity now prices a movement with "the amber meso-amber lets
vehicles arriving at the curve's speed at capacity use, no less than meso lets a queue still
leaving use". Its value stays micro-stop-decision.
At 5652e4c it adds emission-non-exhaust-pm25-set, value tier-1, corpus
urban-environment-health, gap_kind selection, the first entry for that corpus. Its rationale:
"Tier 2 as exported cannot be run: it has no total-suspended-particulate factor for road wear,
and its tyre and brake speed corrections stop at 40 km/h with nothing above." It adds that the
source term is for passenger cars, every vehicle the engine drives is one, and that the
guidebook's factors apply to the player's city "is the engine's assumption, not a corpus
finding".
At fa5ff8d the rationale of emission-non-exhaust-pm25-set adds: "The corpus holds the road-wear
factor, but its pack leaves it out because the corpus has not settled that it is per
vehicle-kilometre."
At 888ba53 it adds macro-trip-generation-rates, corpus land-use-activity, gap_kind
selection, the first list-valued entry: ceqa-2024/r_210_weekday_daily,
spokane-2025/r_215_weekday_daily, spokane-2025/r_220_weekday_daily,
spokane-2025/r_221_weekday_daily and ceqa-2022/r_130_weekday_daily. Its rationale: "No daily
rate appears in two sets, so no jurisdiction is preferred over another." The peak-hour rates
and LU 210's fitted curve go unused. That ITE's General Urban/Suburban rates apply to the
player's city, that half a site's trip ends leave it, and that its trips start by the
profile's hours, "are the engine's assumptions, not corpus findings".
At bdc6810 the rationale of emission-non-exhaust-pm25-set reads the re-pinned pack: "Tier 2
as exported cannot be run between 40 and 90 km/h, where the game's vehicles drive." It goes on
that the pack exports EF_R per vehicle-kilometre at [inference] and the speed corrections
outside 40 to 90 and 95 km/h with the intercepts between, "but it leaves out the two slopes
between as of unstated unit, so no correction exists at the speeds between."

At commit 9235e97 `macro-demand-profile`'s gap names land-use-activity's ITE vehicle shares,
"all 24 clock hours for LU 210, 215, 220 and 221 in set ite-2022, and none for LU 130", and its
rationale says the game "scales the whole city by one profile", so the shares "cannot replace
it until the game spreads each site's trips by its own land use". `macro-trip-generation-rates`
says "The pack's daily rates for LU 140, 710 and 820 go unused, since the level has no
manufacturing, office or retail site."

At commit 18ae0f8 `emission-non-exhaust-pm25-set`'s rationale begins "Since
urban-environment-health a4a940be, Tier 2 can be run at every speed", and says its V is each
trip's mean speed, "and the engine keeps no trip's mean speed, only distance driven by link; so
Tier 2 waits for the engine to keep one."

At commit 7aa631a `macro-demand-profile` picks "ite-2022", ITE's weekday vehicle shares, and
its rationale says each site's trips "follow its own land use's shares" and that the shares are
used as published, since "the game runs hour by hour and never needs the day to sum to exactly
100". A new entry, `macro-demand-profile-without-ite-shares`, gap kind absent, picks
"dft-nts-2025/all_purposes" for land uses the ITE set has no shares for, LU 130 among them; its
rationale says these "are what the game spread every site's trips by before it took ITE's, so
the parks run as they did".

At commit bdcd655 `emission-non-exhaust-pm25-set` picks "tier-2". Its rationale says micro
"keeps each vehicle's metres and seconds from when it was placed to when it left", that meso's
metres take its mean speed over all its vehicles, "an engine stand-in recorded as its own design
decision", and that the engine holds each correction's line between its flat values.

At commit e1668f6 `macro-work-mode-choice` picks "koppelman-bhat-2006/table-9-3-model-26w", a
selection between travel-demand's two mode-choice models. Its rationale says Model 26W "is the
only one the pack carries whole, all but one coefficient", that running it on the game's
workers "is the engine's assumption, a game's, and no claim that its values transfer", and that
the loop does not split the game's ITE vehicle trips by mode. `koppelman-bhat-2006-model-26w-income-bike`
is unexported, −0.0097 per thousand 1990 dollars at tier inference, quoting its node: "−0.0097,
the printed digits shifted one place, is the likely value, but no source read prints it.
[inference]". At 0d4f750 the loader reads a negative value's minus in a span "as `-` or as `−`,
as corpus nodes write it, and a positive value with no minus before it".

At commit 79cf5ea `macro-person-trip-baseline-occupancy` is 1.035, gap kind selection: "the
model node says the report names no value within it." Its rationale gives "The middle of the
range, since nothing exported favours either end", and says taking the peak hour's range "for a
day's trips is the engine's assumption, as is taking ITE's sites as the baseline for every site
in the city." `macro-shared-ride-3plus-occupancy` is 3, gap kind absent: "no node holds how many
ride in one". Both say "The game loop does not read it."

At d547824 it holds 24 entries. micro-free-start-clear-distance, 60 m, gap_kind unexported,
quotes finding/idm-red-light-start-stop.yml at verified, "One is free when no vehicle is within
60 m ahead throughout it". Its gap says the pack "names the 60 m that makes a start free only in
that value's note", and its rationale that "Without a distance, any vehicle in the run's
lookahead, some 700 m, would make a head led that the finding counts as free."

At 9658a63 meso-start-up is micro-idm-free-start-acceleration: "On an empty road micro's
vehicle is its queue's head and moves off with the set's free-start a, so the loss is reckoned
at that a: about 6.0 s from rest and 1.2 s from the curve's capacity speed on the Lankershim
set." micro-idm-free-acceleration "reckons it at the set's a, about 3.0 s from rest and 0.6 s
from the curve's capacity speed, as the engine did until micro's heads took the free-start a".

At 22f364d it adds entry meso-head-lag, value micro-idm-free-start-head, corpus
traffic-design, gap_kind absent: "traffic-design exports no start-up lost time and no lost
time per phase for an engine to hold a queue back by". The rationale: "On the Lankershim set
the lag is about 0.8 s 3 s into the green, 1.3 s at 8 s and 1.86 s once settled." and "That a
meso queue falls behind as a released micro queue does, whatever its length and arrivals, is
the engine's assumption."

At 9a634cc the file adds meso-giving-way-delay, value adams-lone-driver, corpus
traffic-design, gap_kind open on model/gap-acceptance-queue-delay.yml: "traffic-design holds
Adams' delay, the mean wait of a driver with no one queued ahead for its gap in a random
stream, but its pack does not export it, and the node holds how far such forms hold within a
permissive green as [open]." The rationale: "The cells already hold any queue at Drew's
capacity, so the charge is a lone driver's wait, the node's minimum average delay, not a
queueing delay that would count the queue twice." and "That a lone driver's wait in a random
stream stands for a vehicle's wait in meso, whatever the opposing stream's platoons, is the
engine's assumption."

At a011932 meso-giving-way-delay's rationale adds: "The assignment prices meso's movements,
so with adams-lone-driver it charges each arc that gives way the same wait at the flow the
assignment puts on what it gives way to, over the share of the movement's open time that any of
those is open too, added to its BPR time and not slowed by it". Its value, gap kind and open
node are unchanged.

At ba9e70e a default macro-red-wait, value lone-driver-uniform-arrival, gap kind absent:
"traffic-design exports no model of a driver's delay at a signal". Its rationale: "It is
Webster's uniform delay at no flow, and the lone driver's wait at red as meso-giving-way-delay
charges the lone driver's wait for a gap", and "That a lone driver's wait stands for every
driver's is the engine's assumption, not a corpus finding".

At 0fd3144 five pedestrian defaults. pedestrian-walk-interval, value 7 s, and
pedestrian-clearance-speed, value 1.07 m/s, are gap kind unexported, quoting traffic-design's
walk interval node, "The MUTCD's guidance is at least 7 s. [verified]", and its MUTCD walking
speed node, "at 3.5 ft/s (about 1.07 m/s)", both [verified]. pedestrian-arrivals, value 60,
pedestrian-signal-compliance, value walk-only, and pedestrian-route-choice, value shortest, are
gap kind absent: "traffic-design holds no pedestrian volume the engine could load a generic city
with", it "exports no model of when or where a walker" crosses against the signal, and it
"exports no model of the route a pedestrian takes through a street grid". The arrivals'
rationale: "The rate, its steadiness and the uniform draw of ends are gameplay values, not
claims about how many people walk."

At 8836487 vehicle-yielding-to-walkers, value own-half-or-heading, gap kind open on
traffic-design's maneuver/turn-across-crosswalk.yml: it "exports no model of a vehicle giving way
to a walker at a signalled crossing", the node holding that "how a pedestrian there changes the
choice is [open]", and its driver yielding node "gives yielding rates only at uncontrolled
crossings". The rationale: "Splitting the crossing at the line between the leg's two links
follows the corpus's turning vehicle–pedestrian conflict node, which locates the conflict where
the turning path crosses the crosswalk [inference]", and "Every vehicle yields, at once and
fully: a gameplay rule, not a claim about drivers."

At b85f7a0 micro-lane-change-for-route, value still mobil-safety, adds to its rationale: "A lane
is on course if it leads on to the link its route takes next, onto a lane there that leads on to
the link after, so a vehicle going straight on may take any lane that goes straight on; one that
enters another lane of a link than its route named goes on along its route from there."

At 7751150 a new entry, meso-walker-holds, value none, says: "Meso's vehicles see no walkers: a
vehicle is held for one on the lens and not off it. `live-crossings`, offered for a trial and not
the game's, has the lens send meso each crossing half's in-use flag as the walkers set it", and
"Being a flow, meso holds the whole movement at once, where micro lets go a vehicle that can no
longer stop. Above the lens's speed there are no walkers, and meso holds nothing."

At 2c2cc0e meso-walker-holds is live-crossings, whose rationale now says "so a vehicle is held for
a walker off the lens as on it", that "The assignment prices no walker", and that "`none`, meso's
vehicles seeing no walkers as until this default, is offered for a trial and is not the game's."

At 915d272 it adds entry micro-let-in, value hold-back, corpus traffic-design, gap_kind absent:
"traffic-design's MOBIL node puts route-driven and preparatory behaviour outside MOBIL, and no
corpus holds a rule for letting a driver in." Its rationale says "The nearest vehicle in the lane
refused, wholly behind the refused vehicle's rear, holds back from that rear as it would from a
leader, or stands if it stands, while it would brake no harder than b_safe for it", that "Letting
in at all, and how, are the engine's assumptions, not corpus findings; b_safe is the pack's", and
that "`none`, no vehicle letting another in as until this default, is offered for a trial and is
not the game's." It is used by "binding::game_let_in, which takes hold-back or none and refuses
any other value, through game::MicroDefaults::load".

At 30b8e38 it adds entry micro-fall-in, value fall-in, corpus traffic-design, gap_kind absent:
"traffic-design's MOBIL node puts route-driven and preparatory behaviour outside MOBIL, and no
corpus holds a rule for a driver dropping back to merge." Its rationale says "A vehicle off
course, kept from the lane nearer its turn by MOBIL's safety criterion, follows that lane's
rearmost vehicle ahead of its rear as it would a leader, braking no harder than b_safe, while it
can still stop behind it", that "Falling in at all, and how, are the engine's assumptions, not
corpus findings; b_safe is the pack's", and that "`none`, no vehicle falling in as until this
default, is offered for a trial and is not the game's." It is used by "binding::game_fall_in,
which takes fall-in or none and refuses any other value, through game::MicroDefaults::load".

At 2b0ea1b three entries give the game heavy vehicles. fleet-heavy-share-land-use-130, 20%, fills
an absent gap in land-use-activity: its pack gives "an industrial park's (land use 130) vehicle
trips and their start times, and no share of them made by heavy vehicles". The rationale says a
trip's heavy share is "the larger of its two gates' shares of trip ends at land use 130", and that
20% is "the only heavy share in any pack, traffic-design's on-ramp scenario's", which "is of a
freeway's traffic and was chosen for a run, so it is borrowed as a round figure, not read as a fact
about industrial parks." fleet-heavy-length, 12 m, and fleet-heavy-desired-speed-ratio, 0.667, fill
absent gaps in traffic-design from the same scenario's truck length and its 80 against 120 km/h,
a heavy vehicle otherwise driving by the game's car set; "The ratio, not the freeway speeds, is
what carries over; carrying it over is the engine's assumption."

At b5cc072 six pavement entries stand in for civic-infrastructure. pavement-esal-per-heavy-vehicle,
1, and pavement-esal-per-car, 0, fill absent gaps: load-condition/traffic-loading-esal.yml
holds at [inference] that heavy vehicles dominate and cars bring almost nothing, with no figure; the
first is "a round figure for the game, not a claim about trucks", the second reads "the corpus's
\"almost nothing\" as none". pavement-structural-number, 4.61, and
pavement-subgrade-resilient-modulus-psi, 7500 with no unit since the engine schema lacks psi, are
borrowed from the equation's worked example. pavement-reliability-z-r, 0, is "the mean: a street
wears as the equation expects on average, not as a cautious design assumes", and
pavement-terminal-serviceability, 2.5, is "the fall of 1.7 that the equation's worked example in
civic-infrastructure designs for" below the reference initial 4.2.

At e51a1bd fleet-heavy-share-land-use-130, pavement-esal-per-heavy-vehicle and
pavement-esal-per-car are deleted, the corpora having filled their gaps. A new entry,
pavement-esal-heavy-factor, "nhi-05-037-main-highway-2006/tf_class_9", fills a selection gap:
civic-infrastructure "exports 35 truck factors ... in seven sets under its design-ESAL model ...
and prefers none". Its rationale says NHI-05-037 "is the source of the AASHTO 1993 set the game's
streets wear by, and its set is the one that gives both a light vehicle's factor (0.0008) and
every FHWA truck class's", that class 9 "is the commonest truck class", and that "The game's
heavy vehicle is 12 m long, nearer a single-unit truck than a tractor-semitrailer, so taking
class 9's factor for it is the engine's reading."

At f08e97f pavement-structural-number, the worked example's 4.61, is deleted. Two entries
replace it, both with gap_kind absent. pavement-design-period-years is 20, unit yr, its gap
reading "civic-infrastructure's design-ESAL model (model/design-esal-accumulation.yml)
accumulates a pavement's ESALs over a design period Y and exports no value for it", and its
rationale calling 20 "a round design period for a flexible pavement, chosen for the game and not
read as a standard". pavement-design-growth-factor is 1.0, "no growth: the starter city's demand
does not change from day to day, so a street is designed for the traffic it has". The subgrade's
rationale no longer says it is borrowed with the structural number.

At c3c37e8 two entries join. pavement-hers-functional-class is "urban_collector", a selection,
its gap reading that the HERS rule "exports its urban deficiency and reconstruction levels by
functional class" and "the starter city's streets have no functional class", its rationale
that the city "is a grid of short blocks with no through route, nearer a collector than an
arterial". pavement-improvement-period-years is 1, absent, as the rule "exports no period's
length"; its rationale says that without HERS's overlay thicknesses "an improvement restores
serviceability only and leaves the structural number as it was".

At f609ea7 two entries join. pavement-arterial-class is "urban_minor_arterial", a selection,
its gap that the street right-of-way node "gives the functional hierarchy ... with no traffic
volume that places a street in a class", its rationale that "the starter city has no through
route a principal arterial would be, and a minor arterial is the class next above a
collector". pavement-arterial-share is 0.3333, absent, as civic-infrastructure "gives no
traffic volume, share of mileage or other rule that places a street in a functional class";
its rationale says a third "is a round share that leaves most streets collectors, and is not a
mileage share from any source". pavement-hers-functional-class now covers "every street not
classed an arterial".

At 6c749e3 three entries join for civic-infrastructure's Shamir and Howard model.
water-main-initial-break-rate is 0.02 1/(km*yr), absent, as the model "exports the growth
coefficient a as an observed range and no break rate λ(t0) at the reference year"; its
rationale calls it "a round small rate for a new main" and "not a figure from any source", and
says "the model is run past any span it was fitted on". water-main-break-coefficient-draw is
"uniform", a selection, as the range comes "with no distribution over it and no value by
material, diameter or soil". water-main-age-at-founding is 0 yr, absent: "Every main is laid
new when the city is founded, as every street's pavement is built new".

At f039593 two entries join for civic-infrastructure. transformer-load-per-unit is 0.85 of
rating, open, naming load-condition/distribution-transformer-peak-load.yml, whose
representative peak loading is held [open]; its rationale calls 0.85 "DOE's assumed median
peak, taken as a load held all day" and says it "ages insulation faster than a daily cycle
peaking at 0.85 would". transformer-loss-ratio-draw is "uniform", a selection, as R comes "with
no distribution over it and no value by rating".

At 8640f3d two entries join for traffic-design. webster-green-split is "proportional", absent: the
pack exports Webster's cycle rule only, with no split rule, lost time or saturation flows, so
the engine reckons lost time from the meso clock and saturation flow from the meso curve, and
the shared arrow takes the larger left ratio. webster-design-flows is
"critical-hour-busiest-approach", a selection: the hour whose critical ratios sum highest, each
phase its busiest approach at any junction, every junction one plan all day, from the flows the
level's own plan routes, without iterating.

At 1d29459 two entries join for traffic-design. midblock-crossing-wait is "adams-lone-walker",
absent: the pack exports the HCM's critical gap and no delay, its node saying the HCM computes
delay from the gap and the flow by a formula it did not read. A walker arriving at random waits
Adams' delay at the critical gap in the traffic over every lane it crosses, every block given a
crossing across the street's full width with no refuge, in its routed two-way flow.
midblock-crossing-speed is "pedestrian-clearance-speed", a selection: the HCM's Sp is not
exported; the engine walks the gap at the speed it times its signalled crossings' clearance by,
the slower of the two speeds the node names.

At 977a300 three entries join for traffic-design. ttc-interaction-strength is 1.5 m², unexported:
the pack carries the time-to-collision law's radius, τ0 and preferred speeds but not k, whose
parameter node gives the authors' 1.5 "in arbitrary units"; the engine reads the energy per unit
mass, so k carries m², and giving it a unit is the engine's doing. ttc-driving-relaxation is
"social-force/2000-body-force", a selection: the node's driving force follows Helbing, Farkas and
Vicsek 2000 and no relaxation time is exported for it, so the engine takes the τ of the social
force set from that paper. ttc-push-cap is "drive-from-rest", absent: the node says nothing of
what bounds the push, which grows without bound as τ falls to zero or discs graze; each pair's
push is capped at a walker's drive from rest at the mean preferred speed, and overlapping discs
push nothing.

At cece9b5 seven entries join for land-use-activity. nchrp-684-pm-peak-rates is a selection,
office=san-mateo-2025/r_710_weekday_pm_peak, retail=palm-beach-county-2022/r_820_weekday_pm_peak
and residential=spokane-2025/r_221_weekday_pm_peak: the node starts from single-use ITE trips and
names 710 and 820 as its validation's codes, and the pack names no rate for the method; 221 is
taken for flats in a mixed-use development, and the pack has no PM rate for restaurant, cinema or
hotel. ite-710-pm-entering-share is 17% and ite-221-pm-entering-share 61%, both unexported from
their trip-generation-rate nodes at [verified]. ite-820-pm-entering-share is 50%, open, as the
820 node holds the directional split open. nchrp-684-use-cap is scale-pro-rata, absent: the node
says the report caps a use's total at 100% and not how. nchrp-684-proximity-form is
lower-line-clamped, absent: the pack gives lines and the distances where each starts and stops,
and no rule for the factor at any distance. nchrp-684-trip-basis is vehicle-trips, absent: the
pack carries no occupancy or mode shares for the method, and one conversion for every use leaves
each balance and so the share unchanged.

At c4fcc11c the file gains ciccone-hall-elasticity, gamma, a selection for urban-land-markets:
the pack exports γ, the relation's own elasticity county by county, and θ, the one estimated on
the density index summed to a state, and the node does not say which a model summing the
relation over its own zones should use. The game takes γ, as it sums zone by zone and has no
capital for θ's capital response to act on.

At 95a501bc macro-trip-generation-rates gains tustin-2023/r_710_weekday_daily for LU 710 and
palm-beach-county-2022/r_820_weekday_daily for LU 820, the rates the starter city's block
offices and shopping centre run on, leaving LU 140 alone unused. The fallback profile
macro-demand-profile-without-ite-shares now covers 710 and 820 as well as 130, its rationale
calling the NTS all-purposes shape a gameplay stand-in for an office's or a shop's day.

At 20cc0ca7 the file gains nine entries for urban-land-markets, from Ahlfeldt, Redding, Sturm
and Wolf's quantitative city. Six are unexported, arsw-epsilon 7.7143, arsw-nu 0.0987 a minute,
arsw-lambda 0.0657, arsw-delta 0.3594 a minute, arsw-eta 0.1444 and arsw-rho 0.7376 a minute,
each the pooled efficient GMM estimate a parameter node gives as verified, quoted verbatim. Each
rationale calls running a Berlin estimate in the engine's city the engine's doing, as the model
node holds open whether the spillover parameters hold elsewhere. Three are absent,
arsw-production-floor-share 0.2, arsw-housing-floor-share 0.25 and arsw-building-land-share
0.25, the shares the paper chose, which the corpus records only in a finding's untagged
conditions; the engine takes them as the estimates were fitted with them. At 3de1afac the six
gaps say why no pack carries the model: it came into the corpus at aa15e40, after the pack's
ea0ecdb4, and the corpus has not built its pack since, so the spans are held to the nodes on its
main.

At 13481686 five entries serve the residual land value pro forma, none of which
urban-land-markets' pack carries. pro-forma-developer-profit, 20%, is unexported, quoting the
node's verified band of 15–20% of gross development value; its rationale says taking the upper end is the
engine's choice, as the node gives no central value. pro-forma-value-over-cost 1.3, -finance-rate
0.06 a year and -build-period 2 years are open, naming the GDV, finance rate and build period
nodes; the first's gap says the quantitative city prices floor only against the mean, so the
engine needs the mean's value over cost, and its rationale that 1.3 is chosen so building pays on
the dearer blocks and not the cheaper. pro-forma-professional-fees, 10% of cost, is absent: no
node gives fees.

At 957d95fc development-step, 10%, is absent for urban-land-markets. Its gap says the pro
forma says whether development proceeds and not how much, and the supply response nodes answer
for a metro over decades; its rationale says a round adds a tenth, rounded up, to each use on a
block where new floor of its kind pays, prices are solved again before the next, no existing-use
value or premium is weighed, and a round is a player's action, not a period of time.

At 469de33c the nine arsw-* entries give way to arsw-set, a selection of the pooled set from
the three the pack exports. pro-forma-developer-profit, 20%, and pro-forma-professional-fees,
10%, become selections within the bands the pack exports, the first at its upper end and the
second at the straightforward-site end. development-step's gap becomes open, naming the pro
forma model node, which holds open how fast a block adds floor; its rationale says no
existing-use value, which the corpus holds open, and so no premium is weighed.

At 497a426d macro-red-wait's gap kind becomes selection: its gap says traffic-design exports the
HCM 2000 control delay with a set for each of six arrival types and names none for an
assignment, and that its model node holds the uniform term at no flow to be r²/2C, a lone
vehicle's mean wait at a random arrival, with the incremental term none. Its rationale charges
that limit for arrival type 3, the type the node says to assume for uncoordinated lane groups,
charges a permissive left turn open on its arrow for each of its reds, which the HCM's one
effective green does not cover, and still leaves a queue's growth with flow to BPR, calling
taking the limit at no flow for every flow the engine's choice.

Read at commit eec5f15. The transformer-load-per-unit rationale now says the oil time constant,
which the pack exports only as an observed range of 181 to 332 minutes, never enters, as the
game's steady load leaves each rise at its ultimate value.

Read at commit e63e012. A new entry, micro-give-way-at-b-safe, value b-safe with none offered
for a trial, says no corpus holds how hard a turning driver brakes to give way. Its rationale
gives the engine's evidence: a left turner changing lanes late at 17.9 m/s crossed 0.70 s ahead
of the oncoming flow; with letting in and falling in over 60 minutes on four seeds the trial
cut conflicts under 1 s from 0.75 to 0.25 a run, left missed turns at about 181, added some 1.8%
to the time a vehicle spends in the city and raised the hardest braking from 38.9 to 64.4
m/s²; the game's least post-encroachment time over 20 minutes rose from 1.10 s to 1.25 s.

Read at commit ecdce13. macro-red-wait's value is now hcm-control-delay, the control delay at
each movement's flow, with lone-driver-uniform-arrival offered. Its gap holds I for metered
arrivals open on the model node, and its rationale takes I 1.0 for an isolated signal as a
selection, k and T from the arrival-type-3 set, no initial queue, and the uniform term over
several reds as the lone driver's wait over 1 − min(1, X)·g/C.

Read at commit f1004db. A new entry, macro-pedestrian-turns, value hcm-2000 with none offered,
selects HCM 2000's adjustment for the macro. Its gap says the procedure works on lane groups and
a crossing's pedestrian flow and green, which the engine must supply, and its rationale takes
each movement as its own lane group of turners, the walkers by the route rule, the walked time
as the walk interval and the crossing's clearance, and a movement that gives way as an opposed
left with no protected-queue time; micro and meso do not read it.

Read at commit 7f376ce. Two entries are new. arsw-travel-time, value mode-share with walking
offered, quotes the model node's travel time as the fastest connection weighted with car times
by mode share, and weights the walk and the busiest hour's drive between blocks by NCHRP 758's
baseline, which gives transit and walking and biking no share. arsw-own-block-time, 0 s, an
open gap on the model node, keeps a block's own density undiscounted and its own commute free.

Read at commit acb956cb. One entry is new. heat-commutes-a-week, 10 with unit 1, a gap of kind
absent against urban-environment-health, says WHO HEAT's walking benefit is stated per minutes
walked a week and no bound corpus counts the commutes a worker makes in a week, and takes ten
one-way commutes, to work and back on five weekdays, every worker the same. It is used by
binding::game_heat_commutes through game::HeatDefaults::load, which the commute health probe
runs.

At 9610c6f2 street-cost-urban-area-size picks the small urban column of HERS-ST's lifecycle
costs, which give each by urban area size with no population bounds for the three. The
starter city's nine blocks hold 11,760 dwellings, read as a town and not an
urbanized area. It is used by binding::game_street_costs through game::StreetCostDefaults::load.

At 49916516 three entries renew the water mains. water-main-replacement-break-rate replaces a
main when it would break once a kilometre a year, fifty times the rate it is laid at, by one
wearing as it did from new; the pack exports no replacement rule, and Shamir and Howard's
optimal replacement time and the repair cost it needs are not held. water-main-replacement-cost
picks Fort Worth's 2023 replacement estimate, the one given a foot by diameter at verified,
Lubbock's being scoped as new main and Philadelphia's 2018 figures having no stated scope.
water-main-replacement-cost-key takes the 6–8 in band for a distribution main under a block, the
engine's reading, not a sizing. All three are used by binding::game_main_renewal through
game::MainRenewalDefaults::load.

At 0587bc6f three entries bill the water. water-meter-size takes the 5/8" x 3/4" meter, a
selection among Fort Worth's service charges by meter size, the engine's reading and not a
sizing. water-use-per-account, of kind unexported, gives every account 10.09 CCF a month,
reading the volume rate node's span "Billed residential average 10.09 CCF a month over the last
three years (p. 9) [verified]." around the pack, which names it only in the line's scope.
water-accounts-per-dwelling, of kind absent, gives each dwelling one account, as the rates and
the use are per account and no node says how many a dwelling has. All three are used by
binding::game_water_charge through game::WaterChargeDefaults::load.

At 978ac358 street-cost-urban-area-size's rationale says the starter city's nine blocks hold
1,560 dwellings and the sites beyond its gates 10,200 more; the 11,760 it gave at 9610c6f2 added
the two.

At 2d12652a property-tax-base, of kind selection, names urban-land-markets' line "Fort Worth
single-family average net taxable value for the city, 2025 roll". Its gap says the pack gives
the single-family average's market and net taxable values a dwelling and no value for a flat,
while the starter city's dwellings are flats, land use 221; its rationale taxes every dwelling
on that net taxable value as the engine's reading, not a claim that a flat is worth a house, at
1,570.54 2024 dollars a dwelling a year. It is used by binding::game_property_tax through
game::PropertyTaxDefaults::load.

At 90d820bc pro-forma-value-over-cost's gap says urban-land-markets holds the standing of both
the gross development value and the construction cost open, and that its pack exports one
sample's pair, NAHB's 2024 sale price with the lot, 251.34 USD2024/ft^2, and its construction
cost, 162 USD2024/ft^2, both at inference, and not the ratio. Its rationale says the pair gives
about 1.55, which is not taken, being a national reading among houses that were built and not
a city's mean, and that on the starter city growth never stops from 1.5 without a permit. The
value stays 1.3.

At 8ebc9e8c the file gains asphalt-albedo-aged-years, 7, unexported, quoting the asphalt pavement
albedo node's "it may reach 20% after seven years", as the pack names the seven years only in a
parameter's name; and asphalt-albedo-course, linear, absent, a straight line from the initial
reflectance to the seven-year one, held after, and new asphalt at each resurfacing or
reconstruction. The loader now takes a whole number from one to twelve written out as a word in
an unexported span, as the node writes seven; a test in the pack crate holds that seven quotes
7, and that seventy, 7.5 and -7 are not quoted.

At bc153b57 the file gains twelve entries for the game's mode split, each not a corpus claim:
macro-traveller-income, 40000; macro-traveller-vehicles-per-worker, 1; macro-work-zone-cbd,
false; macro-work-zone-employment-density, 24, open, naming the bike density node; macro-car-cost-per-km,
0.10; macro-drive-alone-out-of-vehicle, 2 min; macro-shared-ride-2-extra-time, 5 min;
macro-shared-ride-2-out-of-vehicle, 4 min; macro-shared-ride-3plus-extra-time, 10 min;
macro-shared-ride-3plus-out-of-vehicle, 6 min; macro-bike-speed, 15 km/h; and
macro-mode-split-car-time, free-flow, the quickest route on empty streets with no congestion
fed back. All but the density are absent, each the commute probes' figure carried into play.
macro-work-mode-choice's rationale now says the loop splits each trip's light vehicles and that
splitting every purpose by a work model is the engine's assumption, and the two occupancy
entries say the loop reads them.

At 2d663293 macro-mode-split-car-time keeps free-flow, and its rationale adds that the congested
split probe moves the busiest hour from 3753 to 3752 vehicles an hour, as the streets run only
4.3% slower than empty and most of a trip's time is beyond the gates.

At cd4536ac it adds cordon-charge-days-a-year, value 250, gap_kind absent, standing in for
travel-demand: "travel-demand exports the Stockholm and London charges' effects on traffic across
their cordons, with a sign and no magnitude, and no node holds on how many days a year a charge is
levied." Its rationale gives "250 days, about a year's weekdays, as the game's trips are ITE's
weekday rates and every day the charge is levied is one such day", and says it is "a gameplay
value, not a claim about any charge". Its used_by names binding::game_cordon_days, through
game::CordonDefaults::load, for game::Game::cordon_takings and the budget's cordon charge line.

At 6ff5294b a new entry, transformer-load-share, has the value "founding-trip-ends", gap_kind
absent, corpus civic-infrastructure. Its gap says the pack "exports no load on a transformer and
nothing by which a block's homes or floor would load one: no demand per dwelling or per square
metre, no count of what one unit serves, and no rule for sizing a unit." Its rationale says a unit
"is rated, as the city is founded, to carry transformer-load-per-unit for the weekday vehicle trips
ITE's rates then start and end on that block's two links", that "development that adds trips to a
block loads the transformers on its kerbs and no others", that "A street that meets a gate serves
no block and carries nothing", and that both readings "are the engine's stand-ins, not claims from
any source". transformer-load-per-unit's rationale now says every transformer serving any trip
ends "is rated to carry a steady 0.85 of its rating, day and night, as the city is founded".
At 918831c9 the file gains pavement-design-load, value founding-esals, gap_kind absent, a
gameplay default and not a corpus claim. Its gap says civic-infrastructure's design-ESAL model
"exports no rule for which year's traffic a city street is designed for or when it is designed
again". Its rationale says "Each street's pavement is designed once, for the weekday ESALs it
carries as the city is founded, and then carries the ESALs its traffic brings now", that "the
street budget pays for that", that "a street keeps its class as the city grows", and that "That
a street is not designed again as its land grows is the engine's stand-in, not a claim from any
source". pavement-design-growth-factor's rationale now says a street "is designed for the traffic
it has as the city is founded; pavement-design-load carries growth from development onto it."
At aefe17e3 the file gains regional-growth, value 2 %, gap_kind absent, corpus
urban-land-markets, a gameplay default and not a corpus claim. Its gap says urban-land-markets'
quantitative city model "lets population move freely between the city and the wider economy at a
reservation utility, which the engine's development does not take, as the open city's
development never stops", and that "No corpus says how many workers the wider economy sends a
city, or how its draw on them changes, from one round of development to the next." Its rationale
says "A round of development first adds a fiftieth to the city's workers against those it was
founded with, then prices its blocks with the city holding them", that "new floor that lowers a
block's price stops it, every round", and that "The rate is a gameplay value, and a round is a
player's action, not a period of time." It is read by binding::game_regional_growth.

At 64f8f25d it gains four values for road noise at the façade. lden-evening-penalty, 5 dB, and
lden-night-penalty, 10 dB, are unexported, read from urban-environment-health's exposure node
road-traffic-noise-lden with the span "with a 5 dB penalty added to the evening and 10 dB to the
night", tier verified. road-noise-ihd-threshold, 54 dB, is unexported, read from the pathway node
road-noise-ischaemic-heart-disease with the span "The curve suggests a threshold at 54 dB",
tier verified. lden-hours, the day from 07:00, the evening from 19:00 and the night from 23:00,
is absent: the exposure node names the penalties but no hours. They are read by
binding::game_lden and binding::game_road_noise_ihd.

At d00a9875 it gains speed-limit-share, 40%, absent: traffic-design's speed choice node holds
that a cut in the signed limit lowered mean speed by 1.34 mph in Edinburgh, from 23.63 mph, and
from 28.5 to 25.1 mph on 38 Welsh main roads, but no node says how a chosen speed follows a
limit set below it. Its rationale reads Wales as 3.4 mph of an 8.5 mph excess and Edinburgh as
1.34 mph of 3.63 mph, 37%. It is read by binding::game_speed_limit and
binding::game_micro_idm_under.

At b4ededbb it gains two entries for the streets the player builds. street-build-cost-stand-in
is reconstruction, absent: civic-infrastructure's HERS-ST lifecycle costs price resurfacing and
reconstructing a lane-mile of an urban street that is there, and its pack holds no cost for
building a street where there was none. Its rationale holds reconstruction "a floor under what
building one costs rather than an estimate of it". street-construction-days is 1 d, absent: the
pack says nothing of how long building a street takes, and a day is "the shortest wait that
shows the works at every hour". Both are read by game::StreetBuildingDefaults::load.

At 98f6bd36 it gains ledger-years-per-game-day, 1 yr, absent: civic-infrastructure's pack prices
a year of each budget line and "says nothing of how a game's clock should run against a budget
year". Its rationale books "a year of every line of its budget over a game day", as a street's
works take a day, and holds that "It says nothing of how fast a real city's money moves." It is
read by game::LedgerDefaults::load.

At 08374a15 it gains levy-dwelling-value, a selection on urban-land-markets naming "Fort Worth
single-family average market value, 2025 roll". Its gap holds that urban-land-markets' pack
"gives no cost of building a dwelling", and its rationale that building a dwelling selling at the
founded city's mean "costs that over the pro forma's value over cost, 305,370 over 1.3, or 234,900
2024 dollars, so a levy is in the same price year as the property tax", and that "It is the
engine's reading, not a claim that a flat costs what a house does." It is read by
game::LevyDefaults::load.

At fa6ee81a, its rationale reworded at f717c4d5, the entry ledger-price-index
gives "price-index/bls-cpi-u-us-city-average-annual-average.yml" from civic-infrastructure, gap
kind selection. Its gap holds that the pack exports "BLS's CPI-U for 1990 to 2025 and ENR's
20-city Construction Cost Index for 1990 to 2022, and carries no line by either". Its rationale
holds that "CPI-U is the only exported series that prints every one of those years, so it alone
can carry them all into one year's dollars, the last it prints, 2025", that "ENR's index ends at
2022 and cannot reach the takings", that "civic-infrastructure holds that CPI-U prices what urban
households buy, not what a utility or a city buys, and names a construction series for each
cost, FHWA's own re-estimate for streets and ENR's index for mains", so that carrying the street
and main costs by CPI-U "is a second-best the engine takes for want of a construction series
reaching the takings' years", and that "the combined balance is the game's reckoning, labelled as
such, not a corpus figure". It is read by binding::game_ledger_index, through
game::PriceCarry::load.

At cb3d8769 the entry ledger-borrowing-rate gives 0.04 in 1/yr from civic-infrastructure, gap
kind absent. Its gap holds that the pack "holds no rate at which a city borrows" and notes "a debt
service share of the Fort Worth rate, $0.1475 of $0.6725, and no interest rate", the pro forma's
finance rate being "a developer's, not a city's". Its rationale holds that the city "pays 4% a
budget year" on what its accounts carried into 2025 dollars fall short of nothing, that "the rate
stands for a real one", and that 4% is "a round figure chosen to make a build's payback visibly
longer, not a reading of any bond market". The entry ledger-debt-limit-years gives 3 in yr, gap
kind absent, its gap that the pack "holds no limit on what a city may owe". Its rationale holds
that a build is refused that would leave the city "owing more than three budget years of its
takings, carried into 2025 dollars", so the founded city can "build the ring, carried at 8,797.7
thousand, from an empty ledger, but no second ring before paying the first down", that "Running
costs are never refused", and that "It is no statutory limit." Both are read by
game::BorrowingDefaults::load.

At ef6c1c99 the file drops asphalt-albedo-aged-years, whose seven years urban-environment-health's pack
now exports, and emission-non-exhaust-pm25-set, whose tier the pack's tier-1 context now names.

At 8f81dc03 the file drops micro-free-start-clear-distance, whose 60 m traffic-design's pack now
exports, and turns pedestrian-walk-interval into a selection naming walk_minimum, 7 s, of the
pack's two MUTCD walks. macro-movement-capacity becomes a selection beside HCM 2000's lane-group
capacity, kept on the meso curve. The gaps of pedestrian-clearance-speed, micro-idm-parameter-set,
meso-start-up, meso-head-lag, meso-giving-way-delay and webster-green-split are rewritten
against the pack's new models and values, which none of them takes.

At e26546b9 the file drops koppelman-bhat-2006-model-26w-income-bike, whose -0.0097 travel-demand's
pack now exports at verified, and adds koppelman-bhat-2006-model-26w-employment-density, an open
entry holding the five density terms' node values, 0.0014, 0.0014, 0.0023, 0.0015 and 0.0023, in
the unit the pack gave them before, which the pack at dc95d96f omits while their nodes hold the
unit open.

At 92ad336c the file drops ite-710-pm-entering-share, ite-820-pm-entering-share and
ite-221-pm-entering-share, which land-use-activity's pack at 5ed7e3a5 now gives as 17%, 48% and
61%. macro-demand-profile names LU 110, 140, 210, 215, 220, 221, 710 and 820 as having ITE's
hourly shares, and macro-demand-profile-without-ite-shares now stands for LU 130 alone, whose
shape the pack still does not give; it notes that 110 and 140 shapes exist and no mix of them is
given.

At 6864e01c pavement-terminal-serviceability, pavement-reliability-z-r and
pavement-design-period-years become selections against civic-infrastructure's pack at 451e3caa:
p_t_major_highway, 2.5; z_r_reliability_50, 0; and y_initial_service_life_flexible, 15 years,
in place of the 20 the entry gave as the engine's own round figure. Taking a major highway's p_t
for every street and a design for the initial service life rather than an analysis period are
recorded as the engine's choices.

At 93a6e37c, against urban-land-markets' pack at 6fd9d823, five entries keep their values and say
what the corpus now holds beside them. pro-forma-finance-rate cites NAHB's AD&C contract rates of
7.0 to 8.1% plus about one point and the node's inference that 6% is below the cost of builders'
debt; pro-forma-build-period cites the Census Survey of Construction's 7.4 months for one-unit
buildings and 19.1 for buildings of 20 or more units, and the inference that two years exceeds
every type's construction time; development-step cites the VOA's £600,000 a hectare for industrial
land outside London and £23,000 for agricultural, with the landowner's premium held open; arsw-set
records the authors' own taking of the pooled set; and arsw-own-block-time records that the
estimates leave a block's own density out of the spillover sums, which the engine does not yet do.

At 9ab98070 gameplay-defaults.toml gains arsw-own-block-spillover, value out, gap kind open on
urban-land-markets' model node for the quantitative city. Its gap reads "From 6fd9d823 urban-
land-markets' model node for the quantitative city holds that its estimates leave a block's own
density out of the productivity and amenity spillover sums, and infers that counting it at full
weight is not the specification estimated; whether the counterfactuals put the own block back it
holds open." Its rationale takes out as the specification the node says was estimated, offers in
for a trial, and says a city whose only blocks to work in have no workers around them is
refused. arsw-own-block-time keeps its value of 0 s and now serves the commute within a block
alone at the defaults.

At 3503c53a asphalt-albedo-course's gap quotes the epa-2012 set's context, that no course is held,
and its rationale takes the restart on a resurfacing from that context, leaving a reconstruction's
restart the engine's. lden-hours becomes unexported, naming exposure/road-traffic-noise-lden.yml
and quoting "The day is 12 hours, the evening 4 and the night 8, by default 07.00 to 19.00, 19.00
to 23.00 and 23.00 to 07.00 local time" at verified; its value, [7, 19, 23], is unchanged. The
loader (crates/pack/src/defaults.rs) now reads a number in a span by value, so 07.00 states 7, and
requires each element of an array value to be stated.

At 5a50200c five land-use-activity gaps are rewritten and no value changes.
macro-demand-profile adds LU 945 to the set's uses. macro-demand-profile-without-ite-shares says
the corpus holds that no blend of 110 and 140 fits LU 130, and its rationale no longer waits on a
park's mix. macro-trip-generation-rates says no set is preferred and pre-2020 rates may
over-predict. macro-person-trip-baseline-occupancy says no point in 1.02 to 1.05 is named.
nchrp-684-use-cap quotes step 4a, and its rationale says that scaling a use's shares before
balancing departs from step 4a, which caps the balanced trips, and captures no more than it.

At ff669afd street-build-cost-stand-in's gap names the pack's added-lane, re-alignment and
new-alignment lines and their scope, "not the cost of a road where none was", and says the pack
names none for the engine's use; its rationale adds that re-alignment is scoped as not this cost
either. ledger-price-index's gap says FHWA's 2016 re-estimate is exported for five urban classes
beside the 2002 lines, carrying no line between years. No value changes.

At 33d6ecd2 meso-model is retired: traffic-design exports the cell transmission model the meso
tier runs. Two entries record where the tier departs from it, both absent: meso-merge-shares,
in-proportion-to-offers, since Eq. 7b gives no p_k, and meso-lane-group-diverge,
lane-group-share, since Eq. 9b holds a whole cell and nothing of lane groups. Four gaps follow the
pack: meso-vehicle-flow-density names the trapezoid and δ 0.25 and the v, q_max and k_j no corpus
gives; micro-lane-change-rules says v_crit is exported, as the preprint's example;
micro-give-way-at-b-safe says the simulator's junction rule is held in prose and not exported;
meso-amber says the cell transmission model charges no lost time. No value changes.

At 5d50eabf six travel-demand entries are retired, their values now read from Model 26W's
estimation sample: macro-drive-alone-out-of-vehicle (2 min, now 3.0),
macro-shared-ride-2-out-of-vehicle (4, now 3.0), macro-shared-ride-3plus-out-of-vehicle (6, now
3.0), macro-shared-ride-2-extra-time (5, now 5.0), macro-shared-ride-3plus-extra-time (10, now
7.0) and macro-bike-speed (15 km/h, now 15.0). macro-shared-ride-3plus-occupancy becomes a
selection of the set's sample_sr3_cost_occupancy, 3.5 where it was 3, the cost occupancy picked
over the recorded 3.9. The gaps of macro-traveller-income, macro-traveller-vehicles-per-worker
and macro-car-cost-per-km name the sample's values the pack withholds for a unit; macro-work-zone-cbd
names the sample's 28.9% share; cordon-charge-days-a-year says the charges' effects carry
magnitudes; and the two employment density entries name the new pin. Those values do not change.

At bcdfe582 three urban-land-markets entries are retired. pro-forma-value-over-cost (1.3) is now
read from the pack as 1.34. arsw-set and ciccone-hall-elasticity are now read by their sets'
context, with the same set and γ. pro-forma-finance-rate becomes unexported, 8.09 %/yr where it
was 0.06 a year: the upper end of the parameter node's 7.01 to 8.09 percent a year, a debt
rate. pro-forma-build-period becomes unexported, 21.7 mo where it was 2 yr: the node's
permit-to-completion time for a large apartment building. The gaps of development-step,
property-tax-base and levy-dwelling-value name what the pin adds: a built-on site's existing-use
value, the Dallas–Fort Worth apartment price, and NAHB's construction cost. levy-dwelling-value's
rationale now gives 305,370 over 1.34, or 227,888 2024 dollars.

At f9b44eba midblock-crossing-speed is removed and midblock-crossing-gap-set added, a selection with
value elderly-over-20-percent. Its gap says the pack's two TCQSM sets differ only in walking speed,
1.0 m/s where the elderly are over 20 percent of walkers and 1.2 m/s otherwise, and that the game's
city carries no ages. Its rationale takes the slower set, the longer gap, as the nearer of the two
to the 1.07 m/s clearance speed.

At 8f32dc12 two gaps name traffic-design's readings at 0bd97e7, and no value changes.
midblock-crossing-wait's gap says the node reads the TCQSM's restatement of the HCM 2000's
unsignalized delay as Adams' delay with the pedestrian as the minor stream, with a 30 s impatience
threshold, and that the pack exports neither. speed-limit-share's gap cites DfT's 2024 free-flow
compliance, 76% of cars over the limit at 20 mph through-route sites and 43% on 30 mph roads, as
a share of drivers over a limit, not how far a chosen speed falls under one.

At 42dbc87c nchrp-684-use-cap's gap and rationale change, and its value, scale-pro-rata, does not.
The gap now says that the report sets no order when several rows and columns exceed their totals,
and that the NCHRP 8-51 tool caps the row or column with the largest excess first, at total less
one trip, re-ranks and stops after five passes, a rule the node holds as the authors' practice.
The rationale says the engine's exiting and entering shares are two matrices each capped by its
own rows, so no row cap meets a column cap, and that the minus-one limit counts whole trips.

At 52587c9b asphalt-albedo-course is retired and asphalt-albedo-set added, a selection of
roesler-sen-2016 among urban-environment-health's two asphalt albedo sets. Its rationale says it
is the only exported set that carries a course, so the straight line the engine drew between
epa-2012's values goes with the default that drew it; that one site's course is every street's,
that the course runs through its first year as its functional form does, and that a
reconstruction restarts it are the engine's. The gaps of lden-evening-penalty,
lden-night-penalty, lden-hours and road-noise-ihd-threshold now name the pack at f370452 and say
its generator curates their figures under awaiting_format for the places the schema now accepts,
and each used_by says its binding refuses it once the pack carries them.

At ffeec9a4 street-build-cost-stand-in is retired and street-build-cost added, a selection of
FDOT's U01 two-lane undivided urban arterial among civic-infrastructure's five new-construction
models, shared over the starter grid's two lanes; its rationale says U01 carries bike lanes the
game's streets lack and no right of way or design, so taking it for a grid street is the engine's
reading. water-main-break-set is added, a selection of the restated range over Kleiner and
Rajani's fit, whose N(t0) its node holds as a network rate in a calendar year and not new pipe's.
pavement-terminal-serviceability names SUDAS's major collector or arterial value, the same 2.5,
and its rationale says taking the upper class's floor for every street is the engine's choice.
The gaps of pavement-esal-heavy-factor, pavement-design-period-years,
pavement-design-growth-factor, street-construction-days, ledger-price-index,
water-main-initial-break-rate and water-main-break-coefficient-draw name what the pack at 9db9476
adds and why the game does not read it: SUDAS's mixes give no car's factor, its 50 years and
1.692 are an analysis period at 2% growth, FDOT gives no time to build, and the NHCCI is quarterly
from 2003 Q1 to 2025 Q2. ledger-debt-limit-years rises from 3 to 5 budget years, so the ring,
now 14172.7 thousand carried against takings of 3272.2 thousand a year, still fits from an empty
ledger and a second ring does not.

At c7decf31 pro-forma-developer-profit and pro-forma-professional-fees are retired for
pro-forma-profit-and-fees, a selection of the gla-2015-toolkit set, 20% and 12%, a pair one
appraisal tool sets together. pro-forma-finance-rate, 8.09 %/yr, and pro-forma-build-period,
21.7 mo, become selections at the bands' upper ends, and pro-forma-cost-timing, 0.40, a selection
at the band's end nearest an even spread. development-step is retired for development-round-years,
1 yr, absent as no corpus says how long a player's round is, and floor-supply-years, 2000 and 2010,
unexported, quoting the elasticity node's decade of floorspace growth at inference.
regional-growth becomes a selection, 0.97 %/yr, the band's middle, in place of an absent 2%.
arsw-own-block-time is retired, as the pack carries Berlin's time. levy-dwelling-value is retired
for levy-dwelling-cost, a selection of the permit valuation per new dwelling in buildings of five
or more units, as the starter city's dwellings are flats.

At 8317988e macro-trip-distribution becomes home-based-work, a selection of travel-demand's
NCHRP 365 Table 14 purposes, every trip taking home-based work's b and c, in place of an absent
gravity-without-deterrence. macro-trip-distribution-form, singly-constrained, is new, a gap of
kind open whose open_node is the gravity model, as the corpus holds open which form NCHRP 365
uses. trip-distribution-feedback, 0.001 in 1, is new and absent, the share of the busiest hour's
block-to-block trips a pass of feedback must move less than for the trips to be settled.

At d585e146 three gaps say what travel-demand holds at 3f87979 outside its pack, with the values
unchanged. macro-mode-split-car-time's says the corpus holds that mode choice reads the congested
times assignment gives, fed back until the trip tables settle, in choice/mode-choice.yml.
cordon-charge-days-a-year's says its nodes hold, at inference, about 250 days a year for London's
charge and about 225 for Stockholm's. heat-commutes-a-week's says it holds 5.7 one-way commuting
journeys a week for England's workers in 2013/14. Each says the engine has not yet taken it up.

At dbf70a4a trip-distribution-feedback says that each settle starts from the drive its city last
settled on and that a saved map holds that drive, with the value unchanged.

At 0340dddb three entries take up what travel-demand holds at 3f87979. macro-mode-split-car-time
becomes settled-congested, still absent: the split runs inside trip-distribution-feedback's settle,
each pass splitting the busiest hour's spread trips at the car times of the flows averaged over the
passes so far and assigning the split trips, and every hour is then split at the busiest hour's
settled flows. Its gap says the corpus names no hour whose congestion the day's split reads and no
way to interleave the split with the feedback. heat-commutes-a-week becomes 5.7, unexported, its
omitted_node finding/dft-2017-england-commuting-trips-per-worker-week.yml, at verified, its corpus
now travel-demand, in place of an absent 10. cordon-charge-days-a-year keeps 250 and becomes
unexported, its omitted_node policy-instrument/london-congestion-charge.yml, at inference, London's
count taken over Stockholm's as Stockholm's rests on a question its node holds open.
trip-distribution-feedback's used_by says the game's settle splits the trips inside it and that a
saved map holds the settled flows.

At 7a5bf239 least-junction-spacing is added for the streets the player builds by points: 40 m,
absent, its gap that traffic-design's pack "holds no node on how far apart junctions along a
street may be: neither a least spacing nor a sight or stopping distance a spacing would follow
from", with Manual for Streets' 40 m stopping sight distance at 48 km/h and American access
management's 88 to 102 m named as sizings in no corpus the engine binds; its rationale that the
link between two junctions must hold the left-turn pocket and leave the faces room between their
kerbs, that 40 m is the shortest spacing a driver at 48 km/h could see the next junction from, and
that the lattice's 60 and 100 m are never refused. Read by game::StreetBuildingDefaults::load and
Game::build_street through StarterCity::street_refusal.

At dca6c918 and 9eebe6e4 least-meeting-angle is added for the streets the player builds by points:
45, deg, traffic-design, absent, its gap that traffic-design's pack "binds how a junction is
controlled, its conflict points and the delay on its approaches, and holds no node on the angle
at which two streets may meet: neither a least skew nor a crossing-angle a signal grouping or a
sight line would follow from", that the corpus "notes that skew lengthens a crossing, 61 ft
becoming 76 ft at 60°, in its pedestrian change interval, and that a skewed approach asks more of
an older driver's peripheral vision, neither exported and neither a bound", and that AASHTO's
60° or more between streets "is not in a corpus the engine binds"; its rationale that the plan
sorts a junction's legs into through, left and right "counting a leg less than 45° from straight
on as going on, so two streets meeting at less than 45° would be a fork its through lanes could
not tell from the street going on, and their crossing on foot would run long and shallow", and
that "45° is the plan's own class bound, not a design rule, and is looser than AASHTO's 60°; it
is a gameplay value, to be read against the corpus once it binds a meeting angle". Read by
game::StreetBuildingDefaults::load and Game::build_street through StarterCity::street_refusal.

At dd5b24a7 three entries are added for the bends in streets by points. bend-radius: 30, m,
traffic-design, absent, its gap that the horizontal curve radius node "binds no range to a bend
in a city street's plan", holding Hu et al.'s fits "over seven radii from 200 to 650 m on
two-lane secondary highways" and a critical radius of 600 m, and the corner radius node "a kerb
return of 1.5 to 15 m, a corner's and not a bend's"; its rationale "twice the corner radius
node's largest kerb return, and small enough that the pack's fastest-path relation caps the
pieces either side at about 30 km/h against the cars' 72 km/h, so a bend the player places is
felt". bend-speed-cross-slope: "cross-slope-e-minus-0-02", traffic-design, selection, its gap
that the pack exports the relation in two sets "and names neither as a city street's", its
rationale that the −0.02 set "gives the lower speed of the two at every radius" and "the lower
reading is the cautious one for a relation the corpus itself says overpredicts on a curve
drivers are slowing into". fastest-path-speed-radius-coefficient: 3.4614, mph, traffic-design,
unexported, omitted_node parameter/fastest-path-speed-radius-coefficient-minus.yml, span "in
the cross slope e = −0.02 set: 3.4614 mph, with R in ft. [verified]", tier verified, its gap
that the pack "exports the fastest-path speed–radius relation with the exponent B of each
cross-slope set and neither coefficient A", its rationale that "the speed in m/s at a radius of
R m is 0.44704 × 3.4614 × (R / 0.3048)^B" and that "the entry stands until the pack carries the
coefficient, when binding::game_bend_speed refuses it and reads the pack's". Read by
binding::game_bend_radius and binding::game_bend_speed through game::MicroDefaults::load.

At 7e1e4bbd four entries for the design measures, all labelled not a corpus claim and each
with its gap, rationale and used-by. design-buffer-radius is 0.5 mi against land-use-activity,
an unexported gap from model/clifton-2015-urban-context-adjustment.yml with the span "BE is
one measure over a 0.8 kilometer (0.5 mile) buffer: transit corridors (A), … intersection
density (I). Estimated by ordinary least squares on the pooled sample of 78 establishments.
[verified]", its rationale that the half mile, 804.7 m, is Clifton's and that the pack exports
the model without it. intersection-legs is 3, a count, an absent gap, its rationale that a
bend, a gate and a dead end are not intersections and three or more legs are, the corpus
saying nothing on which counts. design-vmt-elasticity is −0.12 and design-walking-elasticity
0.39, unit 1, unexported gaps from built-environment-dimension/design.yml with the spans "It
is second only to destination accessibility for VMT, at −0.12. [verified]" and "an elasticity
of 0.39 for intersection density, across 7 studies. [verified]", each stating that the pack
exports no effect from the design dimension, that the figure is printed beside the engine's
and fitted to nothing, and that the entry stands until the pack exports one, when
binding::game_design_measures refuses it. Read by binding::game_design_measures through
game::DesignMeasureDefaults::load, and by game::StarterCity::design_measures, which the design
measures probe prints. check-spans holds the three unexported spans to their nodes at
f966ab04.

At e9ee8a9b design-vmt-elasticity and design-walking-elasticity are deleted, the pack at f4f05c1
exporting the effects they stood in for. intersection-legs keeps its 3 and its gap becomes an
open claim on built-environment-dimension/design.yml, quoting the node's account of what Ewing
and Cervero and Clifton et al. count and do not define and its [open] on whether a count of
junctions of three or more legs matches what the studies counted; design-buffer-radius stands,
its gap naming the pack at f4f05c1. check-spans holds the twelve unexported spans to their
nodes at f4f05c1.

At 50ddd8c2 kerb-split is added, equal, on land-use-activity with an absent gap: no corpus the
engine reads says where a use's vehicles meet the street. Frontage is offered for a trial, and
the entry says what the kerb-split probe measures it moves.

At 9257b845 kerb-split becomes frontage, a person having confirmed it at the end of the
free-geometries run on the probe's measure; the rationale gives the measure — 305 vehicles a
day moved on the cut starter city, 648 on the free city, the walk share 0.0827 to 0.0822 and
the mean drive unchanged — says a longer kerb stands for more of the driveways the level does
not draw, and keeps equal as the other value, for comparison.

At db3d9c6b cul-de-sac-radius is added, 6 m, on traffic-design with an absent gap: the U-turn
node at 0bd97e7b describes the manoeuvre and counts its collisions and gives no time, speed,
radius or width, and no node sizes a turning head. The entry gives the sweep's 12 m across
between the 7 m from inner lane to inner lane and the 14 m from outer to outer across an 18 m
street, the relation's 4.6 m/s there and the half circle's 4 s, and names the probe and the
head bend the city reports.

At f834bcab office-floor-value and retail-floor-value are added, on urban-land-markets with
selection gaps: the pack at adfc721 gives the 2025 roll's appraised value a square foot of gross
floor for low-rise offices, 115.88, mid- to high-rise offices, 69.70, and retail, 117.20
USD2025, and Dallas–Fort Worth office and retail transaction prices, 320 and 372 USD2026, whose
scope says not to set them beside the roll's. The office entry picks the low-rise line for every
use of the 700s, the starter city's offices being 10,000 to 20,000 m² a block, and the retail
entry the one retail line for the 800s with a shopping centre's leasable area standing for its
gross; each says the pick is the engine's and not a claim about what the floor is worth, and the
office entry gives the levy, 356.7 thousand 2025 dollars a year on 42,500 m² at 0.6725 per 100.
property-tax-base's gap now also names the pack's apartment value a square foot, 144.32 USD2025,
which the roll carries a square foot and not a flat, the gross area a flat being open in the
corpus.

At 8837c9d4 three entries for the four-way share, after intersection-legs, all labelled not a
corpus claim, unit 1, unexported gaps on land-use-activity with their spans and tier verified.
four-way-vmt-elasticity-ewing-cervero-2010 is −0.12 from built-environment-dimension/design.yml,
"The four-way share is a different measure with a different result: it lowers VMT like
intersection density, −0.12 over 3 studies, but its elasticity of walking is −0.06, against
0.39. [verified]"; four-way-vmt-elasticity-stevens-2017 is −0.06 from
pathway/design-reduces-vmt.yml, "For the share of intersections that are four-way the two give
−0.12 (3 studies, 1 controlling for self-selection) and −0.06. [verified]";
four-way-walking-elasticity is −0.06 from pathway/design-increases-walking.yml, "The share of
four-way intersections has the opposite sign, −0.06 over 5 studies. [verified]". Each gap says
the pack at f4f05c1 exports design's effects to intersection density alone, each rationale that
the probe prints the figure beside the engine's arc elasticities against its own four-way share
and applies nothing, and that the entry stands until the pack exports a design effect on the
measure whose basis names the share, when binding::game_design_measures refuses it. Read by
binding::game_design_measures through game::DesignMeasureDefaults::load. check-spans holds the
fifteen unexported spans to their nodes.

At cb44e0e6 the file gains macro-car-cost-per-trip, 0, not a corpus claim, gap absent: the part
of a vehicle's cost each trip pays whatever its length, in Model 26W's 1990 dollars and shared
among its riders as the distance's cost is, so that the sample's 6.2 cents a trip has a place
the day the pack carries it; at 0 the game's cost stays the per-km figure. The gaps of
macro-traveller-income, macro-traveller-vehicles-per-worker and macro-car-cost-per-km now say
the schema holds 1000 USD1990, veh/worker, and cents1990/mi with cents1990/trip from the
traveller-units phase and that the pack at 3f879794 predates them; each used_by ends with the
set parameter whose arrival refuses the entry, sample_income, sample_vehicles_per_worker,
sample_da_cost_per_mile and sample_da_cost_per_trip. The three values do not change.

At c84b3330 the file gains four comparator entries, each not a corpus claim and read by nothing in
play, gap kind unexported on travel-demand's estimation-sample nodes with the span and tier
check-spans holds: sample-traveller-income, 55.0 1000 USD1990, from
finding/mtc-1990-bay-area-work-sample-workers.yml, "Household income has median 55.0 and mean
58.5 thousand 1990 dollars, 10th and 90th percentiles 22.5 and 112.5, coded at fifteen bracket
midpoints. [verified]"; sample-traveller-vehicles-per-worker, 1.00 veh/worker, from the same,
"Vehicles a worker has median 1.00 and mean 1.33, 10th and 90th percentiles 0.50 and 2.00; 3.2%
of workers have none and 47.5% exactly one. [verified]"; and sample-car-cost-per-mile, 9.19
cents1990/mi, and sample-car-cost-per-trip, 6.2 cents1990/trip, both from
finding/mtc-1990-bay-area-work-sample-level-of-service.yml, "Outside the CBDs drive alone costs
9.19 cents a mile plus 6.2 cents a trip by least squares, and its cost a mile has median 9.79
over all workers. [verified]". Each gap says the pack at 3f879794 withheld the value for a unit
the schema has from cb44e0e6 and names the game's default beside it; each rationale that the
traveller probe splits the city at the sample's traveller and prints what moves, and that the
entry stands until the set carries its parameter, when binding::game_sample_traveller refuses
it. check-spans holds 19 unexported spans in the file.

At 8a40ba37 the file gains three entries from urban-environment-health's
dose-response/guski-2017-road-noise-annoyance.yml, each not a corpus claim, gap kind unexported
with the span and tier check-spans holds: road-noise-annoyance-curve, [78.9270, −3.1162, 0.0342]
with no unit, its coefficients in %, %/dB and %/dB², from "The review also fits a tentative
absolute curve over 25 studies, a quadratic regression on modelled %HA in 5 dB steps from 40 to
80 dB: %HA = 78.9270 − 3.1162 × Lden + 0.0342 × Lden², graded low quality for the spread between
studies (0.78% to 56.41% at 65 dB). Without the five Alpine and ten Asian studies it is %HA =
116.4304 − 4.7342 × Lden + 0.0497 × Lden². [verified]"; road-noise-annoyance-curve-range,
[40, 80] dB, from the same span; and road-noise-annoyance-odds-ratio, 3.033 dimensionless, from
"The odds of being highly annoyed rise 3.033-fold per 10 dB (95% CI 2.592–3.549), pooling the
logistic slopes of 19 studies; from observed %HA at 50 and 60 dB in 12 studies the OR is 2.738
(1.880–3.987). The relative-risk fields here hold that modelled odds ratio. [verified]". Each
gap says the pack at f370452 exports one road noise effect, on ischaemic heart disease, and none
on high annoyance, the pack's effect shape being a relative magnitude and the curve an absolute
share no place in the schema takes. The curve's rationale reads the full-dataset curve, the one
WHO's guideline level was read from, as a share of dwellings, a household to each, and says it
attributes nothing below about 50 dB; the range's that a level outside 40–80 dB is held to the
nearer end and a façade nothing passes is read as none highly annoyed, the engine's reading; the
odds ratio's that the game applies it to nothing and the probe prints it as a comparator. Each
is read by binding::game_road_noise_annoyance, refused once the pack exports an effect on
high-noise-annoyance, through game::NoiseExposureDefaults::load. check-spans holds 22 unexported
spans in the file; the quote check now reads a minus with a space before its digits, as the node
writes the curve's second coefficient.

At 856023b9 the file gains six transformer entries and revises transformer-load-per-unit, whose
gap now says the node leaves which units carry which peak open and names the three entries read
around it, and whose rationale says 0.85 is read as a peak under the cycle. transformer-load-cycle
is "steady" (gap absent; alternative "trip-ends-by-hour"), its rationale that the city's trip
ends by hour are the one daily shape the engine has and that the rated oil time constant is used
unscaled; transformer-peak-load-draw is "median" (gap selection; alternative "doe-triangle");
transformer-oil-time-constant-draw is "uniform" (gap selection). Three are read around the pack
from load-condition/distribution-transformer-peak-load.yml, gap unexported, each with its verbatim
span: transformer-initial-peak-load-triangle [50, 75, 130] in %, tier inference, the span the
2024 rule's sentence through the node's inference that the two descriptions "differ by only a
couple of points"; transformer-per-unit-load-range [0.27, 0.32] dimensionless, verified; and
transformer-measured-peak-mode 0.46 dimensionless, verified, Dominion's span. Each is read by
binding::game_transformers, refused once a C57.91 parameter's source is the node, through
game::PowerDefaults::load. check-spans holds 25 unexported spans in the file.

At 60d4cc01 two more unexported entries, both in % since a rate per $100 is a percent and the
Unit enum has no per-$100 kind: property-tax-rate-split [0.5250, 0.1475] on
revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml, verified, the span Table 6's sentence;
property-tax-rate-cap 1.90 on revenue-instrument/fort-worth-property-tax.yml, verified, the span
the Constitution and Charter sentence. Each is read by binding::game_debt_service_rates, refused
once the pack carries more than one ad-valorem rate, through game::DebtServiceDefaults::load, and
printed by the viewer's budget readout and the debt service probe; neither is read by anything in
play. ledger-borrowing-rate's gap now names the split and that no interest rate, term or debt
stock stands behind it. check-spans holds 27 unexported spans in the file.

Re-read at 387c9d91. Two entries follow property-tax-rate-cap, both unexported on
revenue-rate/fort-worth-property-tax-ad-valorem-2025.yml at tier inference: street-paygo-rate,
0.0725 in "%", quoting the node's PAYGo sentence with its FY2025 read-back; and
street-paygo-per-lane-mile, 10 in "thousands", quoting the node's ceiling sentence, "$10,000"
being quotable as 10 thousand where "$48,903,276" and "$25,980,460" are not under the span rule,
which is why the FY2023 transfer and street line stay in the draft. Both are read by
binding::game_street_revenue through game::StreetRevenueDefaults::load and printed by the viewer's
budget readout and the street revenue probe; neither is read by anything in play. check-spans
holds 29 unexported spans in the file.

Re-read at 090aae9e. One entry follows ledger-price-index: quarterly-index-year, value "mean",
corpus civic-infrastructure, gap absent. Its gap says the corpus's NHCCI node holds the series as
printed, 90 quarters from 2003 Q1 to 2025 Q2, with no annual average, that the price-index-class
decision rejected averaging the quarters into a year in the corpus, and that the node leaves which
quarter or mean of quarters stands for a year to the reader; no corpus holds a year's value or a
rule for one. Its rationale: the mean of the printed quarters, however many, with the count said
beside the figure so a two-quarter 2025 reads as a part of the year; the mean of four is the
nearest thing to the annual average the other two series print; the step is the engine's, read by
nothing in play, the ledger still carried by CPI-U, and it lets the price index probe set the
NHCCI's carry beside CPI-U's and ENR's. used_by names binding::game_quarterly_index_year through
game::index_year_rule, game::index_year, game::carry_by and the price index probe. check-spans
still holds 29 unexported spans in the file; this entry is not one.

Re-read at a0ef8b93. Two entries follow water-accounts-per-dwelling, both corpus
civic-infrastructure, gap unexported, tier verified. water-indoor-use-per-account, value 6.00 in
CCF, omitted_node revenue-rate/fort-worth-water-volume-rate-residential-2025.yml, its span the
node's sentence on the 10.09 CCF billed for water usage and the 6.00 CCF billed for sewer volumes
(p. 9); its gap says the pack exports the volume blocks and nothing of what an account uses, the
node reading the sewer volume as December to February water use and so as indoor use, and the
revenue section has no field for a use; its rationale names it a comparator read by nothing in
play, for the water bill probe's indoor bill, outdoor share and two-level year.
water-fixed-revenue-share, value 30 in %, omitted_node
revenue-rate/fort-worth-water-service-charge-fixed-2025.yml, its span the node's sentence on the
30 percent fixed to 70 percent variable target (p. 3); its gap says the pack exports the two
rate lines and nothing of how their yields are meant to divide, and the instrument node calls it
the target and not the split achieved; its rationale names it a comparator for the service
charge's share of the game's bill and of a pooled block's. Both used_by name
binding::game_water_use_shape, refused together, through game::WaterUseShapeDefaults::load and the
water bill probe. check-spans holds 31 unexported spans in the file.

Re-read at e6ba169b. No entry moves; check-spans still holds 31 unexported spans. The used_by of
property-tax-rate-split and water-use-per-account now say the binding refuses them the day the
pack's line carries a design point read from their node, and the rationales of the seven
comparators and the billed average say the entry stands until the pack carries the figure as a
design point of its rate line, when the binding refuses it; street-paygo-per-lane-mile's says the
portion and the lane-miles together.

Re-read at 8ba96f4c. Six entries follow pavement-improvement-period-years, all corpus
civic-infrastructure, gap unexported, tier verified, no unit field: pavement-hers-thickness-to-50000-esal
1.5, -to-150000-esal 2.5, -to-500000-esal 3.0, -to-2000000-esal 4.0, -to-7000000-esal 5.0 and
-over-7000000-esal 5.5, each omitted_node parameter/hers-pavement-improvement-df-flexible-<band>-esal.yml
and each span the node's sentence "uses for a section forecast to carry <band> ESALs over its
design life: <value> in. [verified]". Each gap says the corpus holds HERS-ST's Table 4-9 thickness
after improvement for the band at verified, and whether Eq. 4.1 takes it as the overlay alone or
the pavement after improvement as open, and that the pack omits the six for want of an inch unit,
which the engine schema lacks, so the value is in inches and carries no unit. Each rationale
names it Table 4-9's thickness for the band, by which Eq. 4.1 raises a street's structural number
at every resurfacing or reconstruction, read by the street redesign probe and nothing in play,
Eq. 4.1 taking the one figure under either reading, standing until the pack carries the
thicknesses, when the binding refuses it. used_by names binding::game_hers_thickness through
game::ThicknessDefaults::load, game::Game::hers_floors and improvements_raising, and the probe.
check-spans holds 37 unexported spans in the file.

Re-read at c06c2a4a. The six pavement-hers-thickness-* entries each carry unit = "in", and
their gap sentence now says the pack omits the six thicknesses for want of an inch unit "which
the engine schema lacked until city-engine 7f56928c", that the value is in inches, the unit the
node states and the schema now holds, and that the entry stands until civic-infrastructure's
generator maps the unit, exports the six and the engine re-pins. check-spans still holds 37
unexported spans in the file.

Re-read at 3a74251f. pavement-subgrade-resilient-modulus-psi carries unit = "psi"; its gap now
says civic-infrastructure holds FHWA's two seasonally adjusted baseline soils, 7,500 psi silty
clay and 3,800 psi soft clay, that its pack omits both for want of a psi unit "which the engine
schema lacked until city-engine 00053a55", that the value is in psi, the unit the equation
takes, and that the day the pack carries the moduli the entry must name one of them in place of
a figure. gap_kind stays absent and the rationale is unchanged. check-spans still holds 37
unexported spans in the file.

Re-read at 67ef622e. pedestrian-clearance-speed keeps 1.07 m/s, unexported against
design-standard/mutcd-pedestrian-walking-speed.yml with its span and tier unchanged. Its gap now
says the pack at 0bd97e7b exports the timing's walk and buffer intervals and gives v_p in the
formulation, that the corpus holds the speed as the timing's parameter
mutcd-pedestrian-signal-timing-clearance-walking-speed, 3.5 ft/s, "which its generator leaves out
of the pack because its unit table maps no ft/s", that the engine's schema carries ft/s and the
binding refuses the default the day the set carries clearance_walking_speed, and that 3.5 ft/s is
1.0668 against the node's 1.07. The rationale and used_by are unchanged. check-spans still holds
37 unexported spans in the file.

Re-read at 2ebf428e. Five entries follow water-main-age-at-founding, each not_a_corpus_claim,
gap_kind = "unexported", tier = "verified" and used_by binding::game_main_break_fits through
game::MainBreakFitDefaults::load, read by the water break set probe: water-main-n0-cast-iron-1961-71
at 0.073 and water-main-n0-ductile-iron-1972-77 at 0.064 in "1/(km*yr)" on
parameter/shamir-howard-exponential-break-model-n-t0.yml, their spans the node's table of fits
from "Figs. 1, 5, 6) [verified]:" through the 1a row, and through the Crystal Beach and 2a rows;
water-main-a-cast-iron-1961-71 at 0.046 and water-main-a-ductile-iron-1972-77 at 0.037 in "1/yr"
on parameter/shamir-howard-exponential-break-model-a.yml, both spanning 'The text reads 0.046 and
0.037 as "about 4.6%" and "about 3.7%" a year [verified].'; and water-main-n0-at-age-zero at 0.1
in "1/(km*yr)" on the N(t0) node, spanning Kleiner and Rajani 2004's "at age zero" sentence. Each
gap says the pack exports two sets and none of the fits by material, each rationale that the
figure is a comparator read by nothing in play and stands until the pack carries the fit as a
set, when the binding refuses it. check-spans now holds 42 unexported spans in the file.

Re-read at fe7a9850. water-main-replacement-cost's gap now ends that every one of the nine nodes
holds a cost_component, renewal for Fort Worth's, Philadelphia's and the relays and capital for
Lubbock's, which the pack leaves out until the corpus exports the cost line's component field;
its rationale ends that the binding refuses the line the day the pack carries its component as
anything but renewal, and that among the four renewal lines the selection stays the engine's.
No value changed; check-spans still holds 42 unexported spans.

Re-read at 666b32f0. Thirteen unexported entries read traffic-design's held truck figures around
the pack, each labelled not a corpus claim and read by nothing in play: the freeway column's v0 80
km/h, T 1.8 s, s0 3 m, a 0.5 m/s² and b 1.0 m/s² and the order-of-2-s headway from the IDM node's
prose; the simulator's T × 1.1, a × 0.8 and 10 m city length from the same; the Kentucky study's
4.42 s combination and 2.19 s car saturation headways, the 19.8 m length and the 0.57 m/s² from a
stop, at inference, from the tractor-semitrailer node. Each names its node, a verbatim span and
its tier; check-spans holds 55 unexported spans.

Re-read at 23b9022e. property-tax-base names urban-land-markets' line "Fort Worth apartment
appraised value per flat, 2025 roll over ACS flats", 160016 USD2025/dwelling, in place of the
single-family average's net taxable value, 233538 USD2024, a person's choice at the end of the
phase flat-value-per-dwelling; the gap stays a selection. ledger-debt-limit-years rises from 5 to
6 budget years, so the founded city's 2793.2 thousand carried takings still admit the ring's
14172.7 from an empty ledger, which five years, 13965.8, no longer did. Each rationale keeps
what stood before and says who chose.

Re-read at b5cfdb6f. Four unexported entries read traffic-design's lane-narrowing mechanism
around the pack, each labelled not a corpus claim and read by nothing in play: the rumble strips'
4.5 mph fall and the kerbed chokers' 1 and 4 mph, at inference, and Ewing's 2.6 mph average over
seven narrowings, at verified. Each names its node, a verbatim span and its tier; the pack at
ee5badb4 exports nothing from the node, which was revised after the pin.

At afddd516 the file drops fourteen entries the re-pinned packs now carry, from 176 to 162:
pedestrian-clearance-speed and fastest-path-speed-radius-coefficient (traffic-design 7df02bd);
lden-evening-penalty, lden-night-penalty, lden-hours and road-noise-ihd-threshold
(urban-environment-health 3443843); and macro-traveller-income,
macro-traveller-vehicles-per-worker, macro-car-cost-per-km, macro-car-cost-per-trip,
sample-traveller-income, sample-traveller-vehicles-per-worker, sample-car-cost-per-mile and
sample-car-cost-per-trip (travel-demand b4522b0). floor-supply-years re-quotes its span where
urban-land-markets 5848c00 moved it, the ULM build period, finance rate and travel time keep
their values with gaps naming the pack's new contexts, and arsw-own-block-spillover becomes a
selection.

At becc642e the file gains a fifth kind, declined, for a value a corpus holds that the engine
runs without by choice, and macro-trip-distribution-form moves to it from open: it names
travel-demand's NCHRP 365 gravity node and quotes its verified balancing sentence, which
check-spans holds, 52 unexported spans and 1 declined, and play keeps singly-constrained.

At 3155c546 the loader reads a number in a span whose thousands are grouped by commas whole, so
"1,068" states 1068; a grouped number's leading digits still read as their own number, as a
value in thousands reads 10 in "$10,000". At 6aa8af8f the file gains three entries for the
density each city block hands Model 26W, each labelled not a corpus claim:
macro-office-workers-per-floor-area, 3.3 in 1/(1000 ft^2 GFA), unexported, quoting
land-use-activity's general office building node at verified;
macro-retail-workers-per-leasable-area, 3.3 in 1/(1000 ft^2 GLA), absent, the office figure taken
for retail; and macro-work-zone-employment-density-most, 1068 in employees/commercial-industrial
acre, unexported, quoting travel-demand's bike density node at inference.
macro-work-zone-employment-density's 24 is now read only for trips ending at a gate. check-spans
holds 60 unexported spans and 1 declined.

At 2691ed98 twelve entries are deleted, read from civic-infrastructure's pack at 6024615:
pavement-hers-thickness-to-50000-esal to pavement-hers-thickness-over-7000000-esal,
property-tax-rate-split, property-tax-rate-cap, street-paygo-rate, water-use-per-account,
water-indoor-use-per-account and water-fixed-revenue-share. pavement-subgrade-resilient-modulus-psi
names m_r_silty_clay. Gap texts are rewritten: the truck factor now among nine sets, the growth
factor still the only one at 6024615, and ledger-borrowing-rate, still absent, beside the nominal
GO coupons of 2% to 5% and a 20-year term at inference, with no real rate and no debt stock. No
value the game plays by changes.
