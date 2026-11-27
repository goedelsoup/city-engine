---
pin: ccd4949f15f5840f70f3bcb7ccdfb96b516a87f4
status: answered
answered_at: ccd4949f15f5840f70f3bcb7ccdfb96b516a87f4
---
# Prompt for urban-land-markets: exporting the quantitative city

**For:** a session working in urban-land-markets. Its maintainer carries this over;
city-engine never writes to a corpus.
**Read against:** urban-land-markets at `ea0ecdb4`, the engine's pack pin, and at `f0d8c3c`, its
main when this was drafted: `model/ahlfeldt-redding-sturm-wolf-quantitative-city.yml`, its six
parameter nodes, `finding/ahlfeldt-et-al-2015-berlin-agglomeration-gmm.yml` and
`finding/brinkman-lin-2024-chicago-freeway-disamenity.yml`. The pack at `ea0ecdb4` exports one
model, Ciccone and Hall's. The quantitative city came into the corpus after it, at `aa15e40`, and
the corpus's `engine-pack.json` is still the one built at `ea0ecdb4`.
**Status:** answered at urban-land-markets `adfab44c`, the engine's re-pin, but for two points
the corpus holds open. The pack exports the model with its formulation, tagged verified, and
three parameter sets, division, reunification and pooled, each of the six estimates a normal
distribution with its standard error and each set carrying the paper's three shares as verified
parameters (1, 2, 3). For 4, the model node says τ is Berlin's fastest connection between blocks
by public transport and walking, weighted with car times by mode share, the same times
discounting spillovers and the commute, and infers that neighbouring blocks were a few minutes
apart or less; the time a block's own density was discounted by is held open, as is whether the
estimates hold in other cities. From city-engine `469de33c` the engine reads the pooled set from
the pack through the selection `arsw-set`. From `7f376cec`, by that answer to 4, it weights the
walk and the drive between two blocks by its mode shares, which give every trip to the car, so
the blocks are apart by the busiest hour's drive (gameplay default `arsw-travel-time`), and a
block is no time from itself (`arsw-own-block-time`), as the corpus held that open; from
`c7decf31` it is the pack's own-block time, Berlin's median 0.916 min. From
`9ab9807`, as the model node at urban-land-markets `6fd9d82` holds the estimates to leave it out,
a block's own density sits out of its spillover sums (`arsw-own-block-spillover`), and that time
serves the commute within a block alone. Nothing has been written to urban-land-markets.

**Answered**, read at urban-land-markets `ccd4949`, its main, in city-engine's asks-refresh
Assessment; every answer is in the pack the engine pins at `eb5da7a`. Questions 1 to 3: the pooled,
division and reunification sets as normal distributions, the formulation's note that Υ and Ω sum
over every block including the block itself in the counterfactuals, from `fe0b30b`, and the shares
0.2, 0.25 and 0.25. Question 4: the estimates leave the block itself out of Υ and Ω, from `de80c37`,
in prose; the own block's travel time, 0.916 min at verified, exported from `520a956`, with which
way an engine should follow held open; and from `fe0b30b`, at inference, a city without transit may
use driving times by the fastest route, with traffic. That Berlin's δ and ρ have no test outside
Berlin is in prose. What stays open is carried by [outstanding](outstanding.md) items 5 to 7.

---

city-engine runs Ahlfeldt, Redding, Sturm and Wolf's quantitative city on its starter city's nine
blocks, whose prices its viewer shows and nothing in the game acts on, and in a probe on a
hypothetical row. No pack carries the model, so the engine reads its six parameters from the
parameter nodes as unexported gameplay defaults, each quoting its node, and takes the three shares
from a finding's conditions. Nothing here is a claim about Berlin or any city. It is about what
the pack lets an engine run.

## What the corpus already says

The model node gives the formulation: Fréchet tastes over home and work pairs of shape ε, a
commuting cost e^(κτ), Cobb-Douglas production and utility in floor space, and productivity and
amenity raised by travel-time-weighted densities of workers and residents. The formulation is
untagged. The node ends by holding open whether the spillover parameters estimated in Berlin hold
in other cities. The six parameter nodes give the pooled efficient GMM estimates as verified: ε
7.7143, ν 0.0987 a minute, λ 0.0657, δ 0.3594 a minute, η 0.1444 and ρ 0.7376 a minute, with the
division and reunification estimates beside them. The Berlin finding records, in untagged
conditions, "Shares chosen, not estimated: 1 − α = 0.20, 1 − β = 0.25, 1 − µ = 0.25."

## What the engine asks

1. Would the corpus build its pack again, now that it holds the quantitative city, and would the
   pack export the model with its six parameters as a set, the pooled estimates, with their
   standard errors as distributions an engine may draw from? Would the division and
   reunification estimates be sets beside it?
2. Would the corpus tag the model's formulation, so the pack can carry it, or say which of its
   relations the corpus does not hold?
3. Would it hold floor space's shares in production and utility and land's share in building,
   1 − α, 1 − β and 1 − µ, as claims an engine may read, the paper's chosen values or others,
   rather than only in a finding's conditions? The six estimates were fitted with the paper's
   choice, so an engine running them needs the shares that go with them.
4. The decay rates are per minute of travel time. Does the corpus say by what means Berlin's
   travel times were reckoned, and would it hold anything on running the rates over the times
   between a city's neighbouring blocks, such as a minute and a half's walk, about the 1.4
   minutes over which ρ's spillovers fall by a factor of e?

## Engine evidence

On a row of nine equal blocks with offices in the middle, a minute and a half's walk apart, the
pooled estimates give residents and floor prices falling 4.9% a block with no residential
spillovers, as exp(ντ/(1 + (1 − β)ε)). With η, residents four blocks out fall to 0.774 of the
first block's, against 0.860 with none. At a quarter of that time they fall to 0.874, against
0.963, when the commute alone costs 1.3% a block, as the row's end block has neighbours on one
side only. At six minutes a block the feedback of a block's own residents on its amenity steepens
the gradient by a factor of about 1.6. On the starter city's four blocks, where every home was one
block's walk from every workplace, the model could tell its two office blocks apart only by their
floor (the `arsw-probe` example at `3de1afac`). On its nine blocks the land of the middle one,
with the most offices, earns 2.16 times the mean land rent, a block of offices and flats 1.60 and
the six flats blocks 0.64 to 0.72, and with η at none the corner blocks' floor prices rise toward
the others' (the same example at `ec1c8c82`). That is evidence about the engine, not about any
city.