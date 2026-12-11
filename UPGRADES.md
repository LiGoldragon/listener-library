# Upgrades

## 0.4.1 — `Delivery.Copied` and `Handing.Copied` are unit arms again

In 0.4.0, `NoticeWording` declared its copy notice as `Copied.Notification`.
That made a type named `Copied`, and the unit arms `Copied` of `Delivery` and
`Handing` became payload arms, `Copied(Copied)`, carrying a `Notification`:
their layout changed, in the stored record and on the wire (`Options` of
signal-listener, `Set.Delivery` of meta-signal-listener). The notice is now
`TextCopied.Notification`, the field `text_copied`, and `Delivery` and `Handing`
are again as in 0.3.0. No other type changes; 0.4.0 is not to be used.

To upgrade: repin the crate; a consumer that named `NoticeWording.copied` names
`text_copied`.

## 0.4.0 — the failure is typed; Configuration carries the Wording

On Signal 13 (5864ab8), datom-codec 0.40 (740e59ca), protos 0.37
(e1d7e966), Ethos Zero 36 (e6081fcc) and Nexus 0.15 (aaf1949).

`Failure` is the typed failure, an enum, where it was a `String`. Each arm is one
sentence a body wrote, as a cause. Words that come from outside Listener, such as
an OS error, a provider's message or an exit status, are a `Detail`
(`Detail.String`) carried by the arm and never part of its meaning:

```ethos
Failure.[
  ProgramUnstarted.Detail ProgramWithoutInput ProgramUnobserved.Detail
  TextUnsupplied.Detail ProgramEnded.Detail
  KeyUnsupplied AudioUnreadable DeadlineReached AddressRefused ModelInvalid
  ExchangeIncomplete ServiceStatus.Integer ResponseMalformed
  LiveUnsupported FormatInvalid StallInvalid ReopeningsInvalid
  LiveAudioUnreadable LiveAddressRefused LiveEventMalformed StreamStalled
  LiveDeadlineReached ServiceClosedOpening ServiceClosedSegments SessionRejected
  Network.Detail Service.Detail RuntimeUnbuilt.Detail
  BusUnreachable.Detail NotificationFailed.Detail NotificationUnidentified
  Described.Detail ]
```

`SessionRejected` is the service's rejection without a message; `Service` carries
the provider's own message. `Described` holds words from the world that no other
arm names, and every failure stored as prose before this version.
`Interruption.{ JobId Failure }`, `Incomplete`, `Failing` and `Try` keep their
shapes, with the typed `Failure`.

The words are data. A `Phrase` is a vector of `Part`: `Said.Words` is fixed text,
and `JobSlot`, `BackendSlot`, `FailureSlot`, `DetailSlot` and `StatusSlot` are
filled by the Nexus when it renders. `Notification.{ Summary Body }` is a title and
a body. `Wording` holds the `ApplicationName`, a `NoticeWording` (one
`Notification` per notice), a `FailureWording` (one `Phrase` per `Failure` arm,
each field named after its arm and ending in `Words`), an `UnobservedWording`
and an `InterruptionWording`. `Configuration` gains `Wording` as its last field.

To upgrade: a consumer that built or matched `Failure(String)` names an arm; a
consumer that builds a `Configuration` gives a `Wording`; a stored `Configuration`
or `Failure` is read through the previous layout, a prose failure becoming
`Described`. The Nexus, translator and clients are deployed together: the wire
forms and the stored layout changed.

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
