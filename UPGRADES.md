# Upgrades

## 0.3.0 — TextBudget replaces the translator's budget; the train

On Signal 13 (5864ab8), datom-codec 0.40 (740e59ca), protos 0.37
(e1d7e966), Ethos Zero 36 (e6081fcc) and Nexus 0.15 (aaf1949). The Ethos
source writes vectors as `⟦T⟧`.

`TextBudget.{ NodeLimit DepthLimit }` replaces the translator's
`DatomReadingBudget`, and `Configuration.Budget` is a `TextBudget`.
`NodeLimit` and `DepthLimit` are integers, the two values
`DatomReadingBudget` held, in the same order, so a configuration's text and a
stored configuration read as before. The library no longer depends on the
translator.

To upgrade: a consumer that named `DatomReadingBudget` names `TextBudget`
and its fields `NodeLimit` and `DepthLimit`, and drops its `translator`
dependency where this was the only use. The Nexus keeps the budget and it
bounds nothing: the translator reads text within the limits of its bootstrap.

signal-listener 1.0.2, meta-signal-listener 1.1.0 and Listener 1.2.0 take
this version. Deploy a Nexus and its translator together: the wire forms
changed.
