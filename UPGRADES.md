# Upgrades

## 0.13.1 — Logos

The declaration is `logos/library.logos` and is checked with Logos Zero 55.0.0.
The wire contract, digest and public Rust names are unchanged.

Listener 5.0.2 is the current runtime candidate. Before switching a legacy
store to Listener 5.x, open it once with Listener 1.9.0. Listener 5.x upgrades
the resulting format-6 store on its first open.

## 0.13.0 — what nothing used is gone

- `Configuration` loses `PublicationCapacity`, the value before
  `RecordingSettings`.
- `Streaming.{ SampleRate Chunk.Milliseconds }`: `Shortest` is gone. A sound
  that is too short is the service's to refuse.
- `Options` is gone, with `BeginCustom`.
- `PasteExit.[ Delivered FailedTool ]`: what another program's exit code means
  is that program's to say, on its standard error.

```datom
NotPasted.PasteCallEnd.PasteExit.FailedTool.{ 5 «the focus moved» }
OpenAiRealtimeTranscription.{ 24000 100 }
```

To upgrade: repin signal-listener 6.0.0, meta-signal-listener 6.0.0 and
Listener 5.0.0 together.

## 0.12.1 — the translator's mends

`translator-contract` at `1bfe083`. No type changes.

## 0.12.0 — the Nexus is started with no argument

- `Configuration` gains `PublicationCapacity`, before `RecordingSettings`: how
  many changes a subscriber may fall behind before it is told the state anew.
  It was in the datom the Nexus was started with.

To upgrade: repin signal-listener 5.0.0, meta-signal-listener 5.0.0 and
Listener 4.0.0 together.

## 0.11.0 — a program's path is the translator's

- `Program` is gone, and `Configuration` loses `PasteProgram`, `CopyProgram`
  and `SecretProgram`: which program is called is set on the translator's
  tuning socket.
- How each call can end is a type, by name: `PasteCallEnd`, `CopyCallEnd`,
  and `KeyUnsupplied` for the key. An exit code of the paste is `PasteExit`.
  What is the same for every call comes from `translator-contract`, the
  chosen translator's: `Unstarted`, `Stopped`, `ProcessSignal`.
- `Handing.Failing` is `Handing.NotPasted` or `Handing.NotCopied`, with the
  call's end, or why nothing is known of it.
- `Failure` loses `ProgramEnded` and `NotificationFailed`.

```datom
NotPasted.PasteCallEnd.PasteExit.NoFocusedWindow
NotPasted.PasteCallEnd.Unstarted.NotFound
NotCopied.CopyCallEnd.Untuned
```

To upgrade: repin signal-listener 4.0.0, meta-signal-listener 4.0.0 and
Listener 3.0.0 together.

## 0.10.0 — the recording is one file, heard whole

Listener 2.0.0 in the library.

- `LiveDirectory`, `LiveLocation` and `LiveFormat` are gone: a live backend
  reads the Opus file as it grows.
- `Segmenting`, with `Quiet`, `Pause`, `Longest`, `Joiner` and `Decibels`, and
  `Reopenings` are gone: a recording is not cut, and no connection is opened
  again.
- `Protocol.Gemini` is gone.
- `Failure` holds only what is made: `KeyUnsupplied`,
  `Network`, `Service` and `ServiceClosed` carry what was said.
- `Handing` gains `Failing`: a text that was not handed says why.
- `Transcript` is a backend's name and its text; `ProviderId` is gone.
- `Hearing` is `Transcript` or `Exhausted`.

```text
Configuration.{ ... AudioDirectory Stall StartDeadline DesktopDeadline RecordingSettings }
```

To upgrade: repin signal-listener 3.0.0, meta-signal-listener 3.0.0 and
Listener 2.0.0 together.

## 0.9.0 — the source and its Pulse address

`PulseServer.Named.AudioServerAddress` becomes `PulseServer.AudioServerAddress`,
and `Source.Named.SourceName` becomes `Source.SourceName`. The variants keep
their positions and payloads, so their archived bytes stay the same. Their
Datom heads, Rust variants and composed digest change.

Repin the ordinary and meta contracts and regenerate both sides of each
Listener socket with this release. Use Ethos Zero 54.0.0, Datom Codec 0.43.0
and Signal 20.0.0. In authored settings write the new heads and use bare
strings wherever guillemets are not needed.

## 0.8.0 — the words leave the library

Listener 1.8.0 in the library. The Nexus says what happened, typed; the words
he reads are the translator's, in one file it is started with.

- `Wording` is gone from `Configuration`, and with it every type it was made
  of: `Words`, `Part`, `Phrase`, `Notification`, `NoticeWording`,
  `InterruptionWording`, `UnobservedWording`, `FailureWording`, `Wording` and
  the `ApplicationName` it began with.
- `Budget.TextBudget` is gone from `Configuration`, with `TextBudget`,
  `NodeLimit` and `DepthLimit`: the bounds of reading text in the Nexus, which
  reads none.
- `Interruption` is gone; nothing used it.

```text
Configuration.{ ... StartDeadline DesktopDeadline RecordingSettings }
```

0.7.0 is a version of the line `notion-emission-digest`, which is not main.

To upgrade: repin signal-listener 1.4.0, meta-signal-listener 1.6.0 and
Listener 1.8.0 together. A stored `Configuration` is upgraded without the two
values; what the wording said is written in the translator's words file.

## 0.6.0 — nothing heard, and the retranscription delivery

Listener 1.5.0 in the library.

- `Failure` gains a last variant, `NothingHeard`: a backend answered with no
  text, for example audio with no speech in it.
- `FailureWording` gains a last field, `NothingHeardWords.Phrase`: its phrase.
- `Configuration` gains `RetranscriptionDelivery.Delivery`, right after
  `Delivery`: how a retranscribed job's text is delivered. It is configured
  apart from `Delivery`, so that a retranscription can go only to the
  clipboard (`Copied`) while fresh dictations keep pasting.

```text
Failure.[ ... Described.Detail NothingHeard ]
FailureWording.{ ... DescribedWords.Phrase NothingHeardWords.Phrase }
Configuration.{ ⟦Backend⟧ Order.⟦BackendName⟧ Delivery RetranscriptionDelivery.Delivery Sequence ... }
```

The generated source digest is -2532288928724740944, where 0.5.0's was
-7913446312459295863. The wire layout of `Configuration` and of
`FailureWording` changes, and so does that of meta-signal-listener's `Set`.
Consumers repin and regenerate together: signal-listener 1.2.0,
meta-signal-listener 1.4.0 and Listener 1.5.0.

To upgrade: repin the crate; a consumer that builds a `Configuration` or a
`FailureWording` gives it the new field, a stored `Configuration` is upgraded
to carry a retranscription delivery, and a match on `Failure` handles
`NothingHeard`.

## 0.5.0 — the level interval

The Listener proposal 2.2.0 in the library.

- `RecordingSettings` gains a last field, `LevelInterval.Milliseconds`.
- A new type, `Level.Integer`: the loudest sample of one interval in
  thousandths of full scale, 0 to 1000, linear.

```text
RecordingSettings.{ ... GapHandling LevelInterval.Milliseconds }
Level.Integer
```

The generated source digest is -7913446312459295863, where 0.4.2's was
2551238460395181660. The wire layout of `RecordingSettings` changes, and so
does that of `Configuration` and of meta-signal-listener's
`Set.RecordingSettings`. Consumers repin and regenerate together:
signal-listener 1.1.0, meta-signal-listener 1.3.0 and Listener 1.4.0.

To upgrade: repin the crate; a consumer that builds a `RecordingSettings`
gives it the interval, and a stored `RecordingSettings` is upgraded to carry
one.

## 0.4.2 — the j820 and m83j lines meet

Merges 0.4.1 (typed `Failure`, `Wording`, the unit `Copied` arms; j820) with
0.3.2 (the one contract generator and the exported `DIGEST`; m83j). The
authored `ethos/library.ethos` is j820's whole; the dependencies are m83j's
cohort: Signal 16.0.0 (f8483cd), Nexus 0.17.0 (7708f8f), Datom Codec 0.41.0
(f95ddde), protos e1d7e966 and Ethos Zero 41.0.0 (ab7a180) only.
`src/generated.rs` is regenerated by Ethos Zero ab7a180 from the merged source;
`build.rs` asserts equality with `generated.rust`.

The generated source-only digest is 2551238460395181660; composed with
`nexus::DIGEST` the exported `listener_library::DIGEST` is
**4584414928507636790**. It replaces the 0.3.2 value, -4699284300255436456,
which belongs to the older schema: the wire layout changed with 0.4.0. Consumers
regenerate against this library and take their new digests together.

To upgrade: repin the crate; the 0.4.0 and 0.4.1 notes below apply unchanged.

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

## 0.3.2 — one contract generator

Listener Library is regenerated by Ethos Zero 41.0.0 (ab7a180), the same
generator used throughout its Signal 16 and Nexus 0.17 dependency graph. The
generated Rust and `DIGEST` are byte-for-byte unchanged from 0.3.1; this
revision removes the second Ethos Zero version from the build closure.

## 0.3.1 — generated contract digest

Listener Library is regenerated by Ethos Zero 41.0.1 (f7c5925) and exports
the generated `DIGEST` of its authored Ethos source. It is on Signal 16.0.0
(f8483cd), Nexus 0.17.0 (7708f8f) and Datom Codec 0.41.0 (f95ddde). No
Listener greeting changes merely by taking this library: the ordinary, meta
and call contracts take its digest when they are regenerated together in the
Listener release.

The generator reports no omitted digest provider: the imported
`nexus::Unobserved` comes through the `:nexus:` Library edge, and the generated
digest composes `nexus::DIGEST`.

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
