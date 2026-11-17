# The corpus contract

What the engine expects from a corpus, and what it promises in return.

## What a corpus publishes

1. **An engine pack**: a versioned file a corpus capability writes to `.yidam/computed/`,
   holding
   - models, each with structured parameters (name, value or distribution, unit, claim tag,
     source);
   - source terms, where the corpus has them: what a unit of activity emits into the
     environment (sound power per vehicle, PM per vehicle-km), with structured parameters as
     for models but no fidelity level;
   - costs, where the corpus has them: what building, resurfacing or replacing a piece of
     infrastructure costs, as a value, a spread or values by a key the source names, in the
     source's own price year's dollars (`USD2002/lane-mi*in`), with the source's cost basis
     quoted verbatim as its scope, and which part of the life cycle the line prices, capital,
     operation, maintenance, renewal or debt service, as `component` where the corpus exports
     the node's `cost_component`. Dollars of different years are never converted into each
     other unless an exported price index is used, and then the conversion is the engine's;
   - revenues, where the corpus has them: what a city charges or levies, as a value, values by
     a key the source names, or a water rate's usage blocks with their bounds, in the unit the
     source prints (`USD2025/account*month`, `USD2025/CCF`, or `USD/100 USD` for an ad-valorem
     rate, with the year levied as a note), with the rate's basis quoted verbatim as its scope.
     The engine converts what a rate is per to SI and never its year. Where the source prints
     design points beside the rate — a part of the rate by purpose, a portion earmarked, a cap,
     the use a typical account is billed, a share of revenue targeted, the stock a figure is
     spread over — the line carries them as `design_points`, each keyed as the source names it,
     in the unit it prints (the line's own, a listed unit such as `CCF` or `lane-mi`, or dated
     money such as `USD2025/lane-mi`), with its year where the unit carries none, its own tier
     and its span, which may sit on another node than the line's. A point is a figure the rate
     was set against, never a rate; what the engine reads beside one is the engine's step;
   - values, where the corpus has them: what an asset is worth, a market, appraised or taxable
     value or a sale price, as a value or values by a key the source names, in dated money per
     dwelling or per square foot of floor (`USD2024/dwelling`, `USD2024/ft^2`), naming the
     measure node it is a value of, with its basis quoted verbatim as its scope. A value is a
     stock, so it is never carried as a cost or a revenue;
   - price indices, where the corpus has them: a series as its publisher prints it, with its
     publisher, its scope and base quoted verbatim (or a note saying why there is no base),
     the period each value averages (`annual-average`, `january`, `quarterly`, `monthly`),
     and its values by year, quarter or month in unit `index`, each with the span it is read
     from and a note where that value needs one. A period the source does not print is
     absent, never filled in. The corpus holds a series and applies none; a ratio of two
     values, and any line carried by it, is the engine's step;
   - effect tables: design element or condition → mechanism → measure, with sign, magnitude
     and claim tag;
   - the vocabulary of the classes the engine maps game objects onto.
   Every entry names the corpus node and verbatim span it rests on, so `yidam derive check`
   can hold the pack to the corpus.
2. **Conformance fixtures**: findings the engine's implementations must reproduce, with
   tolerance and the finding's tier.

## Evidence tiers

| Tier | In the engine |
|---|---|
| `[verified]` | used as is |
| `[inference]` | used, and surfaced as such in debug and tuning tools |
| `[open]` | not exported; the engine supplies a labelled gameplay default |

## Fidelity levels

Models are mapped to the level the engine runs them at: macro (citywide, analytical), meso
(network loading), micro (agents, for what the player is looking at). A corpus model may serve
more than one level; the pack says which.

## What the engine promises

- It never edits a corpus.
- A failed fixture is reported to its corpus as an open question about the model or the
  finding.
- Gameplay defaults are kept here, labelled, and never presented as corpus claims.
