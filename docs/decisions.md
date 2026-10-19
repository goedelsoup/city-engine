# Engine decisions

The engine's design decisions now live as `design-decision` nodes in its own corpus, under
[`.yidam/corpus/design-decision/`](../.yidam/corpus/design-decision/). Each node gives the
choice, the alternatives, the reason, and the commit that made it, and a later decision that
replaces one says so with `supersedes`. Read them with `yidam neighbors
design-decision/<node>.yml`, or list them all with `yidam query 'design-decision'`.

The four decisions first written here on 2026-10-18 (commit `f189d15`, which still holds the
full text) keep their section numbers, because code comments cite them by number:

1. **Language and stack**: a Rust simulation core, with Bevy as a thin front end.
   [rust-core-bevy-front-end](../.yidam/corpus/design-decision/rust-core-bevy-front-end.yml)
2. **Fidelity**: three tiers, with micro simulation inside a lens.
   [three-fidelity-tiers](../.yidam/corpus/design-decision/three-fidelity-tiers.yml)
3. **Space**: a lane graph with continuous positions.
   [lane-graph-continuous-space](../.yidam/corpus/design-decision/lane-graph-continuous-space.yml)
4. **Time and scale**: multi-rate clocks and a city of about 250k.
   [multi-rate-clocks](../.yidam/corpus/design-decision/multi-rate-clocks.yml)
